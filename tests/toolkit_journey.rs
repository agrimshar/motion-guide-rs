//! Intent: the approved toolkit port matches a pinned upstream Metal capture.

mod common;

use common::parity::{assert_matches_reference, mean_abs_difference};
use motion_guide::{
    native::{gpu::Renderer, sample_with, scene::*},
    timing::{Beat, Film},
};
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn stage(s: &mut Scene, beat: &mut Beat) {
    s.camera_with_roll(v(0.0, 3.0, 12.0), v(0.0, 1.0, 0.0), 36.0, 0.08);
    s.group = GROUND;
    s.cuboid(WORLD, v(0.0, -0.1, 0.0), v(30.0, 0.2, 20.0), 0xa4a593);
    s.group = SET;
    s.cuboid(WORLD, v(0.0, 2.0, -4.0), v(11.0, 4.0, 0.25), 0x647882);
    s.group = BACKDROP;
    s.cuboid(WORLD, v(-5.0, 3.0, -6.0), v(2.0, 6.0, 0.2), 0x718396);
    if s.empty {
        return;
    }
    s.group = PROP;
    s.box_with(
        WORLD,
        v(-3.0, 1.0, 0.0),
        v(1.5, 2.0, 1.0),
        0xd27342,
        ry(0.35).then(rx(0.2)),
        v(0.65, 1.0, 0.7),
        0.4,
    );
    s.group = LEAD;
    s.ball(
        WORLD,
        v(-1.0, 1.0, 0.0),
        v(0.8, 0.8, 0.8),
        0xe75a27,
        rz(0.3),
        12,
    );
    s.group = SECOND;
    s.tube(
        v(1.0, 0.3, 0.0),
        v(1.0, 2.0, 0.0),
        0.65,
        0.3,
        0x5c9d7c,
        8,
        0.8,
    );
    s.group = CROWD;
    s.beam(
        WORLD,
        v(2.2, 0.4, 0.0),
        v(3.5, 2.0, 0.0),
        0.22,
        0.32,
        0xb3945e,
        8,
        0.7,
    );
    s.group = FX;
    s.tri(
        v(-1.0, 3.0, -1.0),
        v(0.0, 4.0, -1.0),
        v(1.0, 3.0, -1.0),
        0xf0d45a,
    );
    s.group = PROP;
    s.quad(
        v(-4.0, 0.03, 1.0),
        v(-4.0, 0.03, 3.0),
        v(4.0, 0.03, 3.0),
        v(4.0, 0.03, 1.0),
        0x75835d,
    );
    beat.shadows = beat.frame != 1;
}

fn downscale(frame: &[u8]) -> Vec<u8> {
    let mut child = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-f",
            "rawvideo",
            "-pixel_format",
            "rgb24",
            "-video_size",
            "1920x1080",
            "-i",
            "pipe:0",
            "-vf",
            "scale=192:108:flags=area+accurate_rnd+full_chroma_int",
            "-frames:v",
            "1",
            "-pix_fmt",
            "rgb24",
            "-f",
            "rawvideo",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let data = frame.to_vec();
    let writer = std::thread::spawn(move || {
        input.write_all(&data).unwrap();
    });
    let result = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(result.status.success());
    result.stdout
}

fn reference_frames() -> Vec<Vec<u8>> {
    common::require_ffmpeg();
    let reference = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-i",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/data/toolkit-guide-192x108.png"
            ),
            "-pix_fmt",
            "rgb24",
            "-f",
            "rawvideo",
            "pipe:1",
        ])
        .output()
        .unwrap();
    assert!(reference.status.success());
    assert_eq!(reference.stdout.len(), 3 * 192 * 108 * 3);
    (0..3)
        .map(|frame| {
            let mut image = Vec::new();
            for row in 0..108 {
                let start = (row * 3 * 192 + frame * 192) * 3;
                image.extend_from_slice(&reference.stdout[start..start + 192 * 3]);
            }
            image
        })
        .collect()
}

