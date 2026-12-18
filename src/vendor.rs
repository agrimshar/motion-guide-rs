//! The pinned upstream source this tool builds, and proof it is untouched.

use crate::{
    error::{Error, Result},
    hash::sha256_file,
};
use std::path::Path;

pub const UPSTREAM_REPOSITORY: &str = "https://github.com/cth9191/cpp-motion-guide";
pub const UPSTREAM_COMMIT: &str = "59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d";
pub const UPSTREAM_LICENSE: &str = "MIT, Copyright (c) 2026 Chase AI";
/// Upstream's SHA256SUMS.txt at the pin. Checked first, so a row cannot be
/// removed from the list that vouches for the other files.
const MANIFEST_SHA256: &str = "affaf8b67a5b292c74ddbe00136c36b556804a28863620ef495ea3e83f68b4ce";
/// Listed in upstream's SHA256SUMS.txt but not copied here: an Alpine demo
/// picture, which this port does not use.
const NOT_VENDORED: &[&str] = &["docs/assets/alpine.webp"];

/// Paths whose digest differs from upstream's SHA256SUMS.txt, or are missing.
pub fn mismatches(vendor: &Path) -> Result<Vec<String>> {
    let manifest = vendor.join("SHA256SUMS.txt");
    if sha256_file(&manifest).ok().as_deref() != Some(MANIFEST_SHA256) {
        return Ok(vec!["SHA256SUMS.txt".to_string()]);
    }
    let sums = std::fs::read_to_string(manifest)?;
    let mut bad = Vec::new();
    for line in sums.lines().filter(|line| !line.trim().is_empty()) {
        let (digest, path) = line
            .split_once("  ")
            .ok_or_else(|| Error::new(format!("Unreadable checksum line: {line}")))?;
        if NOT_VENDORED.contains(&path) {
            continue;
        }
        match sha256_file(&vendor.join(path)) {
            Ok(actual) if actual == digest => {}
            _ => bad.push(path.to_string()),
        }
    }
    Ok(bad)
}
