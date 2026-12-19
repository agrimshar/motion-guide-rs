//! Command-line grammar and help text. Parsing is pure so every rejection is
//! testable; `docs/CLI.md` repeats the help text and a test keeps them equal.

use crate::{
    error::{Code, Error, Result},
    helper::Pass,
    timing::Selection,
};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    Overview,
    Doctor,
    List,
    Info,
    New,
    Render,
    Stills,
    Errors,
}

impl Topic {
    pub const ALL: [Topic; 8] = [
        Topic::Overview,
        Topic::Doctor,
        Topic::List,
        Topic::Info,
        Topic::New,
        Topic::Render,
        Topic::Stills,
        Topic::Errors,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Topic::Overview => "overview",
            Topic::Doctor => "doctor",
            Topic::List => "list",
            Topic::Info => "info",
            Topic::New => "new",
            Topic::Render => "render",
            Topic::Stills => "stills",
            Topic::Errors => "errors",
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Help(Topic),
    Version,
    Doctor,
    List,
    Info {
        film: Option<String>,
    },
    New {
        name: String,
    },
    Render {
        film: Option<String>,
        selection: Selection,
        pass: Pass,
        out: Option<PathBuf>,
    },
    Stills {
        file: PathBuf,
        out: Option<PathBuf>,
    },
}

#[derive(Debug, PartialEq)]
pub struct Invocation {
    pub json: bool,
    pub command: Command,
}

pub const OVERVIEW: &str = "\
motion-guide: export a film as a verified silent 1080p MP4 on an Apple Silicon Mac.

Usage: motion-guide <command> [options]

Commands:
  doctor    Check FFmpeg, ffprobe and Metal
  list      List the films
  info      Show a film's shots, frames and cuts
  new       Start a film of your own from the Starter template
  render    Export a film, or part of it, as a verified MP4
  stills    Write PNG frames from an exported MP4 to check shots and cuts
  help      Show help for a command, or `help errors` for every error code

Options:
  -h, --help     Show help; `COMMAND --help` shows a command's own
  -V, --version  Print the version and the upstream pin
  --json         Print one JSON object on stdout; errors go to stderr as JSON

Exit status: 0 success, 2 usage, 3 setup, 4 scene, 5 render or verify, 6 refused.
";

pub const DOCTOR_HELP: &str = "\
Usage: motion-guide doctor [--json]

Check everything an export needs: FFmpeg with libx264, ffprobe, a test encode
that must come back tagged BT.709, and a Metal device that draws one frame.
The report of every check is printed on stdout, even when one fails. The exit
status is that of the first failing check: 3 for a missing tool, an FFmpeg
that does not tag BT.709 or no Metal device, 5 if the test encode itself
fails. Each failure names the fix. When ffmpeg or ffprobe fails, the test
encode is skipped, not failed.
";

pub const LIST_HELP: &str = "\
Usage: motion-guide list [--json]

List the films: Starter, and each file in films/ that this build includes,
with frame rate, frames, seconds and shots. A file in films/ that this build
does not include yet is marked not built.
";

pub const INFO_HELP: &str = "\
Usage: motion-guide info [FILM] [--json]

Show a film's frame rate, total frames, seconds and shot table, and the frames
where each cut falls. FILM defaults to starter.
";

pub const NEW_HELP: &str = "\
Usage: motion-guide new NAME [--json]

Copy the Starter film to films/NAME.rs. NAME is lowercase letters, digits and
hyphens, starting with a letter. Edit the file, then run `cargo build --release`
so the program includes the film.
An existing film is never overwritten.
";

pub const RENDER_HELP: &str = "\
Usage: motion-guide render [FILM] [options]

Export a film, or part of it, as an MP4 plus a .json record, both verified.
FILM defaults to starter.

Options:
  --shot N               One shot, counting from 1
  --start F --frames N   Frames F..F+N, counting from 0 (either may be omitted)
  --pass NAME            guide (default); clean, wire, depth and ids are not drawn yet
  --out FILE.mp4         Destination; an existing file is refused.
                         Default renders/FILM/FILM-guide[-suffix][-takeN].mp4,
                         taking the next free take
  --json                 Print one JSON object on stdout when the export is done
";

pub const STILLS_HELP: &str = "\
Usage: motion-guide stills FILE.mp4 [--out DIR] [--json]

Verify an MP4 that `render` wrote, then write PNGs of each shot's first, middle
and last frame and of both sides of each cut, decoded from the MP4 itself.
FILE.json must sit beside it. Default DIR is FILE-stills, taking the next free
-takeN; an existing --out folder is refused.
";

pub const ERRORS_HELP_HEADING: &str = "Every error code, with its exit status and next step.\n\
A command in a `next:` line is written `motion-guide COMMAND`. Run it as\n\
`cargo run --release -- COMMAND`, or as `target/release/motion-guide COMMAND`\n\
after `cargo build --release`.\n\n";

pub const HELP_TOPIC_LINE: &str = "Run `motion-guide help` to list the commands.";

/// The help for a topic, exactly as `docs/CLI.md` repeats it.
pub fn help_text(topic: Topic) -> String {
    match topic {
        Topic::Overview => OVERVIEW.to_string(),
        Topic::Doctor => DOCTOR_HELP.to_string(),
        Topic::List => LIST_HELP.to_string(),
        Topic::Info => INFO_HELP.to_string(),
        Topic::New => NEW_HELP.to_string(),
        Topic::Render => RENDER_HELP.to_string(),
        Topic::Stills => STILLS_HELP.to_string(),
        Topic::Errors => format!("{ERRORS_HELP_HEADING}{}", crate::error::catalog_text()),
    }
}

const COMMANDS: [&str; 7] = ["doctor", "list", "info", "new", "render", "stills", "help"];

/// The options of the removed C++ renderer. They are refused by name, rather
/// than as unknown options, so a script that still passes one learns why.
const REMOVED_OPTIONS: [&str; 3] = ["--renderer", "--helper", "--cache-dir"];

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (diagonal + usize::from(ca != *cb))
                .min(row[j] + 1)
                .min(above + 1);
            diagonal = above;
        }
    }
    row[b.len()]
}

