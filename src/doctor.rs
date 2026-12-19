//! Check every tool an export needs, and say what is missing.

use crate::{
    error::{Code, Error, Result},
    export::{self, Stage, ffmpeg_arguments, tool_error, tool_version, verify_file},
    helper::{self, FRAME_BYTES, HEIGHT, WIDTH},
    native::films::STARTER,
    probe::Expected,
};
use serde_json::{Value, json};
use std::process::Command;

pub struct Check {
    pub name: &'static str,
    pub outcome: Result<String>,
    /// The check did not run because a tool it needs failed its own check.
    /// Its outcome is then not a failure of its own.
    pub skipped: bool,
}

impl Check {
    fn ran(name: &'static str, outcome: Result<String>) -> Check {
        Check {
            name,
            outcome,
            skipped: false,
        }
    }
}

/// Whether `ffmpeg -encoders` lists the libx264 encoder.
pub fn lists_libx264(encoders: &str) -> bool {
    encoders
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some("libx264"))
}

fn libx264() -> Result<String> {
    let version = tool_version("ffmpeg")?;
    let encoders = Command::new("ffmpeg")
        .args(["-hide_banner", "-encoders"])
        .output()
        .map_err(|e| tool_error("ffmpeg", &e))?;
    if lists_libx264(&String::from_utf8_lossy(&encoders.stdout)) {
        Ok(format!("{version} with libx264"))
    } else {
        Err(Error::coded(
            Code::Libx264Missing,
            format!("{version} lacks the libx264 encoder"),
        ))
    }
}

const ROUNDTRIP_FRAMES: u32 = 2;

/// Encode two grey frames the way an export does and verify the file the way
/// an export does, so an FFmpeg that cannot tag BT.709 is found here and not
/// after a long render.
fn encode_roundtrip() -> Result<String> {
    encode_roundtrip_in(&std::env::temp_dir())
}

fn encode_roundtrip_in(scratch_parent: &std::path::Path) -> Result<String> {
    export::install_signal_cleanup()?;
    let stage = Stage::create(scratch_parent)?;
    encode_into(&stage.path().join("check.mp4"))
}

fn encode_into(out: &std::path::Path) -> Result<String> {
    let mut command = Command::new("ffmpeg");
    command.args(ffmpeg_arguments(24, out));
    let frame = vec![0x80u8; FRAME_BYTES * ROUNDTRIP_FRAMES as usize];
    let (status, log) =
        export::run_tracked(command, &frame).map_err(|e| tool_error("ffmpeg", &e))?;
    if !status.success() {
        return Err(Error::coded(
            Code::EncoderFailed,
            format!("The test encode failed ({status}). {}", log.trim()),
        ));
    }
    verify_file(
        out,
        Expected {
            width: WIDTH,
            height: HEIGHT,
            fps: 24,
            frames: ROUNDTRIP_FRAMES,
        },
    )
    .map_err(|e| e.context("A test encode of two grey frames"))?;
    Ok(format!(
        "a {ROUNDTRIP_FRAMES}-frame test clip encoded and verified as BT.709"
    ))
}

/// Render one frame, which needs a working Metal device, and count its bytes.
fn metal_frame(helper: &helper::Helper) -> Result<String> {
    // `output` reads both pipes at once, so a verbose GPU failure cannot fill
    // one while this waits on the other.
    let output = Command::new(&helper.exe)
        .args(&helper.prefix)
        .args(["0", "1", "0", "0"])
        .current_dir(&helper.cwd)
        .output()?;
    let log = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() || output.stdout.len() != FRAME_BYTES {
        return Err(Error::coded(
            Code::MetalUnavailable,
            format!(
                "{}, {} bytes. {}",
                output.status,
                output.stdout.len(),
                log.trim()
            ),
        ));
    }
    Ok(log
        .lines()
        .find_map(|line| line.strip_prefix("Hardware adapter: "))
        .unwrap_or("rendered one frame")
        .to_string())
}

