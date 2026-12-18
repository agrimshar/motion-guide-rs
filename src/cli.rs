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
  --pass NAME            guide (default); clean, wire, depth and ids use the C++ renderer
  --out FILE.mp4         Destination; never overwritten. Default renders/starter/

Options for every command:
  --renderer NAME        native (default): wgpu on Metal, written in Rust.
                         cpp: the pinned upstream C++ renderer, as a comparison
  --helper EXE           Use this built C++ helper instead of building the pinned one (implies cpp)
  --cache-dir DIR        Where the C++ helper is built, default .build (implies cpp)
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
    // Options that only the C++ renderer understands keep selecting it, as
    // they did before the native renderer existed; asking for both is an error.
    let cpp_only = [
        ("--helper", helper.is_some()),
        ("--cache-dir", cache_dir.is_some()),
        ("--pass", pass.is_some_and(|pass| pass != Pass::Guide)),
    ];
    let renderer = match (renderer, cpp_only.iter().find(|(_, given)| *given)) {
        (Some(Renderer::Native), Some((flag, _))) => {
            return Err(Error::new(format!(
                "{flag} needs --renderer cpp; the native renderer draws the guide pass only"
            )));
        }
        (Some(renderer), _) => renderer,
        (None, Some(_)) => Renderer::Cpp,
        (None, None) => Renderer::Native,
    };
    let common = Common {
        renderer,
        helper,
        cache_dir,
    };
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
            "render --renderer native --helper h",
            "render --renderer native --cache-dir c",
            "render --renderer native --pass wire",
            "render --renderer native --pass clean",
            "info --out x.mp4",
        ] {
            assert!(parse_line(line).is_err(), "accepted {line:?}");
        }
    }

    // Intent: native is the default renderer; the C++ one is chosen by name,
    // or implicitly by an option only it has, so existing scripts keep working.
    #[test]
    fn native_is_the_default_and_cpp_only_options_select_cpp() {
        let renderer = |line: &str| match parse_line(line).unwrap() {
            Command::Render { common, .. } | Command::Info { common } => common.renderer,
            other => panic!("unexpected {other:?}"),
        };
        for (line, expected) in [
            ("render", Renderer::Native),
            ("render --pass guide", Renderer::Native),
            ("render --renderer cpp", Renderer::Cpp),
            ("render --helper h", Renderer::Cpp),
            ("render --pass wire", Renderer::Cpp),
            ("render --pass clean", Renderer::Cpp),
            ("info --cache-dir c", Renderer::Cpp),
        ] {
            assert_eq!(renderer(line), expected, "{line}");
        }
    }

    #[test]
    fn no_arguments_print_usage() {
        assert_eq!(parse_line("").unwrap(), Command::Help);
    }
}
