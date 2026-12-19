//! Check every tool an export needs, and say what is missing.

use crate::{
    error::{Code, Error, Result},
    export::{ffmpeg_arguments, tool_error, tool_version, verify_file},
    helper::{self, FRAME_BYTES, HEIGHT, WIDTH},
    native::films::STARTER,
    probe::Expected,
};
use serde_json::{Value, json};
use std::{
    io::Write,
    process::{Command, Stdio},
};

pub struct Check {
    pub name: &'static str,
    pub outcome: Result<String>,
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
    let folder = std::env::temp_dir().join(format!("motion-guide-doctor-{}", std::process::id()));
    std::fs::create_dir_all(&folder)?;
    let result = encode_into(&folder.join("check.mp4"));
    let _ = std::fs::remove_dir_all(&folder);
    result
}

fn encode_into(out: &std::path::Path) -> Result<String> {
    let mut encoder = Command::new("ffmpeg")
        .args(ffmpeg_arguments(24, out))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| tool_error("ffmpeg", &e))?;
    let frame = vec![0x80u8; FRAME_BYTES];
    let mut input = encoder.stdin.take().expect("encoder stdin is piped");
    for _ in 0..ROUNDTRIP_FRAMES {
        // A failed write means the encoder stopped; its own log says why.
        if input.write_all(&frame).is_err() {
            break;
        }
    }
    drop(input);
    let finished = encoder.wait_with_output()?;
    if !finished.status.success() {
        return Err(Error::coded(
            Code::EncoderFailed,
            format!(
                "The test encode failed ({}). {}",
                finished.status,
                String::from_utf8_lossy(&finished.stderr).trim()
            ),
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
        Check {
            name: "ffmpeg",
            outcome: libx264(),
        },
        Check {
            name: "ffprobe",
            outcome: tool_version("ffprobe"),
        },
    ];
    let tools_ready = tools.iter().all(|check| check.outcome.is_ok());
    let mut checks = Vec::from(tools);
    checks.push(Check {
        name: "encode",
        outcome: if tools_ready {
            encode_roundtrip()
        } else {
            Err(Error::coded(
                Code::FfmpegMissing,
                "Not run: it needs a working ffmpeg and ffprobe",
            ))
        },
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
    checks.push(Check {
        name: "Metal",
        outcome: drawn,
    });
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
        "ok": checks.iter().all(|check| check.outcome.is_ok()),
        "checks": checks.iter().map(|check| match &check.outcome {
            Ok(detail) => json!({ "name": check.name, "ok": true, "detail": detail }),
            Err(error) => json!({ "name": check.name, "ok": false, "error": error.to_json() }),
        }).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
