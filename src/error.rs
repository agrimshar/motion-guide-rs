//! Every failure the command line reports: a stable code, the exit class that
//! code belongs to, a message for the person and a next step. `CATALOG` is the
//! one list of codes; `docs/CLI.md` repeats it and a test keeps the two equal.

use serde_json::{Value, json};
use std::fmt;

/// What kind of failure it was, which decides the process exit status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// The command line was wrong.
    Usage,
    /// A tool, device or project folder is missing or unusable.
    Setup,
    /// A film's scene cannot be drawn.
    Scene,
    /// Rendering, encoding or verifying the MP4 failed.
    Render,
    /// A valid request was declined, usually to protect existing files.
    Refused,
}

impl Class {
    pub const ALL: [Class; 5] = [
        Class::Usage,
        Class::Setup,
        Class::Scene,
        Class::Render,
        Class::Refused,
    ];

    pub fn exit_status(self) -> i32 {
        match self {
            Class::Usage => 2,
            Class::Setup => 3,
            Class::Scene => 4,
            Class::Render => 5,
            Class::Refused => 6,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Class::Usage => "usage",
            Class::Setup => "setup",
            Class::Scene => "scene",
            Class::Render => "render",
            Class::Refused => "refused",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    UnknownCommand,
    UnknownOption,
    MissingValue,
    BadNumber,
    RepeatedOption,
    RemovedOption,
    BadPass,
    BadRange,
    BadName,
    MissingArgument,
    UnexpectedArgument,
    FfmpegMissing,
    FfprobeMissing,
    Libx264Missing,
    FfmpegColourUntagged,
    MetalUnavailable,
    FilmUnknown,
    FilmNotBuilt,
    ProjectNotFound,
    InvalidCamera,
    SceneTooLarge,
    RenderFailed,
    EncoderFailed,
    VerifyFailed,
    SidecarMissing,
    HardLinksUnsupported,
    OutputExists,
    PassUnavailable,
    FilmExists,
}

/// One row of the error table in `docs/CLI.md`.
pub struct Entry {
    pub code: Code,
    pub name: &'static str,
    pub class: Class,
    pub meaning: &'static str,
    pub next: &'static str,
}

const fn entry(
    code: Code,
    name: &'static str,
    class: Class,
    meaning: &'static str,
    next: &'static str,
) -> Entry {
    Entry {
        code,
        name,
        class,
        meaning,
        next,
    }
}

pub const CATALOG: [Entry; 29] = [
    entry(
        Code::UnknownCommand,
        "usage.unknown-command",
        Class::Usage,
        "The command is not one motion-guide has.",
        "Run `motion-guide help` to list the commands.",
    ),
    entry(
        Code::UnknownOption,
        "usage.unknown-option",
        Class::Usage,
        "The command does not take that option.",
        "Run `motion-guide help COMMAND` to list its options.",
    ),
    entry(
        Code::MissingValue,
        "usage.missing-value",
        Class::Usage,
        "An option that needs a value was given none.",
        "Write the value after the option, as in `--shot 2` or `--shot=2`.",
    ),
    entry(
        Code::BadNumber,
        "usage.bad-number",
        Class::Usage,
        "An option that needs a whole number got something else.",
        "Give a whole number such as 2 or 45.",
    ),
    entry(
        Code::RepeatedOption,
        "usage.repeated-option",
        Class::Usage,
        "An option was given more than once.",
        "Keep one copy of the option.",
    ),
    entry(
        Code::RemovedOption,
        "usage.removed-option",
        Class::Usage,
        "The option belonged to the removed C++ renderer.",
        "Drop the option; the Rust renderer is the only one.",
    ),
    entry(
        Code::BadPass,
        "usage.bad-pass",
        Class::Usage,
        "The pass name is not guide, clean, wire, depth or ids.",
        "Use `--pass guide`.",
    ),
    entry(
        Code::BadRange,
        "usage.bad-range",
        Class::Usage,
        "The shot or frame range is outside the film or mixes --shot with a range.",
        "Run `motion-guide info` for the shot table, then pick a shot or frames inside it.",
    ),
    entry(
        Code::BadName,
        "usage.bad-name",
        Class::Usage,
        "A film name must be lowercase letters, digits and hyphens, starting with a letter.",
        "Choose a name such as `my-film`.",
    ),
    entry(
        Code::MissingArgument,
        "usage.missing-argument",
        Class::Usage,
        "A required argument is missing.",
        "Run `motion-guide help COMMAND` for the arguments it needs.",
    ),
    entry(
        Code::UnexpectedArgument,
        "usage.unexpected-argument",
        Class::Usage,
        "The command was given an argument it does not take.",
        "Run `motion-guide help COMMAND` for the arguments it takes.",
    ),
    entry(
        Code::FfmpegMissing,
        "setup.ffmpeg-missing",
        Class::Setup,
        "ffmpeg was not found on PATH.",
        "Install FFmpeg with libx264 (`brew install ffmpeg`), open a new terminal and run `motion-guide doctor`.",
    ),
    entry(
        Code::FfprobeMissing,
        "setup.ffprobe-missing",
        Class::Setup,
        "ffprobe was not found on PATH.",
        "Install an FFmpeg build that includes ffprobe, open a new terminal and run `motion-guide doctor`.",
    ),
    entry(
        Code::Libx264Missing,
        "setup.libx264-missing",
        Class::Setup,
        "This FFmpeg build has no libx264 encoder.",
        "Install an FFmpeg build with libx264 (`brew install ffmpeg`).",
    ),
    entry(
        Code::FfmpegColourUntagged,
        "setup.ffmpeg-colour-untagged",
        Class::Setup,
        "A test encode did not come back tagged BT.709, so exports would fail verification.",
        "Switch to another FFmpeg build (docs/SETUP.md names a known case), then run `motion-guide doctor`.",
    ),
    entry(
        Code::MetalUnavailable,
        "setup.metal-unavailable",
        Class::Setup,
        "No Metal device could draw a frame.",
        "Run on an Apple Silicon Mac in a desktop session, not a virtual machine without a GPU.",
    ),
    entry(
        Code::FilmUnknown,
        "setup.film-unknown",
        Class::Setup,
        "No film has that name.",
        "Run `motion-guide list` for the film names.",
    ),
    entry(
        Code::FilmNotBuilt,
        "setup.film-not-built",
        Class::Setup,
        "The film file exists but this build does not include it yet.",
        "Run `cargo build --release`, then run the command again.",
    ),
    entry(
        Code::ProjectNotFound,
        "setup.project-not-found",
        Class::Setup,
        "The current folder is not inside a motion-guide checkout.",
        "Run `cd` into the motion-guide folder, then try again.",
    ),
    entry(
        Code::InvalidCamera,
        "scene.invalid-camera",
        Class::Scene,
        "A frame's camera, lens or sun cannot be drawn.",
        "Fix the camera in the film at the frame and shot named; keep the camera apart from its target and not straight above or below it.",
    ),
    entry(
        Code::SceneTooLarge,
        "scene.too-large",
        Class::Scene,
        "A frame has more triangles than the GPU can hold in one buffer.",
        "Remove or simplify objects in the shot named, then render again.",
    ),
    entry(
        Code::RenderFailed,
        "render.renderer-failed",
        Class::Render,
        "The renderer stopped before it finished the frames.",
        "Read the renderer log in the message, run `motion-guide doctor`, then try again.",
    ),
    entry(
        Code::EncoderFailed,
        "render.encoder-failed",
        Class::Render,
        "FFmpeg could not encode the frames.",
        "Read the FFmpeg log in the message and run `motion-guide doctor`.",
    ),
    entry(
        Code::VerifyFailed,
        "render.verify-failed",
        Class::Render,
        "The finished MP4 does not match what was requested.",
        "Nothing was kept. Run `motion-guide doctor`, then render again.",
    ),
    entry(
        Code::SidecarMissing,
        "render.sidecar-missing",
        Class::Render,
        "No export record sits beside the MP4, so its frames cannot be checked.",
        "Use an MP4 that `motion-guide render` wrote, with its .json file beside it.",
    ),
    entry(
        Code::HardLinksUnsupported,
        "render.hard-links-unsupported",
        Class::Render,
        "The destination volume cannot hold hard links.",
        "Write to an APFS volume, for example with `--out renders/NAME.mp4`.",
    ),
    entry(
        Code::OutputExists,
        "refused.output-exists",
        Class::Refused,
        "The output already exists and is never overwritten.",
        "Choose another `--out`, or leave `--out` off to get the next free take.",
    ),
    entry(
        Code::PassUnavailable,
        "refused.pass-unavailable",
        Class::Refused,
        "The clean, wire, depth and ids passes are not drawn yet.",
        "Use the guide pass, which is the default.",
    ),
    entry(
        Code::FilmExists,
        "refused.film-exists",
        Class::Refused,
        "A film with that name exists, or the name belongs to Starter.",
        "Choose another name, or edit the existing film file.",
    ),
];

impl Code {
    pub fn entry(self) -> &'static Entry {
        CATALOG
            .iter()
            .find(|entry| entry.code == self)
            .expect("every code has a catalog row")
    }
}

/// Where a scene failed, so the film can be fixed at that moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneSpot {
    pub frame: u32,
    pub shot: u32,
}

