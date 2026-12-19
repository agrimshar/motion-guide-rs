//! The commands behind the binary: they read what was asked, do the work and
//! print the result as text or, with `--json`, as one object on stdout.

use crate::{
    cli::{self, Command, Invocation},
    doctor,
    error::{Code, Error, Result},
    export, helper,
    native::{
        self,
        films::{self, FilmDef, STARTER},
    },
    project, stills,
    timing::Selection,
    upstream,
};
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print(json_mode: bool, value: Value, text: impl FnOnce() -> String) {
    if json_mode {
        println!("{value}");
    } else {
        print!("{}", text());
    }
}

fn seconds(frames: u32, fps: u32) -> f64 {
    (f64::from(frames) / f64::from(fps) * 1e3).round() / 1e3
}

/// The film a command names, or Starter. A name that is not built in gets the
/// reason: a typo, with the nearest name, or a file this build lacks.
fn film_named(name: Option<&str>) -> Result<FilmDef> {
    let name = name.unwrap_or(STARTER);
    if let Some(film) = films::find(name) {
        return Ok(film);
    }
    let files = project::root()
        .map(|root| project::film_files(&root))
        .unwrap_or_default();
    if files.iter().any(|file| file == name) {
        return Err(Error::coded(
            Code::FilmNotBuilt,
            format!("films/{name}.rs exists but this program was built without it"),
        ));
    }
    let known: Vec<String> = films::all()
        .iter()
        .map(|film| film.name.to_string())
        .chain(files)
        .collect();
    Err(cli::with_suggestion(
        Code::FilmUnknown,
        format!("No film is named {name:?}"),
        name,
        known.iter().map(String::as_str),
        |near| format!("Use `{near}`, or run `motion-guide list` for the film names."),
    ))
}

fn list() -> Result<(Value, String)> {
    let built = films::all();
    let files = project::root()
        .map(|root| project::film_files(&root))
        .unwrap_or_default();
    let mut rows = Vec::new();
    let mut text = String::new();
    for def in &built {
        let film = def.film()?;
        let source = def.source.unwrap_or("built in");
        rows.push(json!({
            "name": def.name,
            "source": def.source,
            "built": true,
            "fps": film.fps,
            "frames": film.total_frames(),
            "seconds": seconds(film.total_frames(), film.fps),
            "shots": film.shots.len(),
        }));
        text += &format!(
            "{:<16} {} fps  {:4} frames  {:7.3} s  {} shots  {source}\n",
            def.name,
            film.fps,
            film.total_frames(),
            seconds(film.total_frames(), film.fps),
            film.shots.len()
        );
    }
    for file in files
        .iter()
        .filter(|file| built.iter().all(|def| def.name != **file))
    {
        rows.push(json!({
            "name": file,
            "source": format!("films/{file}.rs"),
            "built": false,
        }));
        text += &format!("{file:<16} not built yet: run `cargo build --release` to build it\n");
    }
    Ok((
        json!({ "schema": "motion-guide.list.v1", "films": rows }),
        text,
    ))
}

