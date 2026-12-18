//! Command-line grammar. Parsing is pure so every rejection is testable.

use crate::{
    error::{Error, Result},
    helper::Pass,
    timing::Selection,
};
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub enum Command {
    Doctor,
    Info,
    Render {
        selection: Selection,
        pass: Pass,
        out: Option<PathBuf>,
    },
    Help,
}

pub const USAGE: &str = "\
Usage: motion-guide <command> [options]

Commands:
  doctor                 Check FFmpeg, ffprobe and Metal
  info                   Print the Starter shot table
  render                 Export the Starter film, or part of it, as a verified MP4

Render options:
  --shot N               One shot, counting from 1
  --start F --frames N   Frames F..F+N, counting from 0 (either may be omitted)
  --pass NAME            guide (default); clean, wire, depth and ids are not drawn yet
  --out FILE.mp4         Destination; never overwritten. Default renders/starter/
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

/// The options of the removed C++ renderer. They are refused by name, rather
/// than as unknown options, so a script that still passes one learns why.
const REMOVED_OPTIONS: [&str; 3] = ["--renderer", "--helper", "--cache-dir"];

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command> {
    let mut args = args.into_iter();
    let name = match args.next().as_deref() {
        None | Some("-h") | Some("--help") | Some("help") => return Ok(Command::Help),
        Some(name @ ("doctor" | "info" | "render")) => name.to_string(),
        Some(other) => return Err(Error::new(format!("Unknown command {other}"))),
    };
    let (mut selection, mut out) = (Selection::default(), None);
    let mut pass: Option<Pass> = None;
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| Error::new(format!("{flag} needs a value")))
        };
        match (name.as_str(), flag.as_str()) {
            (_, removed) if REMOVED_OPTIONS.contains(&removed) => {
                return Err(Error::new(format!(
                    "{removed} was removed with the C++ renderer. The Rust renderer is the only one; drop the option"
                )));
            }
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
    Ok(match name.as_str() {
        "doctor" => Command::Doctor,
        "info" => Command::Info,
        _ => Command::Render {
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
        } = parse_line("render --start 45 --frames 5 --pass wire --out a.mp4").unwrap()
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
            "doctor --shot 1",
            "info --out x.mp4",
        ] {
            assert!(parse_line(line).is_err(), "accepted {line:?}");
        }
    }

    // Intent: the C++ renderer was removed, so its options fail with an
    // error that says so, wherever they appear and whatever else is given.
    #[test]
    fn the_removed_cpp_options_are_refused_with_the_reason() {
        for line in [
            "render --renderer cpp",
            "render --renderer native",
            "render --helper h",
            "render --cache-dir c",
            "info --renderer cpp",
            "doctor --renderer cpp",
            "doctor --cache-dir c",
            "render --shot 1 --helper",
            "render --out a.mp4 --cache-dir c",
        ] {
            let error = parse_line(line).unwrap_err().to_string();
            assert!(
                error.contains("removed with the C++ renderer"),
                "{line}: {error}"
            );
        }
    }

    #[test]
    fn no_arguments_print_usage() {
        assert_eq!(parse_line("").unwrap(), Command::Help);
    }
}