#[test]
fn toolkit_matches_the_pinned_upstream_metal_capture() {
    let references = reference_frames();
    let mut renderer = Renderer::new().unwrap();
    let film = Film::parse("24\n3\tToolkit\n").unwrap();
    let mut shadowed = Vec::new();
    let mut rendered = Vec::new();
    for frame in 0..3 {
        let scene = sample_with(&film, frame, frame == 2, stage).unwrap();
        renderer.submit(&scene, 0).unwrap();
        let mut raw = Vec::new();
        renderer.write(0, &mut raw).unwrap();
        let actual = downscale(&raw);
        let difference = assert_matches_reference(
            std::slice::from_ref(&actual),
            std::slice::from_ref(&references[frame as usize]),
        );
        println!("toolkit frame {frame}: mean difference {difference:.3}/255");
        if frame == 0 {
            shadowed = actual.clone();
        } else if frame == 1 {
            let shadow_change = mean_abs_difference(&actual, &shadowed);
            println!("shadow switch difference {shadow_change:.3}/255");
            assert!(
                shadow_change > 1.0,
                "the shadows switch did not change the frame"
            );
        }
        rendered.push(actual.clone());
        if frame < 2 {
            let (mut count, mut x, mut y) = (0usize, 0usize, 0usize);
            for (index, pixel) in actual.as_chunks::<3>().0.iter().enumerate() {
                let px = index % 192;
                if (65..95).contains(&px)
                    && pixel[0] > 115
                    && i16::from(pixel[0]) > i16::from(pixel[1]) + 40
                    && i16::from(pixel[1]) > i16::from(pixel[2]) + 6
                {
                    count += 1;
                    x += px;
                    y += index / 192;
                }
            }
            assert!(count > 40, "frame {frame}: only {count} ball pixels");
            let (x, y) = (x as f64 / count as f64, y as f64 / count as f64);
            println!("toolkit frame {frame}: ball anchor {x:.1},{y:.1}");
            assert!((x - 80.0).abs() < 4.0 && (y - 52.0).abs() < 4.0);
        }
    }
    assert_primitive_landmarks(&rendered, &references);
}

fn pixel(frame: &[u8], index: usize) -> &[u8] {
    &frame[index * 3..index * 3 + 3]
}

fn assert_primitive_landmarks(rendered: &[Vec<u8>], references: &[Vec<u8>]) {
    let regions = [
        ("box", 32..63, 34..68),
        ("ball", 66..95, 36..68),
        ("tube", 100..124, 35..68),
        ("beam", 125..158, 35..68),
        ("triangle", 82..116, 4..26),
        ("quad", 10..175, 70..92),
    ];
    let differs = |a: &[u8], b: &[u8]| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 25);
    for (name, xs, ys) in regions {
        let indices: Vec<_> = ys
            .clone()
            .flat_map(|y| xs.clone().map(move |x| y * 192 + x))
            .collect();
        let mask: Vec<_> = indices
            .into_iter()
            .filter(|&i| differs(pixel(&references[1], i), pixel(&references[2], i)))
            .collect();
        assert!(mask.len() > 40, "{name} reference mask is empty");
        let center = |points: &[usize]| {
            let (x, y) = points
                .iter()
                .fold((0usize, 0usize), |(x, y), i| (x + i % 192, y + i / 192));
            (
                x as f64 / points.len() as f64,
                y as f64 / points.len() as f64,
            )
        };
        let expected_center = center(&mask);
        for (frame, image) in rendered.iter().enumerate().take(2) {
            // Searching the rendered frame prevents overlapping old pixels from hiding a shifted shape.
            let mut best = (u64::MAX, 0isize, 0isize);
            for dy in -8isize..=8 {
                for dx in -12isize..=12 {
                    let mut error = 0u64;
                    let mut valid = true;
                    for &i in &mask {
                        let x = (i % 192) as isize + dx;
                        let y = (i / 192) as isize + dy;
                        if !(0..192).contains(&x) || !(0..108).contains(&y) {
                            valid = false;
                            break;
                        }
                        let shifted = y as usize * 192 + x as usize;
                        error += pixel(image, shifted)
                            .iter()
                            .zip(pixel(&references[frame], i))
                            .map(|(a, b)| u64::from(a.abs_diff(*b)))
                            .sum::<u64>();
                    }
                    if valid && error < best.0 {
                        best = (error, dx, dy);
                    }
                }
            }
            assert!(
                best.0 < mask.len() as u64 * 3 * 25,
                "frame {frame}: {name} missing from search area"
            );
            let (x, y) = (
                expected_center.0 + best.1 as f64,
                expected_center.1 + best.2 as f64,
            );
            assert!(
                best.1.abs() < 4 && best.2.abs() < 4,
                "frame {frame}: {name} anchor {x:.1},{y:.1}, reference {:.1},{:.1}",
                expected_center.0,
                expected_center.1
            );
            println!(
                "frame {frame}: {name} anchor {x:.1},{y:.1}, reference {:.1},{:.1}; displacement {},{}",
                expected_center.0, expected_center.1, best.1, best.2
            );
        }
    }
    let unexpected = (0..192 * 108)
        .filter(|&i| differs(pixel(&rendered[2], i), pixel(&references[2], i)))
        .count();
    assert!(
        unexpected <= 40,
        "empty scene has unexpected foreground: {unexpected} pixels"
    );
    for (name, x, y, color) in [
        ("set", 140, 30, [78, 93, 102]),
        ("backdrop", 40, 3, [88, 102, 116]),
    ] {
        let index = y * 192 + x;
        assert_eq!(pixel(&references[2], index), color);
        assert!(
            !differs(pixel(&rendered[2], index), &color),
            "empty scene lost {name}"
        );
    }
}

