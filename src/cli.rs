//! Command-line grammar. Parsing is pure so every rejection is testable.

use crate::{
    error::{Error, Result},
    helper::{Pass, Renderer},
    timing::Selection,
};
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub struct Common {
    pub renderer: Renderer,
    pub helper: Option<PathBuf>,
    pub cache_dir: Option<PathBuf>,
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Doctor {
        common: Common,
    },
    Info {
        common: Common,
    },
    Render {
        common: Common,
        selection: Selection,
        pass: Pass,
        out: Option<PathBuf>,
    },
    Help,
}

pub const USAGE: &str = "\
Usage: motion-guide <command> [options]

Commands:
  doctor                 Check FFmpeg, ffprobe and Metal (with --renderer cpp: Python, clang too)
  info                   Print the Starter shot table
  render                 Export the Starter film, or part of it, as a verified MP4

Render options:
  --shot N               One shot, counting from 1
  --start F --frames N   Frames F..F+N, counting from 0 (either may be omitted)
  --pass NAME            guide (default); clean, wire, depth and ids need --renderer cpp
  --out FILE.mp4         Destination; never overwritten. Default renders/starter/

Options for every command:
  --renderer NAME        native (default): wgpu on Metal, written in Rust.
                         cpp: the pinned upstream C++ renderer, as a comparison
  --helper EXE           With --renderer cpp: use this built helper instead of building the pinned one
  --cache-dir DIR        With --renderer cpp: where the C++ helper is built (default .build)
";

fn number(flag: &str, value: &str) -> Result<i64> {
    value
        .parse()
        .map_err(|_| Error::new(format!("{flag} needs a whole number, not {value:?}")))
}

/// Store a flag's value, refusing a second one: with `--shot 1 --shot 2` there
/// is no telling which the user meant.
fn once<T>(slot: &mut Option<T>, flag: &str, value: T) -> Result<()> {
    match slot.replace(value) {
        None => Ok(()),
        Some(_) => Err(Error::new(format!("{flag} was given more than once"))),
    }
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command> {
    let mut args = args.into_iter();
    let name = match args.next().as_deref() {
        None | Some("-h") | Some("--help") | Some("help") => return Ok(Command::Help),
        Some(name @ ("doctor" | "info" | "render")) => name.to_string(),
        Some(other) => return Err(Error::new(format!("Unknown command {other}"))),
    };
    let (mut renderer, mut helper, mut cache_dir) = (None, None, None);
    let (mut selection, mut out) = (Selection::default(), None);
    let mut pass: Option<Pass> = None;
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| Error::new(format!("{flag} needs a value")))
        };
        match (name.as_str(), flag.as_str()) {
            (_, "--renderer") => once(&mut renderer, &flag, value()?.parse()?)?,
            (_, "--helper") => once(&mut helper, &flag, value()?.into())?,
            (_, "--cache-dir") => once(&mut cache_dir, &flag, value()?.into())?,
            ("render", "--shot") => once(&mut selection.shot, &flag, number(&flag, &value()?)?)?,
            ("render", "--start") => once(&mut selection.start, &flag, number(&flag, &value()?)?)?,
            ("render", "--frames") => {
                once(&mut selection.frames, &flag, number(&flag, &value()?)?)?
            }
            ("render", "--pass") => once(&mut pass, &flag, value()?.parse()?)?,
            ("render", "--out") => once(&mut out, &flag, value()?.into())?,
            _ => return Err(Error::new(format!("Unknown option {flag} for {name}"))),
        }
    }
    let common = Common {
        renderer: renderer.unwrap_or_default(),
        helper,
        cache_dir,
    };
    if common.renderer == Renderer::Native {
        let needs_cpp = [
            ("--helper", common.helper.is_some()),
            ("--cache-dir", common.cache_dir.is_some()),
        ];
        if let Some((flag, _)) = needs_cpp.into_iter().find(|(_, given)| *given) {
            return Err(Error::new(format!("{flag} needs --renderer cpp")));
        }
        if let Some(pass) = pass.filter(|pass| *pass != Pass::Guide) {
            return Err(Error::new(format!(
                "--pass {} needs --renderer cpp; the native renderer draws the guide pass only",
                pass.name()
            )));
        }
    }
    Ok(match name.as_str() {
        "doctor" => Command::Doctor { common },
        "info" => Command::Info { common },
        _ => Command::Render {
            common,
            selection,
            pass: pass.unwrap_or(Pass::Guide),
            out,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_line(line: &str) -> Result<Command> {
        parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn render_options_become_a_selection() {
        let Command::Render {
            selection,
            pass,
            out,
            ..
        } = parse_line("render --renderer cpp --start 45 --frames 5 --pass wire --out a.mp4")
            .unwrap()
        else {
            panic!("not a render command");
        };
        assert_eq!(
            selection,
            Selection {
                shot: None,
                start: Some(45),
                frames: Some(5)
            }
        );
        assert_eq!((pass, out), (Pass::Wire, Some(PathBuf::from("a.mp4"))));
    }

    #[test]
    fn a_negative_start_reaches_range_checking() {
        let Command::Render { selection, .. } = parse_line("render --start -1").unwrap() else {
            panic!("not a render command");
        };
        assert_eq!(selection.start, Some(-1));
    }

    #[test]
    fn bad_input_is_refused() {
        for line in [
            "bogus",
            "render --shot",
            "render --shot two",
            "render --pass sepia",
            "render --nv",
            "render --shot 1 --shot 2",
            "render --start 1 --start 1",
            "render --frames 2 --frames 3",
            "render --pass wire --pass clean",
            "render --out a.mp4 --out b.mp4",
            "info --helper a --helper b",
            "doctor --cache-dir a --cache-dir b",
            "doctor --shot 1",
            "render --renderer gpu",
            "render --renderer cpp --renderer native",
            "render --helper h",
            "render --cache-dir c",
            "render --pass wire",
            "render --pass clean",
            "info --out x.mp4",
        ] {
            assert!(parse_line(line).is_err(), "accepted {line:?}");
        }
    }

    // Intent: native is the default renderer, and the C++ one is only an
    // explicit choice that unlocks the helper options and auxiliary passes.
    #[test]
    fn native_is_the_default_and_cpp_is_explicit() {
        let Command::Render { common, pass, .. } = parse_line("render").unwrap() else {
            panic!("not a render command");
        };
        assert_eq!((common.renderer, pass), (Renderer::Native, Pass::Guide));
        let Command::Render { common, pass, .. } =
            parse_line("render --renderer cpp --helper h --cache-dir c --pass wire").unwrap()
        else {
            panic!("not a render command");
        };
        assert_eq!(common.renderer, Renderer::Cpp);
        assert_eq!(common.helper, Some(PathBuf::from("h")));
        assert_eq!(pass, Pass::Wire);
        assert!(parse_line("render --pass guide").is_ok());
    }

    #[test]
    fn no_arguments_print_usage() {
        assert_eq!(parse_line("").unwrap(), Command::Help);
    }
}
