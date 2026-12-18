//! The pinned C++ Starter renderer: building it, reading its shot table and
//! its argument contract. The executable draws every frame and writes packed
//! RGB24 to stdout; Rust never links to it.

use crate::{
    error::{Error, Result},
    hash::sha256_file,
    timing::Film,
    vendor,
};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    str::FromStr,
};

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

#[derive(Debug, Clone)]
pub struct Helper {
    pub exe: PathBuf,
    /// The helper loads its cached shader from its working directory.
    pub cwd: PathBuf,
    pub provenance: Value,
}

/// Where the vendored upstream tree and the Python bridge live.
pub fn source_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn vendor_dir() -> PathBuf {
    source_root().join("vendor/cpp-motion-guide")
}

pub fn default_cache() -> PathBuf {
    source_root().join(".build")
}

/// Use an already built helper, such as one compiled earlier.
pub fn prebuilt(exe: &Path) -> Result<Helper> {
    let exe = exe
        .canonicalize()
        .map_err(|e| Error::new(format!("Cannot use helper {}: {e}", exe.display())))?;
    Ok(Helper {
        cwd: exe.parent().map(Path::to_path_buf).unwrap_or_default(),
        provenance: json!({ "kind": "prebuilt-helper", "executable_sha256": sha256_file(&exe)? }),
        exe,
    })
}

/// Build (or reuse) the pinned Metal helper through upstream's own launcher.
pub fn build(cache: &Path) -> Result<Helper> {
    let bad = vendor::mismatches(&vendor_dir())?;
    if !bad.is_empty() {
        return Err(Error::new(format!(
            "Vendored upstream source was changed: {}",
            bad.join(", ")
        )));
    }
    let output = Command::new("python3")
        .arg("-B")
        .arg(source_root().join("adapter/build_helper.py"))
        .arg(vendor_dir())
        .arg(cache)
        .arg(FILM)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| Error::new(format!("Cannot run python3: {e}")))?;
    if !output.status.success() {
        return Err(Error::new(
            "Building the C++ renderer failed. Run doctor for details",
        ));
    }
    let built: Value = serde_json::from_slice(&output.stdout)?;
    let exe = PathBuf::from(built["executable"].as_str().unwrap_or_default());
    let record = &built["record"];
    let provenance = json!({
        "kind": "cpp-metal-build",
        "executable_sha256": record["film_exe_sha256"],
        "renderer_object_sha256": record["renderer_sha256"],
        "film_source_sha256": record["film_source"],
        "engine_source_sha256": record["engine_source"],
        "compiler": record["compiler"],
        "architecture": record["architecture"],
        "engine_rebuilt": record["engine_rebuilt"],
        "film_rebuilt": record["film_rebuilt"],
    });
    Ok(Helper {
        cwd: exe.parent().map(Path::to_path_buf).unwrap_or_default(),
        exe,
        provenance,
    })
}

/// Run the helper with no arguments: its frame rate and shot table.
pub fn film(helper: &Helper) -> Result<Film> {
    let output = Command::new(&helper.exe)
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
