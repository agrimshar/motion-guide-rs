//! Which files in `films/` are films. `build.rs` includes this file, because a
//! build script cannot import the crate it builds, and the commands that list
//! and create films use it too, so all of them agree on what a film is.

use std::path::Path;

/// The name of the built-in film, which no file may take.
pub const STARTER: &str = "starter";

/// Film names are file names and module names: lowercase letters, digits and
/// hyphens, starting with a letter.
pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && name.len() <= 40
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.ends_with('-')
}

/// What `films/*.rs` holds: the names that build into films, and the file
/// names that end in `.rs` but are left out, with the reason.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scan {
    pub films: Vec<String>,
    pub left_out: Vec<(String, &'static str)>,
}

pub fn scan(folder: &Path) -> Scan {
    let mut found = Scan::default();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let Ok(file) = entry.file_name().into_string() else {
            continue;
        };
        let Some(name) = file.strip_suffix(".rs") else {
            continue;
        };
        if !entry.path().is_file() {
            found.left_out.push((file, "it is not a file"));
        } else if name == STARTER {
            found.left_out.push((file, "starter is the built-in film"));
        } else if !valid_name(name) {
            found.left_out.push((
                file,
                "film names are lowercase letters, digits and hyphens, starting with a letter",
            ));
        } else {
            found.films.push(name.to_string());
        }
    }
    found.films.sort();
    found.left_out.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    // Intent: names become file and module names, so only the documented
    // shape is accepted.
    #[test]
    fn film_names_are_lowercase_letters_digits_and_hyphens() {
        for good in ["a", "my-film", "alpine2", "a-b-c"] {
            assert!(valid_name(good), "{good}");
        }
        for bad in [
            "",
            "My",
            "2fast",
            "-x",
            "x-",
            "a_b",
            "a b",
            "a/b",
            "../x",
            "é",
            &"a".repeat(41),
        ] {
            assert!(!valid_name(bad), "{bad:?}");
        }
    }

    // Intent: `list`, `info` and `render` offer to rebuild only files the
    // build would compile.
    #[test]
    fn only_valid_files_are_films_and_the_rest_say_why() {
        let folder = std::env::temp_dir().join(format!("mg-scan-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("folder.rs")).unwrap();
        for name in [
            "b.rs",
            "a.rs",
            "Bad.rs",
            "starter.rs",
            "notes.txt",
            "README.md",
        ] {
            std::fs::write(folder.join(name), "").unwrap();
        }
        let found = scan(&folder);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found.films, ["a", "b"]);
        let left_out: Vec<&str> = found
            .left_out
            .iter()
            .map(|(file, _)| file.as_str())
            .collect();
        assert_eq!(left_out, ["Bad.rs", "folder.rs", "starter.rs"]);
        assert_eq!(scan(&folder), Scan::default());
    }
}
