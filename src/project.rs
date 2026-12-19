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

/// Names of the films in a checkout's `films/` folder, sorted.
pub fn film_files(root: &Path) -> Vec<String> {
    crate::film_files::scan(&root.join("films")).films
}

#[cfg(test)]
mod tests {
    use super::*;

    // Intent: `new` and `list` find the checkout from any folder inside it,
    // and say so plainly from anywhere else.
    #[test]
    fn the_checkout_is_found_from_a_subfolder_and_not_from_elsewhere() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(root_from(&here.join("src/native")).unwrap(), here);
        let error = root_from(Path::new("/")).unwrap_err();
        assert_eq!(error.code(), Code::ProjectNotFound);
    }
}
