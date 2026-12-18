//! The program that draws Starter frames and the protocol it speaks: the shot
//! table with no arguments, packed RGB24 on stdout for `FIRST COUNT PASS CLEAN`.
//! The renderer is this crate's own executable, run as a child process so the
//! exporter can stop it and read its log.

use crate::{
    error::{Error, Result},
    hash::sha256_file,
    timing::Film,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    process::Command,
    str::FromStr,
};

/// The wgpu release pinned in Cargo.toml, recorded in each native export.
const WGPU_VERSION: &str = "31.0.1";
pub const FILM: &str = "starter";
pub const WIDTH: u32 = 1920;
pub const HEIGHT: u32 = 1080;
pub const FRAME_BYTES: usize = (WIDTH * HEIGHT * 3) as usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pass {
    Guide,
    Clean,
    Wire,
    Depth,
    Ids,
}

impl Pass {
    pub fn name(self) -> &'static str {
        match self {
            Pass::Guide => "guide",
            Pass::Clean => "clean",
            Pass::Wire => "wire",
            Pass::Depth => "depth",
            Pass::Ids => "ids",
        }
    }

    /// The helper's pass number and its "clean" flag, which hides the actor.
    pub fn arguments(self) -> (u32, bool) {
        match self {
            Pass::Guide => (0, false),
            Pass::Clean => (0, true),
            Pass::Wire => (1, false),
            Pass::Depth => (2, false),
            Pass::Ids => (3, false),
        }
    }
}

impl FromStr for Pass {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        [Pass::Guide, Pass::Clean, Pass::Wire, Pass::Depth, Pass::Ids]
            .into_iter()
            .find(|pass| pass.name() == text)
            .ok_or_else(|| {
                Error::new(format!(
                    "Unknown pass {text}. Use guide, clean, wire, depth or ids"
                ))
            })
    }
}

/// A program that speaks the helper protocol: with no further arguments it
/// prints the shot table; given `FIRST COUNT PASS CLEAN` it writes frames.
#[derive(Debug, Clone)]
pub struct Helper {
    pub exe: PathBuf,
    /// Arguments that come before the protocol's own.
    pub prefix: Vec<String>,
    /// The folder the renderer runs in.
    pub cwd: PathBuf,
    pub provenance: Value,
}

/// Names a program that speaks the protocol and draws in place of the
/// renderer, so tests can force renderer failures without a GPU. It exists
/// only in builds with the `stand-in-renderer` feature, which only the test
/// suite enables.
#[cfg(feature = "stand-in-renderer")]
pub const RENDERER_OVERRIDE: &str = "MOTION_GUIDE_RENDERER_EXE";

/// The renderer `info` and `render` run: this executable, or under the
/// `stand-in-renderer` feature the override when set.
pub fn selected() -> Result<Helper> {
    #[cfg(feature = "stand-in-renderer")]
    if let Some(exe) = std::env::var_os(RENDERER_OVERRIDE) {
        return prebuilt(Path::new(&exe));
    }
    native()
}

/// Use another program that speaks the protocol.
#[cfg(feature = "stand-in-renderer")]
pub fn prebuilt(exe: &Path) -> Result<Helper> {
    let exe = exe
        .canonicalize()
        .map_err(|e| Error::new(format!("Cannot use helper {}: {e}", exe.display())))?;
    Ok(Helper {
        cwd: exe.parent().map(Path::to_path_buf).unwrap_or_default(),
        provenance: json!({ "kind": "prebuilt-helper", "executable_sha256": sha256_file(&exe)? }),
        prefix: Vec::new(),
        exe,
    })
}

/// This very executable, run as the native renderer.
pub fn native() -> Result<Helper> {
    let exe = std::env::current_exe()
        .and_then(|exe| exe.canonicalize())
        .map_err(|e| Error::new(format!("Cannot find the motion-guide executable: {e}")))?;
    Ok(Helper {
        cwd: std::env::current_dir()?,
        provenance: json!({
            "kind": "native-wgpu-metal",
            "executable_sha256": sha256_file(&exe)?,
            "shader_sha256": crate::hash::hex(&Sha256::digest(crate::native::gpu::SHADER)),
            "wgpu": WGPU_VERSION,
        }),
        prefix: vec![crate::native::COMMAND.to_string()],
        exe,
    })
}

/// Run the helper with no arguments: its frame rate and shot table.
pub fn film(helper: &Helper) -> Result<Film> {
    let output = Command::new(&helper.exe)
        .args(&helper.prefix)
        .current_dir(&helper.cwd)
        .output()
        .map_err(|e| Error::new(format!("Cannot run helper {}: {e}", helper.exe.display())))?;
    if !output.status.success() {
        return Err(Error::new(format!(
            "Helper could not list its shots: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Film::parse(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Intent: the recorded renderer version is the one Cargo pins.
    #[test]
    fn the_recorded_wgpu_version_is_the_pinned_one() {
        let manifest = include_str!("../Cargo.toml");
        assert!(manifest.contains(&format!("wgpu = {{ version = \"={WGPU_VERSION}\"")));
    }
}
