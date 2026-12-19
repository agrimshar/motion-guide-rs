//! Compiles every `films/NAME.rs` into the program, so `motion-guide new NAME`
//! followed by a rebuild makes the film renderable by name. The generated
//! module list lives in OUT_DIR; `src/native/films.rs` includes it.

use std::{env, fs, path::Path};

/// Same rule as `native::films::valid_name`; a build script cannot import the
/// crate it builds. A file that breaks it is reported and left out.
fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && name.len() <= 40
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.ends_with('-')
}

fn main() {
    let root = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let folder = Path::new(&root).join("films");
    println!("cargo:rerun-if-changed=films");
    println!("cargo:rerun-if-changed=build.rs");

    let mut names: Vec<String> = fs::read_dir(&folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter_map(|file| file.strip_suffix(".rs").map(str::to_string))
        .filter(|name| {
            let ok = valid_name(name) && name != "starter";
            if !ok {
                println!("cargo:warning=films/{name}.rs is not a film: names are lowercase letters, digits and hyphens, and starter is reserved");
            }
            ok
        })
        .collect();
    names.sort();

    let mut modules = String::new();
    let mut registry = String::from("fn user_films() -> Vec<FilmDef> {\n    vec![\n");
    for name in &names {
        let module = format!("film_{}", name.replace('-', "_"));
        let path = folder.join(format!("{name}.rs"));
        modules += &format!(
            "#[path = {:?}]\nmod {module};\n",
            path.display().to_string()
        );
        registry += &format!(
            "        FilmDef {{ name: {name:?}, fps: {module}::FPS, shots: &{module}::SHOTS, stage: {module}::stage, source: Some(concat!(\"films/\", {name:?}, \".rs\")) }},\n"
        );
    }
    registry += "    ]\n}\n";

    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("films.rs");
    fs::write(out, modules + &registry).expect("write the film registry");
}