/// The candidate closest to `given`, when it is close enough to be a typo.
pub fn did_you_mean<'a>(
    given: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let limit = (given.chars().count() / 3).clamp(1, 3);
    candidates
        .into_iter()
        .map(|candidate| (edit_distance(given, candidate), candidate))
        .filter(|(distance, _)| *distance <= limit)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate)
}

/// An error that adds "Did you mean X?" and a next step naming X when a
/// candidate is close.
pub fn with_suggestion<'a>(
    code: Code,
    message: String,
    given: &str,
    candidates: impl IntoIterator<Item = &'a str>,
    fix: impl Fn(&str) -> String,
) -> Error {
    match did_you_mean(given, candidates) {
        Some(candidate) => {
            Error::coded(code, format!("{message}. Did you mean {candidate}?")).hint(fix(candidate))
        }
        None => Error::coded(code, message),
    }
}

fn number(flag: &str, value: &str) -> Result<i64> {
    value.parse().map_err(|_| {
        Error::coded(
            Code::BadNumber,
            format!("{flag} needs a whole number, not {value:?}"),
        )
    })
}

/// Store a flag's value, refusing a second one: with `--shot 1 --shot 2` there
/// is no telling which the user meant.
fn once<T>(slot: &mut Option<T>, flag: &str, value: T) -> Result<()> {
    match slot.replace(value) {
        None => Ok(()),
        Some(_) => Err(Error::coded(
            Code::RepeatedOption,
            format!("{flag} was given more than once"),
        )),
    }
}

/// Which pass the user named. The four extra passes are refused here so the
/// reason never depends on FFmpeg, the film or the output path.
fn pass_named(text: &str) -> Result<Pass> {
    let pass: Pass = text.parse().map_err(|_: Error| {
        with_suggestion(
            Code::BadPass,
            format!("Unknown pass {text:?}"),
            text,
            ["guide", "clean", "wire", "depth", "ids"],
            |name| format!("Use `--pass {name}`."),
        )
    })?;
    match pass {
        Pass::Guide => Ok(pass),
        other => Err(Error::coded(
            Code::PassUnavailable,
            format!(
                "The {} pass is not available yet; only the guide pass is drawn",
                other.name()
            ),
        )),
    }
}

fn options_of(command: &str) -> &'static [&'static str] {
    match command {
        "render" => &["--shot", "--start", "--frames", "--pass", "--out"],
        "stills" => &["--out"],
        _ => &[],
    }
}

/// One argument split at `=` when it is a long option written `--flag=value`.
struct Token {
    text: String,
    inline: Option<String>,
}

