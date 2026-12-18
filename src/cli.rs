//! Command-line grammar. Parsing is pure so every rejection is testable.

use crate::{
    error::{Error, Result},
    helper::Pass,
    timing::Selection,
};
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub struct Common {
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
  doctor                 Check Python, Apple clang, FFmpeg, ffprobe and Metal
  info                   Print the Starter shot table
  render                 Export the Starter film, or part of it, as a verified MP4

Render options:
  --shot N               One shot, counting from 1
  --start F --frames N   Frames F..F+N, counting from 0 (either may be omitted)
  --pass NAME            guide (default), clean, wire, depth or ids
  --out FILE.mp4         Destination; never overwritten. Default renders/starter/

Options for every command:
  --helper EXE           Use this built helper instead of building the pinned one
  --cache-dir DIR        Where the C++ helper is built (default .build)
";

fn number(flag: &str, value: &str) -> Result<i64> {
    value
        .parse()
        .map_err(|_| Error::new(format!("{flag} needs a whole number, not {value:?}")))
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command> {
    let mut args = args.into_iter();
    let name = match args.next().as_deref() {
        None | Some("-h") | Some("--help") | Some("help") => return Ok(Command::Help),
        Some(name @ ("doctor" | "info" | "render")) => name.to_string(),
        Some(other) => return Err(Error::new(format!("Unknown command {other}"))),
    };
    let mut common = Common {
        helper: None,
        cache_dir: None,
    };
    let (mut selection, mut pass, mut out) = (Selection::default(), Pass::Guide, None);
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| Error::new(format!("{flag} needs a value")))
        };
        match (name.as_str(), flag.as_str()) {
            (_, "--helper") => common.helper = Some(value()?.into()),
            (_, "--cache-dir") => common.cache_dir = Some(value()?.into()),
            ("render", "--shot") => selection.shot = Some(number(&flag, &value()?)?),
            ("render", "--start") => selection.start = Some(number(&flag, &value()?)?),
            ("render", "--frames") => selection.frames = Some(number(&flag, &value()?)?),
            ("render", "--pass") => pass = value()?.parse()?,
            ("render", "--out") => out = Some(value()?.into()),
            _ => return Err(Error::new(format!("Unknown option {flag} for {name}"))),
        }
    }
    Ok(match name.as_str() {
        "doctor" => Command::Doctor { common },
        "info" => Command::Info { common },
        _ => Command::Render {
            common,
            selection,
            pass,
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
            "doctor --shot 1",
            "info --out x.mp4",
        ] {
            assert!(parse_line(line).is_err(), "accepted {line:?}");
        }
    }

    #[test]
    fn no_arguments_print_usage() {
        assert_eq!(parse_line("").unwrap(), Command::Help);
    }
}
