//! A disposable copy of this project that journeys build and run, so a test
//! can run `new`, edit a film and rebuild without touching the checkout.

use super::TempDir;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::Mutex,
};

/// Protects preparing and cloning the shared seed target folder; each copy
/// builds and runs in its own cloned target afterwards.
static BUILD: Mutex<()> = Mutex::new(());

/// Copy every file the checkout tracks, or has added and not ignored, except
/// the films in `films/`. A person's own films would otherwise take the names
/// the journeys create (`my-film`, `broken`, `later`) and fail them, or fail
/// to build; the copy needs only the built-in Starter.
pub fn copy_project(dir: &TempDir) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    let listing = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(source)
        .output()
        .unwrap();
    assert!(listing.status.success());
    let copy = dir.path("project");
    for name in listing.stdout.split(|b| *b == 0).filter(|n| !n.is_empty()) {
        let name = String::from_utf8(name.to_vec()).unwrap();
        if name.starts_with("films/") && name.ends_with(".rs") {
            continue;
        }
        let from = source.join(&name);
        if from.is_file() {
            let to = copy.join(&name);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(&from, &to).unwrap();
        }
    }
    copy
}

fn cargo_build(project: &Path, target: &Path) {
    let output = Command::new("cargo")
        .args(["build", "--release", "--locked", "--target-dir"])
        .arg(target)
        .current_dir(project)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "cargo build failed in the copy:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The copy's own target folder, cloned from a base that already holds the
/// dependencies.
///
/// Copies of one project share a Cargo package identity, so a shared folder
/// would also share the build script's output and one copy would run
/// another's films.
fn prepare_target(project: &Path) -> PathBuf {
    let _held = BUILD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("journey-base");
    let target = project.parent().unwrap().join("journey-target");
    if !target.exists() {
        if !base.exists() {
            cargo_build(project, &base);
        }
        // `-c` clones on APFS, so the dependencies cost no copying.
        let cloned = Command::new("cp")
            .arg("-cR")
            .arg(&base)
            .arg(&target)
            .status()
            .unwrap();
        assert!(cloned.success(), "cannot clone the dependency build");
    }
    target
}

/// Build the copy in release mode and return a private copy of the binary.
pub fn build(project: &Path) -> PathBuf {
    let target = prepare_target(project);
    cargo_build(project, &target);
    let binary = project.join("motion-guide-under-test");
    // A rebuilt copy needs a new file: macOS keeps the code signature it
    // checked for the old contents of a reused path and kills the new binary
    // with "Code Signature Invalid".
    let _ = fs::remove_file(&binary);
    fs::copy(target.join("release/motion-guide"), &binary).unwrap();
    binary
}

/// Run a command the way the guides tell a person to: `cargo run --release --`
/// from the project folder, which builds anything that changed first.
pub fn cargo_run(project: &Path, args: &[&str]) -> Output {
    let target = prepare_target(project);
    Command::new("cargo")
        .args(["run", "--release", "--locked", "--quiet", "--target-dir"])
        .arg(target)
        .arg("--")
        .args(args)
        .current_dir(project)
        .output()
        .unwrap()
}

/// Run the binary from the project folder, as a person's terminal would.
pub fn run(binary: &Path, project: &Path, args: &[&str]) -> Output {
    Command::new(binary)
        .args(args)
        .current_dir(project)
        .output()
        .unwrap()
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The JSON object a command printed on stdout.
pub fn json_out(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|e| panic!("stdout is not one JSON object ({e}): {}", stdout(output)))
}

/// A failed command's stdout is empty, and its stderr is one JSON error.
pub fn json_error_alone(output: &Output, code: &str, exit: i32) -> serde_json::Value {
    assert!(output.stdout.is_empty(), "an error wrote to stdout");
    json_error(output, code, exit)
}

/// The JSON error a command printed on stderr, checked against its exit status.
pub fn json_error(output: &Output, code: &str, exit: i32) -> serde_json::Value {
    assert_eq!(
        output.status.code(),
        Some(exit),
        "{}",
        super::stderr(output)
    );
    let error: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap_or_else(|e| {
        panic!(
            "stderr is not one JSON object ({e}): {}",
            super::stderr(output)
        )
    });
    assert_eq!(error["schema"], "motion-guide.error.v1");
    assert_eq!(error["code"], code);
    assert_eq!(error["exit"], exit);
    assert!(!error["hint"].as_str().unwrap_or_default().is_empty());
    error
}