/// Every check, in the order that makes a failure's cause clearest: the
/// tools first, then the test encode they allow, then the GPU.
pub fn run() -> Vec<Check> {
    let tools = [
        Check::ran("ffmpeg", libx264()),
        Check::ran("ffprobe", tool_version("ffprobe")),
    ];
    let tools_ready = tools.iter().all(|check| check.outcome.is_ok());
    let mut checks = Vec::from(tools);
    checks.push(if tools_ready {
        Check::ran("encode", encode_roundtrip())
    } else {
        Check {
            name: "encode",
            outcome: Ok("skipped: it needs the ffmpeg and ffprobe checks above to pass".into()),
            skipped: true,
        }
    });
    let drawn = helper::native(STARTER).and_then(|native| {
        let table = helper::film(&native)?;
        let adapter = metal_frame(&native)?;
        Ok(format!(
            "{adapter}; {} fps, {} frames",
            table.fps,
            table.total_frames()
        ))
    });
    checks.push(Check::ran("Metal", drawn));
    checks
}

/// The first failing check's error, which decides the exit status.
pub fn first_failure(checks: &[Check]) -> Option<Error> {
    checks
        .iter()
        .find_map(|check| check.outcome.as_ref().err().cloned())
}

pub fn to_json(checks: &[Check]) -> Value {
    json!({
        "schema": "motion-guide.doctor.v1",
        "ok": first_failure(checks).is_none(),
        "checks": checks.iter().map(|check| match &check.outcome {
            Ok(detail) if check.skipped => json!({ "name": check.name, "ok": false, "skipped": true, "detail": detail }),
            Ok(detail) => json!({ "name": check.name, "ok": true, "detail": detail }),
            Err(error) => json!({ "name": check.name, "ok": false, "error": error.to_json() }),
        }).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Intent: the test encode makes its own scratch folder and removes only
    // that one, so the folder an earlier version named by process id alone,
    // which may hold someone else's files, survives.
    #[test]
    fn the_test_encode_removes_only_its_own_scratch_folder() {
        let _serial = export::serial();
        let parent = export::test_root("doctor-scratch");
        let earlier = parent.join(format!("motion-guide-doctor-{}", std::process::id()));
        std::fs::create_dir(&earlier).unwrap();
        std::fs::write(earlier.join("keep"), "theirs").unwrap();
        let outcome = encode_roundtrip_in(&parent);
        let kept = std::fs::read_to_string(earlier.join("keep"));
        let left: Vec<_> = std::fs::read_dir(&parent)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        std::fs::remove_dir_all(&parent).unwrap();
        outcome.unwrap();
        assert_eq!(kept.unwrap(), "theirs");
        assert_eq!(left, vec![earlier.file_name().unwrap().to_str().unwrap()]);
    }

    // Intent: a test encode that did not run because a tool failed is shown
    // as skipped, not as a second failure with the tool's own error.
    #[test]
    fn a_skipped_check_is_not_a_failure_in_the_json() {
        let checks = [
            Check::ran("ffprobe", Err(Error::coded(Code::FfprobeMissing, "gone"))),
            Check {
                name: "encode",
                outcome: Ok("skipped: it needs the tools".into()),
                skipped: true,
            },
        ];
        let json = to_json(&checks);
        assert_eq!(json["ok"], false);
        assert_eq!(json["checks"][0]["error"]["code"], "setup.ffprobe-missing");
        assert_eq!(json["checks"][1]["skipped"], true);
        assert_eq!(json["checks"][1]["ok"], false);
        assert!(json["checks"][1].get("error").is_none());
        assert_eq!(first_failure(&checks).unwrap().code(), Code::FfprobeMissing);
    }

    #[test]
    fn libx264_is_found_only_as_an_encoder_name() {
        let listing = " V....D libx264              libx264 H.264 / AVC\n V....D libx264rgb           libx264 H.264 / AVC RGB\n";
        assert!(lists_libx264(listing));
        assert!(!lists_libx264(
            " V....D libx264rgb           libx264 RGB\n V....D libx265 HEVC\n"
        ));
        assert!(!lists_libx264(""));
    }
}
