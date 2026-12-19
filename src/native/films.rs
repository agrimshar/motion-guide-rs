//! The films the program can draw: Starter, which is pinned to upstream by the
//! parity gate, and every `films/NAME.rs` compiled in by `build.rs`.

use super::{scene::Scene, starter};
use crate::{
    error::{Code, Error, Result},
    timing::{Beat, Film},
};

pub const STARTER: &str = "starter";

/// One film: its frame rate, shots in order, and the function that places
/// everything for a single frame.
#[derive(Clone, Copy)]
pub struct FilmDef {
    pub name: &'static str,
    pub fps: u32,
    /// Shot names and lengths in frames.
    pub shots: &'static [(&'static str, u32)],
    pub stage: fn(&mut Scene, &mut Beat),
    /// The file a film of your own lives in; `None` for Starter.
    pub source: Option<&'static str>,
}

impl FilmDef {
    /// The shot table in the form the renderer prints and `Film::parse` reads.
    pub fn table(&self) -> String {
        let mut text = format!("{}\n", self.fps);
        for (name, frames) in self.shots {
            text += &format!("{frames}\t{name}\n");
        }
        text
    }

    pub fn film(&self) -> Result<Film> {
        Film::parse(&self.table())
            .map_err(|e| e.context(&format!("The shot table of {} is invalid", self.name)))
    }
}

include!(concat!(env!("OUT_DIR"), "/films.rs"));

pub fn starter() -> FilmDef {
    FilmDef {
        name: STARTER,
        fps: starter::FPS,
        shots: &starter::SHOTS,
        stage: starter::stage,
        source: None,
    }
}

/// Starter first, then the films folder in name order.
pub fn all() -> Vec<FilmDef> {
    let mut films = vec![starter()];
    films.extend(user_films());
    films
}

pub fn find(name: &str) -> Option<FilmDef> {
    all().into_iter().find(|film| film.name == name)
}

/// Film names are file names and module names: lowercase letters, digits and
/// hyphens, starting with a letter. `build.rs` repeats this rule.
pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && name.len() <= 40
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.ends_with('-')
}

pub fn check_name(name: &str) -> Result<()> {
    if valid_name(name) {
        Ok(())
    } else {
        Err(Error::coded(
            Code::BadName,
            format!("{name:?} is not a film name"),
        ))
    }
}

/// The template `motion-guide new` copies, with a heading that names the copy.
pub fn template(name: &str) -> String {
    let source = include_str!("starter.rs");
    let body = source
        .lines()
        .skip_while(|line| line.starts_with("//!") || line.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "//! The film `{name}`, copied from Starter. Edit `SHOTS` for the shot names and\n\
         //! lengths in frames, and `stage` for the camera and the scene of each frame.\n\
         //! Shots count from 1 and frames from 0. Preview with\n\
         //! `cargo run --release -- render {name} --shot 1`.\n\n{body}\n"
    )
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

    // Intent: Starter's table is upstream's: 24 fps, 48-frame Wide and Track shots.
    #[test]
    fn starter_prints_upstreams_shot_table() {
        assert_eq!(starter().table(), "24\n48\tWide\n48\tTrack\n");
    }

    #[test]
    fn the_template_keeps_starters_code_under_a_heading_naming_the_copy() {
        let text = template("my-film");
        assert!(text.starts_with("//! The film `my-film`, copied from Starter."));
        assert!(text.contains("pub fn stage(scene: &mut Scene, beat: &mut Beat)"));
        assert!(!text.contains("Rust twin"));
    }
}