fn tokens(args: Vec<String>) -> Vec<Token> {
    args.into_iter()
        .map(|arg| match arg.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => Token {
                text: flag.to_string(),
                inline: Some(value.to_string()),
            },
            _ => Token {
                text: arg,
                inline: None,
            },
        })
        .collect()
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Invocation> {
    let all = tokens(args.into_iter().collect());
    if all.iter().any(|t| t.text == "--json" && t.inline.is_some()) {
        return Err(Error::coded(
            Code::UnexpectedArgument,
            "--json takes no value",
        ));
    }
    let json = all.iter().any(|t| t.text == "--json");
    let mut tokens = all.into_iter().filter(|t| t.text != "--json");
    let invoke = |command| Ok(Invocation { json, command });
    let Some(first) = tokens.next() else {
        return invoke(Command::Help(Topic::Overview));
    };
    let rest: Vec<Token> = tokens.collect();
    let name = match first.text.as_str() {
        "-h" | "--help" => return invoke(Command::Help(Topic::Overview)),
        "-V" | "--version" => return invoke(Command::Version),
        "help" => return parse_help(&rest, json),
        name if COMMANDS.contains(&name) => name.to_string(),
        other if other.starts_with('-') => {
            return Err(Error::coded(
                Code::UnknownOption,
                format!("Unknown option {other} before a command"),
            ));
        }
        other => {
            return Err(with_suggestion(
                Code::UnknownCommand,
                format!("Unknown command {other:?}"),
                other,
                COMMANDS,
                |name| format!("Run `motion-guide {name} --help`."),
            ));
        }
    };

    if rest.iter().any(|t| t.text == "-h" || t.text == "--help") {
        return invoke(Command::Help(topic_of(&name)));
    }

    let (mut selection, mut out) = (Selection::default(), None);
    let mut pass: Option<Pass> = None;
    let mut positionals: Vec<String> = Vec::new();
    let mut flags = rest.into_iter();
    while let Some(Token { text: flag, inline }) = flags.next() {
        if !flag.starts_with('-') || flag == "-" {
            positionals.push(flag);
            continue;
        }
        if REMOVED_OPTIONS.contains(&flag.as_str()) {
            return Err(Error::coded(
                Code::RemovedOption,
                format!(
                    "{flag} was removed with the C++ renderer. The Rust renderer is the only one; drop the option"
                ),
            ));
        }
        if !options_of(&name).contains(&flag.as_str()) {
            return Err(with_suggestion(
                Code::UnknownOption,
                format!("Unknown option {flag} for {name}"),
                &flag,
                options_of(&name).iter().copied(),
                |option| format!("Use {option}, or run `motion-guide {name} --help`."),
            ));
        }
        let value = match inline {
            Some(value) => value,
            None => {
                let token = flags.next().ok_or_else(|| {
                    Error::coded(Code::MissingValue, format!("{flag} needs a value"))
                })?;
                // `--out --shot 2` is a missing value, not a folder named
                // `--shot`. A signed number such as -5 is still a value.
                if token.text.starts_with('-') && token.text.parse::<i64>().is_err() {
                    return Err(Error::coded(
                        Code::MissingValue,
                        format!("{flag} needs a value, but the next word is {}", token.text),
                    )
                    .hint(format!(
                        "Write the value after {flag}, or {flag}=VALUE; start a path that begins with - with ./"
                    )));
                }
                match token.inline {
                    Some(value) => format!("{}={value}", token.text),
                    None => token.text,
                }
            }
        };
        match (name.as_str(), flag.as_str()) {
            ("render", "--shot") => once(&mut selection.shot, &flag, number(&flag, &value)?)?,
            ("render", "--start") => once(&mut selection.start, &flag, number(&flag, &value)?)?,
            ("render", "--frames") => once(&mut selection.frames, &flag, number(&flag, &value)?)?,
            ("render", "--pass") => once(&mut pass, &flag, pass_named(&value)?)?,
            ("render" | "stills", "--out") => once(&mut out, &flag, PathBuf::from(value))?,
            _ => unreachable!("options_of lists exactly the options matched here"),
        }
    }

    let mut positionals = positionals.into_iter();
    let command = match name.as_str() {
        "doctor" => Command::Doctor,
        "list" => Command::List,
        "info" => Command::Info {
            film: positionals.next(),
        },
        "new" => Command::New {
            name: positionals.next().ok_or_else(|| {
                Error::coded(Code::MissingArgument, "new needs a film name")
                    .hint("Run `motion-guide new my-film`.")
            })?,
        },
        "stills" => Command::Stills {
            file: positionals.next().map(PathBuf::from).ok_or_else(|| {
                Error::coded(Code::MissingArgument, "stills needs the MP4 to read")
                    .hint("Run `motion-guide stills renders/starter/starter-guide.mp4`.")
            })?,
            out,
        },
        _ => Command::Render {
            film: positionals.next(),
            selection,
            pass: pass.unwrap_or(Pass::Guide),
            out,
        },
    };
    if let Some(extra) = positionals.next() {
        return Err(Error::coded(
            Code::UnexpectedArgument,
            format!("{name} does not take the argument {extra:?}"),
        ));
    }
    invoke(command)
}