/// A failure message written for the person running the CLI.
#[derive(Debug, Clone)]
pub struct Error {
    code: Code,
    message: String,
    hint: Option<String>,
    spot: Option<SceneSpot>,
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// A failure with no more specific code: the renderer stopped.
    pub fn new(message: impl Into<String>) -> Self {
        Self::coded(Code::RenderFailed, message)
    }

    pub fn coded(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            hint: None,
            spot: None,
        }
    }

    /// Replace the catalog's general next step with one specific to this case.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn at(mut self, spot: SceneSpot) -> Self {
        self.spot = Some(spot);
        self
    }

    pub fn context(mut self, what: &str) -> Self {
        self.message = format!("{what}: {}", self.message);
        self
    }

    pub fn code(&self) -> Code {
        self.code
    }

    pub fn class(&self) -> Class {
        self.code.entry().class
    }

    pub fn spot(&self) -> Option<SceneSpot> {
        self.spot
    }

    pub fn next_step(&self) -> &str {
        self.hint.as_deref().unwrap_or(self.code.entry().next)
    }

    /// The error as `--json` prints it on stderr.
    pub fn to_json(&self) -> Value {
        let entry = self.code.entry();
        let mut object = json!({
            "schema": "motion-guide.error.v1",
            "code": entry.name,
            "class": entry.class.name(),
            "exit": entry.class.exit_status(),
            "message": self.message,
            "hint": self.next_step(),
        });
        if let Some(spot) = self.spot {
            object["frame"] = spot.frame.into();
            object["shot"] = spot.shot.into();
        }
        object
    }

    /// Read back an error that `to_json` printed, as when the renderer
    /// process reports its own failure to the exporter.
    pub fn from_json(line: &str) -> Option<Error> {
        let value: Value = serde_json::from_str(line).ok()?;
        if value["schema"] != "motion-guide.error.v1" {
            return None;
        }
        let name = value["code"].as_str()?;
        let entry = CATALOG.iter().find(|entry| entry.name == name)?;
        let mut error = Error::coded(entry.code, value["message"].as_str()?);
        if let Some(hint) = value["hint"].as_str().filter(|hint| *hint != entry.next) {
            error = error.hint(hint);
        }
        if let (Some(frame), Some(shot)) = (value["frame"].as_u64(), value["shot"].as_u64()) {
            error = error.at(SceneSpot {
                frame: frame as u32,
                shot: shot as u32,
            });
        }
        Some(error)
    }

    /// The error as a person reads it on stderr.
    pub fn to_text(&self) -> String {
        format!(
            "error[{}]: {}\nnext: {}",
            self.code.entry().name,
            self.message,
            self.next_step()
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::new(error.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::new(error.to_string())
    }
}

/// The error table exactly as `motion-guide help errors` prints it and
/// `docs/CLI.md` repeats it.
pub fn catalog_text() -> String {
    let mut text =
        String::from("Exit status by class: usage 2, setup 3, scene 4, render 5, refused 6.\n");
    for class in Class::ALL {
        text += &format!("\n{} (exit {})\n", class.name(), class.exit_status());
        for entry in CATALOG.iter().filter(|entry| entry.class == class) {
            text += &format!(
                "  {}\n    {}\n    next: {}\n",
                entry.name, entry.meaning, entry.next
            );
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    // Intent: each code appears once and starts with its class, so a code
    // names its exit status wherever it is read.
    #[test]
    fn catalog_codes_are_unique_and_start_with_their_class() {
        let mut seen = std::collections::HashSet::new();
        for entry in &CATALOG {
            assert!(seen.insert(entry.name), "{} is listed twice", entry.name);
            assert!(
                entry.name.starts_with(&format!("{}.", entry.class.name())),
                "{}",
                entry.name
            );
            assert_eq!(entry.code.entry().name, entry.name);
        }
    }

    // Intent: the renderer process reports its error as JSON and the exporter
    // reads it back with the same code, hint and place.
    #[test]
    fn an_error_survives_the_trip_through_json() {
        let sent = Error::coded(Code::InvalidCamera, "bad lens")
            .at(SceneSpot { frame: 52, shot: 2 })
            .hint("Raise the lens");
        let read = Error::from_json(&sent.to_json().to_string()).unwrap();
        assert_eq!(read.code(), Code::InvalidCamera);
        assert_eq!(read.spot(), Some(SceneSpot { frame: 52, shot: 2 }));
        assert_eq!(read.next_step(), "Raise the lens");
        assert_eq!(read.to_string(), "bad lens");
        for other in [
            "",
            "Hardware adapter: Metal",
            r#"{"schema":"x"}"#,
            r#"{"schema":"motion-guide.error.v1","code":"nope","message":"m"}"#,
        ] {
            assert!(Error::from_json(other).is_none(), "{other}");
        }
    }

    #[test]
    fn a_scene_error_prints_its_frame_and_shot_as_json() {
        let error = Error::coded(Code::InvalidCamera, "bad lens")
            .at(SceneSpot { frame: 52, shot: 2 })
            .hint("Raise the lens");
        let json = error.to_json();
        assert_eq!(json["code"], "scene.invalid-camera");
        assert_eq!(
            (json["exit"].clone(), json["frame"].clone()),
            (4.into(), 52.into())
        );
        assert_eq!(json["shot"], 2);
        assert_eq!(json["hint"], "Raise the lens");
    }
}