fn info(def: &FilmDef) -> Result<(Value, String)> {
    let film = def.film()?;
    let total = film.total_frames();
    let cuts: Vec<u32> = film.shots.iter().skip(1).map(|shot| shot.first).collect();
    let mut text = format!(
        "{} {} fps, {total} frames, {:.3} s\n",
        def.name,
        film.fps,
        seconds(total, film.fps)
    );
    for shot in &film.shots {
        text += &format!(
            "{:02}  {:5}  {:4} frames   {}\n",
            shot.shot, shot.first, shot.frames, shot.name
        );
    }
    text += &if cuts.is_empty() {
        "no cuts\n".to_string()
    } else {
        format!(
            "cuts at frames {}\n",
            cuts.iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let value = json!({
        "schema": "motion-guide.info.v1",
        "film": def.name,
        "fps": film.fps,
        "frames": total,
        "seconds": seconds(total, film.fps),
        "cuts": cuts,
        "shots": film.shots.iter().map(|shot| json!({
            "shot": shot.shot,
            "name": shot.name,
            "first": shot.first,
            "last": shot.first + shot.frames - 1,
            "frames": shot.frames,
            "seconds": seconds(shot.frames, film.fps),
        })).collect::<Vec<_>>(),
    });
    Ok((value, text))
}

/// Copy the Starter template to `films/NAME.rs` in the checkout at `root`.
pub fn new_film(root: &Path, name: &str) -> Result<PathBuf> {
    films::check_name(name)?;
    if name == STARTER || name == "alpine" {
        return Err(Error::coded(
            Code::FilmExists,
            format!("{name} is a pinned sample and cannot be replaced"),
        )
        .hint("Choose another name for your film."));
    }
    let folder = root.join("films");
    fs::create_dir_all(&folder)?;
    let path = folder.join(format!("{name}.rs"));
    // The film is written whole to a private file and then linked into place,
    // so a failed write leaves no half film for the build to compile, and a
    // film made in the meantime is never replaced.
    let staged = folder.join(format!(".{name}.rs-new-{}", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staged)?;
    let linked = file
        .write_all(films::template(name).as_bytes())
        .and_then(|()| fs::hard_link(&staged, &path));
    let _ = fs::remove_file(&staged);
    linked.map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => Error::coded(
            Code::FilmExists,
            format!("films/{name}.rs already exists and is never overwritten"),
        )
        .hint("Pick another name, or edit that file."),
        _ => Error::from(e),
    })?;
    Ok(path)
}

fn render(
    film: Option<String>,
    selection: Selection,
    pass: helper::Pass,
    out: Option<PathBuf>,
    json_mode: bool,
) -> Result<()> {
    let def = film_named(film.as_deref())?;
    let rendered =
        export::render_command(&helper::native(def.name)?, def.name, selection, pass, out)?;
    let record = rendered.destination.with_extension("json");
    print(
        json_mode,
        json!({
            "schema": "motion-guide.render.v1",
            "mp4": rendered.destination.display().to_string(),
            "record": record.display().to_string(),
            "export": serde_json::to_value(&rendered.sidecar)?,
        }),
        || format!("{}\n", rendered.sidecar.summary(&rendered.destination)),
    );
    Ok(())
}

fn version_value() -> Value {
    json!({
        "schema": "motion-guide.version.v1",
        "name": "motion-guide",
        "version": VERSION,
        "upstream": {
            "repository": upstream::REPOSITORY,
            "commit": upstream::COMMIT,
        },
    })
}

fn execute(invocation: Invocation) -> Result<()> {
    let json_mode = invocation.json;
    match invocation.command {
        Command::Help(topic) => {
            print(
                json_mode,
                json!({
                    "schema": "motion-guide.help.v1",
                    "topic": topic.name(),
                    "text": cli::help_text(topic),
                }),
                || cli::help_text(topic),
            );
        }
        Command::Version => print(json_mode, version_value(), || {
            format!(
                "motion-guide {VERSION} (port of {} at {})\n",
                upstream::REPOSITORY,
                &upstream::COMMIT[..7]
            )
        }),
        Command::Doctor => {
            let checks = doctor::run();
            let failure = doctor::first_failure(&checks);
            print(json_mode, doctor::to_json(&checks), || {
                let mut text = String::new();
                for check in &checks {
                    match &check.outcome {
                        Ok(detail) if check.skipped => {
                            text += &format!("SKIP  {}: {detail}\n", check.name)
                        }
                        Ok(detail) => text += &format!("ok    {}: {detail}\n", check.name),
                        Err(error) => {
                            text += &format!(
                                "FAIL  {}: {error}\n      next: {}\n",
                                check.name,
                                error.next_step()
                            );
                        }
                    }
                }
                text
            });
            if let Some(failure) = failure {
                return Err(failure);
            }
        }
        Command::List => {
            let (value, text) = list()?;
            print(json_mode, value, || text);
        }
        Command::Info { film } => {
            let (value, text) = info(&film_named(film.as_deref())?)?;
            print(json_mode, value, || text);
        }
        Command::New { name } => {
            let root = project::root()?;
            new_film(&root, &name)?;
            let shown = format!("films/{name}.rs");
            print(
                json_mode,
                json!({
                    "schema": "motion-guide.new.v1",
                    "name": name,
                    "file": shown,
                    "template": STARTER,
                    "next": [
                        format!("Edit {shown}"),
                        "cargo build --release".to_string(),
                        format!("target/release/motion-guide info {name}"),
                        format!("target/release/motion-guide render {name} --shot 1"),
                    ],
                }),
                || {
                    format!(
                        "Created {shown} from the Starter template.\nNext: edit it, then run\n  cargo run --release -- info {name}\n  cargo run --release -- render {name} --shot 1\n"
                    )
                },
            );
        }
        Command::Render {
            film,
            selection,
            pass,
            out,
        } => render(film, selection, pass, out, json_mode)?,
        Command::Stills { file, out } => {
            let written = stills::write(&file, out)?;
            print(json_mode, written.to_json(&file), || {
                let mut text = format!(
                    "Wrote {} stills to {}\n",
                    written.stills.len(),
                    written.folder.display()
                );
                for (still, path) in &written.stills {
                    text += &format!(
                        "  {}  (frame {}, shot {})\n",
                        path.display(),
                        still.frame,
                        still.shot
                    );
                }
                text
            });
        }
    }
    Ok(())
}

/// Run the program with these arguments (after the program name) and return
/// its exit status. Errors are printed here: text, or JSON on stderr when the
/// command line asked for `--json`.
pub fn run(args: Vec<String>) -> i32 {
    // The exporter launches this executable as its native renderer, which
    // reports its error as JSON so the exporter can keep the code and frame.
    if args.first().map(String::as_str) == Some(native::COMMAND) {
        return match native::run(&args[1..]) {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("{}", error.to_json());
                error.class().exit_status()
            }
        };
    }
    let wants_json = args.iter().any(|arg| arg == "--json");
    let result = cli::parse(args).and_then(execute);
    match result {
        Ok(()) => 0,
        Err(error) => {
            if wants_json {
                eprintln!("{}", error.to_json());
            } else {
                eprintln!("{}", error.to_text());
            }
            error.class().exit_status()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(label: &str) -> PathBuf {
        export::test_root(label)
    }

    // Intent: `new NAME` copies the Starter template to films/NAME.rs and
    // never overwrites a film.
    #[test]
    fn new_copies_the_template_once_and_refuses_a_second_time() {
        let root = scratch("new");
        let path = new_film(&root, "my-film").unwrap();
        assert_eq!(path, root.join("films/my-film.rs"));
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("//! The film `my-film`, copied from Starter."));
        assert!(text.contains("pub fn stage("));

        fs::write(&path, "my edits").unwrap();
        let error = new_film(&root, "my-film").unwrap_err();
        assert_eq!(error.code(), Code::FilmExists);
        assert_eq!(fs::read_to_string(&path).unwrap(), "my edits");
        fs::remove_dir_all(root).unwrap();
    }

    // Intent: the film appears whole or not at all, and a retry after the
    // cause is gone succeeds. A folder that cannot be written leaves nothing
    // the build would pick up.
    #[test]
    fn a_failed_new_leaves_no_film_and_the_retry_succeeds() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("new-retry");
        fs::create_dir_all(root.join("films")).unwrap();
        fs::set_permissions(root.join("films"), fs::Permissions::from_mode(0o555)).unwrap();
        let failed = new_film(&root, "my-film");
        fs::set_permissions(root.join("films"), fs::Permissions::from_mode(0o755)).unwrap();
        assert!(failed.is_err());
        assert_eq!(fs::read_dir(root.join("films")).unwrap().count(), 0);

        let path = new_film(&root, "my-film").unwrap();
        assert!(fs::read_to_string(&path).unwrap().contains("pub fn stage("));
        let names: Vec<String> = fs::read_dir(root.join("films"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(names, ["my-film.rs"]);
        fs::remove_dir_all(root).unwrap();
    }

    // Intent: the reviewed sample names stay pinned and invalid names write nothing.
    #[test]
    fn new_refuses_pinned_samples_and_bad_names_without_writing() {
        let root = scratch("new-bad");
        for (name, code) in [
            ("starter", Code::FilmExists),
            ("alpine", Code::FilmExists),
            ("My-Film", Code::BadName),
            ("a_b", Code::BadName),
            ("../escape", Code::BadName),
            ("", Code::BadName),
        ] {
            assert_eq!(new_film(&root, name).unwrap_err().code(), code, "{name:?}");
        }
        assert!(!root.join("films").exists());
        fs::create_dir_all(root.join("films")).unwrap();
        let alpine = root.join("films/alpine.rs");
        let sample = include_str!("native/starter.rs");
        fs::write(&alpine, sample).unwrap();
        let error = new_film(&root, "alpine").unwrap_err();
        assert_eq!(error.code(), Code::FilmExists);
        assert_eq!(error.next_step(), "Choose another name for your film.");
        assert_eq!(fs::read_to_string(&alpine).unwrap(), sample);
        fs::remove_dir_all(root).unwrap();
    }

    // Intent: a film's JSON `info` reports where each cut falls, as the
    // approved plan asks.
    #[test]
    fn info_reports_totals_and_cut_frames() {
        let (value, text) = info(&films::starter()).unwrap();
        assert_eq!(value["frames"], 96);
        assert_eq!(value["seconds"], 4.0);
        assert_eq!(value["cuts"], json!([48]));
        assert_eq!(value["shots"][0]["last"], 47);
        assert!(text.ends_with("cuts at frames 48\n"), "{text}");
    }
}
