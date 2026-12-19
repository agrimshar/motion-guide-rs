//! Finding the checkout the command runs in, for the commands that write into
//! it. Rendering needs no checkout; making and listing films does.

use crate::error::{Code, Error, Result};
use std::path::{Path, PathBuf};

/// The nearest folder at or above `from` whose Cargo.toml names this package.
pub fn root_from(from: &Path) -> Result<PathBuf> {
    from.ancestors()
        .find(|folder| {
            std::fs::read_to_string(folder.join("Cargo.toml"))
                .is_ok_and(|manifest| manifest.contains("name = \"motion-guide\""))
        })
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            Error::coded(
                Code::ProjectNotFound,
                format!("{} is not inside a motion-guide checkout", from.display()),
            )
        })
}

pub fn root() -> Result<PathBuf> {
    root_from(&std::env::current_dir()?)
}

/// Names of the `films/NAME.rs` files in a checkout, sorted.
pub fn film_files(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root.join("films"))
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter_map(|file| file.strip_suffix(".rs").map(str::to_string))
        .collect();
    names.sort();
    names
}
