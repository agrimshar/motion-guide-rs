//! The native renderer's failure behavior through the public CLI.
//! Intent: the approved plan's negative cases (invalid range, failed encoder
//! or renderer, existing output, unavailable Metal) hold for the default
//! renderer, leaving no files.

mod common;

use common::*;
use std::{fs, process::Command};

fn native_render(dir: &TempDir, args: &[&str]) -> std::process::Output {
    Command::new(CLI)
        .arg("render")
        .args(args)
        .arg("--out")
        .arg(dir.path("out/clip.mp4"))
        .current_dir(&dir.0)
        .output()
        .unwrap()
}

#[test]
fn invalid_ranges_are_refused_before_anything_is_written() {
    let dir = TempDir::new("native-ranges");
    for (args, diagnostic) in [
        (&["--start", "96"][..], "outside the film's 96 frames"),
        (
            &["--start", "95", "--frames", "2"],
            "outside the film's 96 frames",
        ),
        (&["--frames", "0"], "outside the film's 96 frames"),
        (&["--shot", "3"], "Shot 3 is outside the film"),
        (&["--shot", "1", "--frames", "2"], "not both"),
    ] {
        let output = native_render(&dir, args);
        assert!(!output.status.success(), "accepted {args:?}");
        assert!(
            stderr(&output).contains(diagnostic),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(
            !dir.path("out").exists(),
            "{args:?} created the destination folder"
        );
    }
}

#[test]
fn an_existing_native_export_is_never_overwritten() {
    require_ffmpeg();
    let dir = TempDir::new("native-overwrite");
    assert!(native_render(&dir, &["--frames", "1"]).status.success());
    let (mp4, side) = (
        sha256(&dir.path("out/clip.mp4")),
        sha256(&dir.path("out/clip.json")),
    );

    let again = native_render(&dir, &["--frames", "2"]);
    assert!(!again.status.success());
    assert!(
        stderr(&again).contains("Refusing to overwrite"),
        "{}",
        stderr(&again)
    );
    assert_eq!(dir.list("out"), ["clip.json", "clip.mp4"]);
    assert_eq!(sha256(&dir.path("out/clip.mp4")), mp4);
    assert_eq!(sha256(&dir.path("out/clip.json")), side);

    // A lone sidecar also blocks the export, and no MP4 appears beside it.
    fs::remove_file(dir.path("out/clip.mp4")).unwrap();
    let lone = native_render(&dir, &["--frames", "1"]);
    assert!(!lone.status.success());
    assert_eq!(dir.list("out"), ["clip.json"]);
    assert!(
        stderr(&lone).contains("Refusing to overwrite"),
        "{}",
        stderr(&lone)
    );
    assert_eq!(
        sha256(&dir.path("out/clip.json")),
        side,
        "the sidecar changed"
    );
}

#[test]
fn a_failing_encoder_leaves_no_files_after_a_native_render() {
    require_ffmpeg();
    let dir = TempDir::new("native-encoder");
    let path = path_with_ffmpeg_stub(&dir, "echo 'encoder exploded' >&2; exit 1");
    let output = Command::new(CLI)
        .args(["render", "--frames", "2", "--out"])
        .arg(dir.path("out/clip.mp4"))
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("Encoder failed"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("encoder exploded"),
        "{}",
        stderr(&output)
    );
    assert_eq!(dir.list("out"), Vec::<String>::new());
}

// WGPU_BACKEND naming a backend that is not compiled in is how a Mac without
// a usable Metal adapter looks to the renderer.
#[test]
fn unavailable_metal_is_diagnosed_without_files() {
    require_ffmpeg();
    let dir = TempDir::new("native-no-metal");
    let output = Command::new(CLI)
        .args(["render", "--frames", "2", "--out"])
        .arg(dir.path("out/clip.mp4"))
        .env("WGPU_BACKEND", "vulkan")
        .current_dir(&dir.0)
        .output()
        .unwrap();
    assert!(!output.status.success());
    let text = stderr(&output);
    assert!(text.contains("error[setup.metal-unavailable]"), "{text}");
    assert_eq!(output.status.code(), Some(3));
    assert!(
        text.contains("Metal unavailable: no Metal adapter"),
        "{text}"
    );
    assert_eq!(dir.list("out"), Vec::<String>::new());

    let doctor = Command::new(CLI)
        .arg("doctor")
        .env("WGPU_BACKEND", "vulkan")
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&doctor.stdout).into_owned();
    assert!(!doctor.status.success(), "{report}");
    assert!(
        report.contains("FAIL  Metal: ") && report.contains("no Metal adapter"),
        "{report}"
    );
}
