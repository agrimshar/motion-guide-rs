//! Compiles every `films/NAME.rs` into the program, so `motion-guide new NAME`
//! followed by a rebuild makes the film renderable by name. The generated
//! module list lives in OUT_DIR; `src/native/films.rs` includes it.

use std::{env, fs, path::Path};

#[path = "src/film_files.rs"]
mod film_files;

fn main() {
    let root = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let folder = Path::new(&root).join("films");
    println!("cargo:rerun-if-changed=films");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/film_files.rs");

    let found = film_files::scan(&folder);
    for (file, why) in &found.left_out {
        println!("cargo:warning=films/{file} is not built as a film: {why}");
    }
    let names = found.films;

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
