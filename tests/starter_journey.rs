//! Journeys against the real pinned C++ Starter renderer on Metal.
//! Intent: the approved Stage 1 plan's shared parity gate, with the full
//! Starter, shot 2 alone and frames 45-49 exported through the CLI.

mod common;

use common::{parity, *};
use motion_guide::helper;
use std::{
    fs,
    io::Read,
    process::{Command, Stdio},
};

/// The raw frames the C++ helper writes, straight from its own stdout.
fn raw_frames(first: u32, count: u32) -> Vec<u8> {
    let built = helper::build(&helper::default_cache()).unwrap();
    let mut child = Command::new(&built.exe)
        .args([first, count, 0, 0].map(|n| n.to_string()))
        .current_dir(&built.cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut bytes = Vec::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    assert!(child.wait().unwrap().success());
    assert_eq!(bytes.len(), count as usize * FRAME_BYTES);
    bytes
}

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
    let reference = parity::reference_from_raw(&raw_frames(0, 96), 24, &dir.0);

    let full = export(&dir, "full.mp4", &[]);
    let decoded = parity::assert_full_starter(&full, &reference);

    let side: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.path("full.json")).unwrap()).unwrap();
    assert_eq!(side["mp4"]["sha256"], sha256(&full));
    assert_eq!(side["renderer"]["kind"], "cpp-metal-build");
    assert!(side["adapter"].as_str().unwrap().starts_with("Metal / "));
    assert_eq!(side["film"]["frames"], 96);
    assert_eq!(side["range"]["first_moment"]["progress"], 0.0);
    assert_eq!(side["range"]["last_moment"]["progress"], 1.0);

    // Shot 2 alone is the second half of the film, drawn from its own start.
    let track = export(&dir, "shot2.mp4", &["--shot", "2"]);
    parity::assert_stream(&track, 48);
    let alone = parity::decode(&track);
    assert_eq!(alone.len(), 48);
    parity::assert_matches_reference(&alone, &reference[48..]);
    assert!(parity::ball(&alone[0]).0 > 4 * parity::ball(&decoded[47]).0);

    // Frames 45-49 span the cut between the 34 mm and 41 mm lenses.
    let cut = export(&dir, "cut.mp4", &["--start", "45", "--frames", "5"]);
    parity::assert_stream(&cut, 5);
    parity::assert_matches_reference(&parity::decode(&cut), &reference[45..50]);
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
            "starter 24 fps",
            "01      0    48 frames   Wide",
            "02     48    48 frames   Track"
        ]
    );
}

#[test]
fn doctor_reports_every_tool_ok() {
    require_ffmpeg();
    let output = Command::new(CLI).arg("doctor").output().unwrap();
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(output.status.success(), "{text}");
    for name in [
        "python3",
        "clang++",
        "ffmpeg",
        "ffprobe",
        "upstream source",
        "C++ renderer build",
        "Metal",
    ] {
        assert!(
            text.lines()
                .any(|l| l.starts_with("ok") && l.contains(name)),
            "{name} missing:\n{text}"
        );
    }
}