// Intent: the approved four-pixel landmark bound rejects a displaced primitive.
#[test]
#[should_panic(expected = "triangle anchor")]
fn displaced_triangle_control() {
    let references = reference_frames();
    let mut changed = references.clone();
    for frame in 0..2 {
        for y in 4..26 {
            for x in 82..116 {
                let i = y * 192 + x;
                if pixel(&references[frame], i) != pixel(&references[2], i) {
                    changed[frame][i * 3..i * 3 + 3].copy_from_slice(pixel(&references[2], i));
                }
            }
        }
        for y in 4..26 {
            for x in 82..116 {
                let i = y * 192 + x;
                if pixel(&references[frame], i) != pixel(&references[2], i) {
                    let destination = i + 8;
                    changed[frame][destination * 3..destination * 3 + 3]
                        .copy_from_slice(pixel(&references[frame], i));
                }
            }
        }
    }
    assert_matches_reference(&changed, &references);
    assert_primitive_landmarks(&changed, &references);
}

// Intent: the approved empty-scene switch rejects actors anywhere in the frame.
#[test]
#[should_panic(expected = "empty scene has unexpected foreground")]
fn misplaced_empty_actor_control() {
    let references = reference_frames();
    let mut changed = references.clone();
    for y in 4..26 {
        for x in 82..116 {
            let i = y * 192 + x;
            let destination = i + 36;
            changed[2][destination * 3..destination * 3 + 3]
                .copy_from_slice(pixel(&references[0], i));
        }
    }
    assert_matches_reference(&changed, &references);
    assert_primitive_landmarks(&changed, &references);
}

// Intent: the approved four-pixel limit detects a five-pixel move of every shape.
#[test]
fn each_primitive_rejects_a_five_pixel_translation() {
    let references = reference_frames();
    let differs = |a: &[u8], b: &[u8]| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 25);
    for (name, xs, ys, dx, dy) in [
        ("box", 32..63, 34..68, 5, 0),
        ("ball", 66..95, 36..68, 0, 5),
        ("tube", 100..124, 35..68, -5, 0),
        ("beam", 125..158, 35..68, 5, 0),
        ("triangle", 82..116, 4..26, 5, 0),
        ("quad", 10..175, 70..92, 5, 0),
    ] {
        let stencil: Vec<_> = ys
            .flat_map(|y| xs.clone().map(move |x| (x, y)))
            .filter(|&(x, y)| {
                differs(
                    pixel(&references[1], y * 192 + x),
                    pixel(&references[2], y * 192 + x),
                )
            })
            .collect();
        let mut changed = references.clone();
        for frame in 0..2 {
            for &(x, y) in &stencil {
                let i = y * 192 + x;
                changed[frame][i * 3..i * 3 + 3].copy_from_slice(pixel(&references[2], i));
            }
            for &(x, y) in &stencil {
                let i = y * 192 + x;
                let target = (y as isize + dy) as usize * 192 + (x as isize + dx) as usize;
                changed[frame][target * 3..target * 3 + 3]
                    .copy_from_slice(pixel(&references[frame], i));
            }
        }
        let error = std::panic::catch_unwind(|| assert_primitive_landmarks(&changed, &references))
            .expect_err("translation must be rejected");
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap_or("");
        assert!(
            message.contains(name),
            "{name} translation failed for the wrong reason: {message}"
        );
    }
}

// Intent: the empty scene retains its background, not only the absence of actors.
#[test]
fn empty_background_displacements_are_rejected() {
    let references = reference_frames();
    for (name, xs, ys) in [("set", 145..180, 15..56), ("backdrop", 25..60, 0..12)] {
        let mut changed = references.clone();
        for y in ys {
            for x in xs.clone() {
                let i = y * 192 + x;
                changed[2][i * 3..i * 3 + 3].copy_from_slice(pixel(&references[2], i + 5));
            }
        }
        let error = std::panic::catch_unwind(|| assert_primitive_landmarks(&changed, &references))
            .expect_err("background displacement must be rejected");
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap_or("");
        assert!(
            message.contains("empty scene has unexpected foreground"),
            "{name} failed for the wrong reason: {message}"
        );
    }
}
