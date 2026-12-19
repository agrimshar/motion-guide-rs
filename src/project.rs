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

    #[test]
    fn film_files_lists_only_rust_files_in_name_order() {
        let root = std::env::temp_dir().join(format!("mg-films-{}", std::process::id()));
        std::fs::create_dir_all(root.join("films")).unwrap();
        for name in ["b.rs", "a.rs", "README.md", "notes.txt"] {
            std::fs::write(root.join("films").join(name), "").unwrap();
        }
        assert_eq!(film_files(&root), ["a", "b"]);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(film_files(&root), Vec::<String>::new());
    }
}
