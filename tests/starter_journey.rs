//! Journeys against real Metal rendering of Starter, held to the parity gate
//! and to the 192 x 108 reference frames recorded from the pinned upstream
//! renderer (`tests/data/README.md`).
//! Intent: the approved plan's shared parity gate, with the full Starter,
//! shot 2 alone and frames 45-49 exported through the CLI, with no Python or
//! C++ at run time.

mod common;

use common::{parity, *};
use std::{fs, process::Command};

fn export(dir: &TempDir, name: &str, args: &[&str]) -> std::path::PathBuf {
    let out = dir.path(name);
    let output = Command::new(CLI)
        .arg("render")
        .args(args)
        .arg("--out")
        .arg(&out)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    out
}

#[test]
fn starter_exports_pass_the_parity_gate() {
    require_ffmpeg();
    let dir = TempDir::new("starter-journey");
    let reference = parity::reference();
    assert_eq!(reference.len(), 96);

    let full = export(&dir, "full.mp4", &[]);
    let (decoded, full_worst) = parity::assert_full_starter(&full, &reference);
    println!("full export: worst frame difference {full_worst:.4}/255 against the reference");

    let side: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.path("full.json")).unwrap()).unwrap();
    assert_eq!(side["mp4"]["sha256"], sha256(&full));
    assert_eq!(side["renderer"]["kind"], "native-wgpu-metal");
    assert!(side["adapter"].as_str().unwrap().starts_with("Metal / "));
    assert_eq!(side["film"]["frames"], 96);
    assert_eq!(side["range"]["first_moment"]["progress"], 0.0);
    assert_eq!(side["range"]["last_moment"]["progress"], 1.0);

    // Shot 2 alone is the second half of the film, drawn from its own start.
    let track = export(&dir, "shot2.mp4", &["--shot", "2"]);
    parity::assert_stream(&track, 48);
    let alone = parity::decode(&track);
    assert_eq!(alone.len(), 48);
    let alone_worst = parity::assert_matches_reference(&alone, &reference[48..]);
    // The standalone shot must also match the same frames of the full export.
    let alone_vs_full = parity::assert_matches_reference(&alone, &decoded[48..]);
    println!("shot 2: worst {alone_worst:.4} vs reference, {alone_vs_full:.4} vs full export");
    assert!(parity::ball(&alone[0]).0 > 4 * parity::ball(&decoded[47]).0);

    // Frames 45-49 span the cut between the 34 mm and 41 mm lenses.
    let cut = export(&dir, "cut.mp4", &["--start", "45", "--frames", "5"]);
    parity::assert_stream(&cut, 5);
    let cut_frames = parity::decode(&cut);
    let cut_worst = parity::assert_matches_reference(&cut_frames, &reference[45..50]);
    let cut_vs_full = parity::assert_matches_reference(&cut_frames, &decoded[45..50]);
    println!("frames 45-49: worst {cut_worst:.4} vs reference, {cut_vs_full:.4} vs full export");
    parity::assert_framing_across_cut(&cut_frames);
    let cut_side: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.path("cut.json")).unwrap()).unwrap();
    assert_eq!(cut_side["range"]["last_moment"]["shot"], 2);
    assert_eq!(cut_side["video"]["duration"], "0.208333");
}

#[test]
fn info_lists_the_starter_shots() {
    let output = Command::new(CLI).arg("info").output().unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(
        lines,
        [
            "starter 24 fps, 96 frames, 4.000 s",
            "01      0    48 frames   Wide",
            "02     48    48 frames   Track",
            "cuts at frames 48"
        ]
    );
}

fn doctor() -> String {
    let output = Command::new(CLI).arg("doctor").output().unwrap();
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(output.status.success(), "{text}");
    text
}

#[test]
fn doctor_needs_only_the_encoder_tools_a_test_encode_and_metal() {
    require_ffmpeg();
    let text = doctor();
    let names: Vec<_> = text
        .lines()
        .map(|l| l.split(':').next().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        [
            "ok    ffmpeg",
            "ok    ffprobe",
            "ok    encode",
            "ok    Metal"
        ]
    );
}

/// A PATH folder holding only FFmpeg and ffprobe, as links to the ones found now.
fn path_with_only_ffmpeg(dir: &TempDir) -> String {
    std::fs::create_dir_all(dir.path("bin")).unwrap();
    for tool in ["ffmpeg", "ffprobe"] {
        let found = Command::new("which").arg(tool).output().unwrap().stdout;
        let found = String::from_utf8(found).unwrap();
        std::os::unix::fs::symlink(found.trim(), dir.path(&format!("bin/{tool}"))).unwrap();
    }
    dir.path("bin").display().to_string()
}

// Intent: the native renderer needs no Python or C++ toolchain at run time.
#[test]
fn a_native_export_runs_with_only_ffmpeg_on_the_path() {
    require_ffmpeg();
    let dir = TempDir::new("native-only");
    let path = path_with_only_ffmpeg(&dir);
    // The fixture must really hide Python and the compiler.
    for tool in ["python3", "xcrun", "clang++"] {
        assert!(
            Command::new(tool).env("PATH", &path).output().is_err(),
            "{tool} is still reachable"
        );
    }
    let out = dir.path("clip.mp4");
    let output = Command::new(CLI)
        .args(["render", "--start", "47", "--frames", "2", "--out"])
        .arg(&out)
        .env("PATH", &path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    parity::assert_stream(&out, 2);
    // The helper the exporter launched was this very executable, so no cached
    // or vendored C++ renderer ran.
    let side: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.path("clip.json")).unwrap()).unwrap();
    assert_eq!(side["renderer"]["kind"], "native-wgpu-metal");
    assert_eq!(
        side["renderer"]["executable_sha256"],
        sha256(std::path::Path::new(CLI))
    );
}

// Intent: the native renderer refuses what it cannot draw, and says so
// before any frame is written.
#[test]
fn the_native_renderer_refuses_other_passes_and_bad_ranges_without_output() {
    for (args, code) in [
        (["0", "1", "1", "0"], "refused.pass-unavailable"),
        (["0", "1", "0", "1"], "refused.pass-unavailable"),
        (["96", "1", "0", "0"], "usage.bad-range"),
        (["95", "2", "0", "0"], "usage.bad-range"),
        (["0", "0", "0", "0"], "usage.bad-range"),
    ] {
        let output = Command::new(CLI)
            .args(["native-frames", "starter"])
            .args(args)
            .output()
            .unwrap();
        let error = stderr(&output);
        assert!(
            error.contains(&format!("\"code\":\"{code}\"")),
            "{args:?}: {error}"
        );
        assert!(!output.status.success(), "accepted {args:?}");
        assert!(output.stdout.is_empty(), "{args:?} wrote frames");
    }
}