fn topic_of(command: &str) -> Topic {
    Topic::ALL
        .into_iter()
        .find(|topic| topic.name() == command)
        .unwrap_or(Topic::Overview)
}

fn parse_help(rest: &[Token], json: bool) -> Result<Invocation> {
    let command = match rest.iter().collect::<Vec<_>>().as_slice() {
        [] => Command::Help(Topic::Overview),
        [word] => match Topic::ALL.into_iter().find(|t| t.name() == word.text) {
            Some(topic) => Command::Help(topic),
            None => {
                return Err(with_suggestion(
                    Code::UnknownCommand,
                    format!("No help topic {:?}", word.text),
                    &word.text,
                    Topic::ALL.iter().map(|t| t.name()),
                    |name| format!("Run `motion-guide help {name}`."),
                ));
            }
        },
        [_, extra, ..] => {
            return Err(Error::coded(
                Code::UnexpectedArgument,
                format!("help takes one topic, not {:?}", extra.text),
            ));
        }
    };
    Ok(Invocation { json, command })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_line(line: &str) -> Result<Invocation> {
        parse(line.split_whitespace().map(String::from))
    }

    fn command(line: &str) -> Command {
        parse_line(line).unwrap().command
    }

    #[test]
    fn render_options_become_a_selection() {
        let Command::Render {
            film,
            selection,
            pass,
            out,
        } = command("render alpha --start 45 --frames 5 --pass guide --out a.mp4")
        else {
            panic!("not a render command");
        };
        assert_eq!(film.as_deref(), Some("alpha"));
        assert_eq!(
            selection,
            Selection {
                shot: None,
                start: Some(45),
                frames: Some(5)
            }
        );
        assert_eq!((pass, out), (Pass::Guide, Some(PathBuf::from("a.mp4"))));
    }

    // Intent: `--flag=value` means the same as `--flag value`, for every
    // option that takes a value, and the value may itself contain `=`.
    #[test]
    fn flag_equals_value_is_the_same_as_flag_space_value() {
        assert_eq!(
            command("render --shot=2 --out=a=b.mp4"),
            command("render --shot 2 --out a=b.mp4")
        );
        assert_eq!(
            command("stills clip.mp4 --out=dir"),
            command("stills clip.mp4 --out dir")
        );
    }

    // Intent: a flag after a value-taking option is not that option's value,
    // so `stills a.mp4 --out --bogus` cannot name a folder `--bogus`; an
    // explicit `=` still takes any text.
    #[test]
    fn a_flag_shaped_word_is_never_swallowed_as_a_value() {
        let Command::Stills { out, .. } = command("stills a.mp4 --out=-odd") else {
            panic!("not a stills command");
        };
        assert_eq!(out, Some(PathBuf::from("-odd")));
        let Command::Render { selection, .. } = command("render --start -1 --frames 3") else {
            panic!("not a render command");
        };
        assert_eq!((selection.start, selection.frames), (Some(-1), Some(3)));
        let error = parse_line("stills a.mp4 --out --bogus").unwrap_err();
        assert!(error.to_string().contains("--bogus"), "{error}");
    }

    #[test]
    fn a_negative_start_reaches_range_checking() {
        let Command::Render { selection, .. } = command("render --start -1") else {
            panic!("not a render command");
        };
        assert_eq!(selection.start, Some(-1));
    }

    // Intent: every bad command line fails with the documented usage code.
    #[test]
    fn bad_input_is_refused_with_its_code() {
        for (line, code) in [
            ("bogus", Code::UnknownCommand),
            ("render --shot", Code::MissingValue),
            ("stills a.mp4 --out --shot", Code::MissingValue),
            ("render --out --pass guide", Code::MissingValue),
            ("render --shot --json", Code::MissingValue),
            ("render --shot two", Code::BadNumber),
            ("render --shot=", Code::BadNumber),
            ("render --pass sepia", Code::BadPass),
            ("render --nv", Code::UnknownOption),
            ("--nv", Code::UnknownOption),
            ("render --shot 1 --shot 2", Code::RepeatedOption),
            ("render --start 1 --start 1", Code::RepeatedOption),
            ("render --frames 2 --frames 3", Code::RepeatedOption),
            ("render --pass guide --pass guide", Code::RepeatedOption),
            ("render --out a.mp4 --out b.mp4", Code::RepeatedOption),
            ("doctor --shot 1", Code::UnknownOption),
            ("info --out x.mp4", Code::UnknownOption),
            ("info a b", Code::UnexpectedArgument),
            ("new", Code::MissingArgument),
            ("stills", Code::MissingArgument),
            ("render --json=1", Code::UnexpectedArgument),
            ("help render extra", Code::UnexpectedArgument),
            ("help nonsense", Code::UnknownCommand),
        ] {
            assert_eq!(parse_line(line).unwrap_err().code(), code, "{line}");
        }
    }

    // Intent: a near miss names the right command or option, and the next
    // step repeats it, so an agent can retry without guessing.
    #[test]
    fn a_misspelling_gets_a_did_you_mean_and_a_next_step() {
        for (line, suggestion, hint) in [
            ("rendr", "render", "motion-guide render --help"),
            ("docter", "doctor", "motion-guide doctor --help"),
            ("render --shott 2", "--shot", "Use --shot"),
            ("render --frame 3", "--frames", "Use --frames"),
            ("render --pass guid", "guide", "--pass guide"),
            ("help rendr", "render", "motion-guide help render"),
        ] {
            let error = parse_line(line).unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains(&format!("Did you mean {suggestion}?")),
                "{line}: {error}"
            );
            assert!(
                error.next_step().contains(hint),
                "{line}: {}",
                error.next_step()
            );
        }
        let error = parse_line("zzzzzz").unwrap_err();
        assert!(!error.to_string().contains("Did you mean"), "{error}");
    }

    // Intent: the C++ renderer was removed, so its options fail with an
    // error that says so, wherever they appear and whatever else is given.
    #[test]
    fn the_removed_cpp_options_are_refused_with_the_reason() {
        for line in [
            "render --renderer cpp",
            "render --renderer=native",
            "render --helper h",
            "render --cache-dir c",
            "info --renderer cpp",
            "doctor --renderer cpp",
            "doctor --cache-dir c",
            "render --shot 1 --helper",
            "render --out a.mp4 --cache-dir c",
        ] {
            let error = parse_line(line).unwrap_err();
            assert_eq!(error.code(), Code::RemovedOption, "{line}");
            assert!(
                error.to_string().contains("removed with the C++ renderer"),
                "{line}: {error}"
            );
        }
    }

    // Intent: the four passes that are not drawn yet are refused by the
    // parser, so the reason never depends on FFmpeg or the output path.
    #[test]
    fn passes_that_are_not_drawn_yet_are_refused_with_the_reason() {
        for pass in ["clean", "wire", "depth", "ids"] {
            let error = parse_line(&format!("render --pass {pass}")).unwrap_err();
            assert_eq!(error.code(), Code::PassUnavailable);
            assert!(
                error
                    .to_string()
                    .contains(&format!("The {pass} pass is not available yet")),
                "{error}"
            );
        }
        assert!(parse_line("render --pass guide").is_ok());
    }

    // Intent: help is reachable as `help`, `COMMAND --help`, `help COMMAND`
    // and `-h`, and all of them say the same thing.
    #[test]
    fn help_is_reachable_every_documented_way() {
        assert_eq!(command(""), Command::Help(Topic::Overview));
        for same in ["help", "--help", "-h", "help overview"] {
            assert_eq!(command(same), Command::Help(Topic::Overview), "{same}");
        }
        for topic in ["doctor", "list", "info", "new", "render", "stills"] {
            let expected = command(&format!("help {topic}"));
            assert_eq!(command(&format!("{topic} --help")), expected);
            assert_eq!(command(&format!("{topic} -h")), expected);
        }
        // --help wins over otherwise invalid arguments.
        assert_eq!(
            command("render --shot --help"),
            Command::Help(Topic::Render)
        );
        assert_eq!(command("help errors"), Command::Help(Topic::Errors));
    }

    #[test]
    fn version_and_json_are_recognised_anywhere_they_are_documented() {
        assert_eq!(command("--version"), Command::Version);
        assert_eq!(command("-V"), Command::Version);
        assert!(parse_line("info --json").unwrap().json);
        assert!(parse_line("--json info").unwrap().json);
        assert!(!parse_line("info").unwrap().json);
        assert_eq!(
            command("info starter --json"),
            Command::Info {
                film: Some("starter".into())
            }
        );
    }

    #[test]
    fn edit_distance_counts_single_edits() {
        assert_eq!(edit_distance("render", "rendr"), 1);
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("", "abc"), 3);
    }
}
