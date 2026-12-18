//! Check every tool an export needs, and say what is missing.

use crate::{
    error::{Error, Result},
    export::tool_version,
    helper::{self, FRAME_BYTES},
};
use std::process::Command;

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
    let version = tool_version("ffmpeg").map_err(|e| e.context("Install FFmpeg with libx264"))?;
    let encoders = Command::new("ffmpeg")
        .args(["-hide_banner", "-encoders"])
        .output()
        .map_err(|e| Error::new(e.to_string()))?;
    if lists_libx264(&String::from_utf8_lossy(&encoders.stdout)) {
        Ok(format!("{version} with libx264"))
    } else {
        Err(Error::new(format!("{version} lacks the libx264 encoder")))
    }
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
        return Err(Error::new(format!(
            "{}, {} bytes. {}",
            output.status,
            output.stdout.len(),
            log.trim()
        )));
    }
    Ok(log
        .lines()
        .find_map(|line| line.strip_prefix("Hardware adapter: "))
        .unwrap_or("rendered one frame")
        .to_string())
}

fn encoder_checks() -> Vec<Check> {
    vec![
        Check {
            name: "ffmpeg",
            outcome: libx264(),
        },
        Check {
            name: "ffprobe",
            outcome: tool_version("ffprobe"),
        },
    ]
}

/// The renderer needs only the encoder tools and a Metal device.
fn run_native() -> Vec<Check> {
    let mut checks = encoder_checks();
    let drawn = helper::selected().and_then(|native| {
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

pub fn run() -> Vec<Check> {
    run_native()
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
