//! Check every tool an export needs, and say what is missing.

use crate::{
    error::{Error, Result},
    export::tool_version,
    helper::{self, FRAME_BYTES, Renderer},
    vendor,
};
use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

pub struct Check {
    pub name: &'static str,
    pub outcome: Result<String>,
}

/// Python 3.9 or newer, from `python3 --version`.
pub fn python_is_supported(version_line: &str) -> bool {
    let mut parts = version_line.trim().trim_start_matches("Python ").split('.');
    let mut number = || parts.next().and_then(|p| p.parse::<u32>().ok());
    matches!((number(), number()), (Some(major), Some(minor)) if (major, minor) >= (3, 9))
}

/// Whether `ffmpeg -encoders` lists the libx264 encoder.
pub fn lists_libx264(encoders: &str) -> bool {
    encoders
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some("libx264"))
}

fn first_line(command: &mut Command) -> Result<String> {
    let output = command.output().map_err(|e| Error::new(e.to_string()))?;
    let text = String::from_utf8_lossy(if output.stdout.is_empty() {
        &output.stderr
    } else {
        &output.stdout
    });
    match text.lines().next() {
        Some(line) if output.status.success() => Ok(line.to_string()),
        _ => Err(Error::new(format!("exited with {}", output.status))),
    }
}

fn python() -> Result<String> {
    let version = first_line(Command::new("python3").arg("--version"))
        .map_err(|e| e.context("python3 not found. Install Python 3.9 or newer"))?;
    if python_is_supported(&version) {
        Ok(version)
    } else {
        Err(Error::new(format!(
            "{version} is too old. Install Python 3.9 or newer"
        )))
    }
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
    let mut child = Command::new(&helper.exe)
        .args(&helper.prefix)
        .args(["0", "1", "0", "0"])
        .current_dir(&helper.cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut bytes = Vec::new();
    child
        .stdout
        .take()
        .expect("piped")
        .read_to_end(&mut bytes)?;
    let mut log = String::new();
    child
        .stderr
        .take()
        .expect("piped")
        .read_to_string(&mut log)?;
    let status = child.wait()?;
    if !status.success() || bytes.len() != FRAME_BYTES {
        return Err(Error::new(format!(
            "{status}, {} bytes. {}",
            bytes.len(),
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

/// The native renderer needs only the encoder tools and a Metal device.
fn run_native() -> Vec<Check> {
    let mut checks = encoder_checks();
    let drawn = helper::native().and_then(|native| {
        let table = helper::film(&native)?;
        let adapter = metal_frame(&native)?;
        Ok(format!(
            "{adapter}; {} fps, {} frames",
            table.fps,
            table.total_frames()
        ))
    });
    checks.push(Check {
        name: "Metal (native)",
        outcome: drawn,
    });
    checks
}

fn run_cpp(cache: &Path) -> Vec<Check> {
    let mut checks = vec![
        Check {
            name: "python3",
            outcome: python(),
        },
        Check {
            name: "clang++ (Apple SDK)",
            outcome: first_line(Command::new("xcrun").args([
                "--sdk",
                "macosx",
                "clang++",
                "--version",
            ]))
            .map_err(|e| e.context("Install the command line tools with xcode-select --install")),
        },
    ];
    checks.extend(encoder_checks());
    checks.push(Check {
        name: "upstream source",
        outcome: vendor::mismatches(&helper::vendor_dir()).and_then(|bad| {
            if bad.is_empty() {
                Ok(format!(
                    "{} matches its checksums",
                    &vendor::UPSTREAM_COMMIT[..12]
                ))
            } else {
                Err(Error::new(format!(
                    "changed or missing: {}",
                    bad.join(", ")
                )))
            }
        }),
    });
    if checks.iter().all(|check| check.outcome.is_ok()) {
        let built = helper::build(cache);
        let table = built
            .as_ref()
            .map_err(|e| Error::new(e.to_string()))
            .and_then(helper::film);
        checks.push(Check {
            name: "C++ renderer build",
            outcome: table.map(|film| {
                format!(
                    "{} fps, {} shots, {} frames",
                    film.fps,
                    film.shots.len(),
                    film.total_frames()
                )
            }),
        });
        if let Ok(built) = built {
            checks.push(Check {
                name: "Metal",
                outcome: metal_frame(&built),
            });
        }
    }
    checks
}

pub fn run(renderer: Renderer, cache: &Path) -> Vec<Check> {
    match renderer {
        Renderer::Native => run_native(),
        Renderer::Cpp => run_cpp(cache),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_below_3_9_is_refused() {
        for (line, ok) in [
            ("Python 3.14.7", true),
            ("Python 3.9.0", true),
            ("Python 3.8.18", false),
            ("Python 2.7.18", false),
            ("Python 4.0.0", true),
            ("not python", false),
        ] {
            assert_eq!(python_is_supported(line), ok, "{line}");
        }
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
