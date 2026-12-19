//! Intent: the approved Alpine port and all inspection passes match the
//! pinned upstream Metal captures across the complete 120-frame shot.

mod common;

use common::{CLI, TempDir, parity, require_ffmpeg, stderr};
use std::{path::Path, process::Command};

fn reference(name: &str) -> Vec<Vec<u8>> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/data/alpine-{name}-192x108.png"));
    let output = Command::new("ffmpeg")
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(path)
        .args(["-pix_fmt", "rgb24", "-f", "rawvideo", "pipe:1"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let row_bytes = 8 * parity::W * 3;
    assert_eq!(output.stdout.len(), 15 * parity::H * row_bytes);
    (0..120)
        .map(|index| {
            let mut frame = Vec::with_capacity(parity::FRAME);
            for line in 0..parity::H {
                let start = (index / 8 * parity::H + line) * row_bytes + index % 8 * parity::W * 3;
                frame.extend_from_slice(&output.stdout[start..start + parity::W * 3]);
            }
            frame
        })
        .collect()
}

fn anchor_shifts(actual: &[u8], reference: &[u8], name: &str) {
    // Alpine's frame-zero ridge and racer occupy these two reference regions.
    for (x, y) in [(70i32, 50i32), (120, 52)] {
        let mut best = (u64::MAX, 0, 0);
        for dy in -6..=6 {
            for dx in -6..=6 {
                let mut error = 0u64;
                for py in -5..=5 {
                    for px in -5..=5 {
                        let expected = ((y + py) as usize * parity::W + (x + px) as usize) * 3;
                        let observed =
                            ((y + py + dy) as usize * parity::W + (x + px + dx) as usize) * 3;
                        for channel in 0..3 {
                            error += u64::from(
                                actual[observed + channel].abs_diff(reference[expected + channel]),
                            );
                        }
                    }
                }
                if error < best.0 {
                    best = (error, dx, dy);
                }
            }
        }
        assert!(
            best.1.abs() < 4 && best.2.abs() < 4,
            "{name}: anchor {x},{y} shifted {},{} pixels",
            best.1,
            best.2
        );
    }
}

fn framing(frames: &[Vec<u8>]) {
    for (frame, x, y) in [
        (0, 95.44, 52.48),
        (30, 100.69, 59.60),
        (60, 94.66, 61.49),
        (90, 91.58, 53.82),
        (119, 95.33, 52.15),
    ] {
        let (count, actual_x, actual_y) = parity::ball(&frames[frame]);
        assert!(count > 500, "frame {frame}: only {count} orange pixels");
        assert!(
            (actual_x - x).abs() < 4.0 && (actual_y - y).abs() < 4.0,
            "frame {frame}: racer at {actual_x:.2},{actual_y:.2}, expected {x},{y}"
        );
    }
}

#[test]
fn alpine_and_each_pass_match_the_upstream_shot() {
    require_ffmpeg();
    let dir = TempDir::new("alpine-journey");
    for name in ["guide", "clean", "wire", "depth", "ids"] {
        let expected = reference(name);
        if name == "guide" {
            framing(&expected);
        }
        let out = dir.path(&format!("alpine-{name}.mp4"));
        let output = Command::new(CLI)
            .args(["render", "alpine", "--pass", name, "--out"])
            .arg(&out)
            .output()
            .unwrap();
        assert!(output.status.success(), "{name}: {}", stderr(&output));
        parity::assert_stream(&out, 120);
        let actual = parity::decode(&out);
        anchor_shifts(&actual[0], &expected[0], name);
        if name == "guide" {
            framing(&actual);
        }
        let worst = parity::assert_matches_reference(&actual, &expected);
        println!("{name}: worst frame mean difference {worst:.4}/255");
    }
}

// Intent: the approved pass selection applies to films other than Alpine.
#[test]
fn starter_supports_each_pass_and_clean_omits_its_subject() {
    require_ffmpeg();
    let dir = TempDir::new("starter-passes");
    let mut images = Vec::new();
    for name in ["guide", "clean", "wire", "depth", "ids"] {
        let out = dir.path(&format!("starter-{name}.mp4"));
        let output = Command::new(CLI)
            .args([
                "render", "starter", "--frames", "1", "--pass", name, "--out",
            ])
            .arg(&out)
            .output()
            .unwrap();
        assert!(output.status.success(), "{name}: {}", stderr(&output));
        images.push(parity::decode(&out).remove(0));
    }
    assert!(parity::ball(&images[0]).0 > 150);
    assert_eq!(parity::ball(&images[1]).0, 0);
    for image in &images[2..] {
        assert!(parity::mean_abs_difference(image, &images[0]) > 5.0);
    }
}
