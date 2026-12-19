//! Intent: the approved toolkit port matches a pinned upstream Metal capture.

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

#[test]
fn toolkit_matches_the_pinned_upstream_metal_capture() {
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
    let mut renderer = Renderer::new().unwrap();
    let film = Film::parse("24\n3\tToolkit\n").unwrap();
    let mut shadowed = Vec::new();
    for frame in 0..3 {
        let scene = sample_with(&film, frame, frame == 2, stage).unwrap();
        renderer.submit(&scene, 0).unwrap();
        let mut raw = Vec::new();
        renderer.write(0, &mut raw).unwrap();
        let actual = downscale(&raw);
        let mut expected = Vec::new();
        for row in 0..108 {
            let start = (row * 3 * 192 + frame as usize * 192) * 3;
            expected.extend_from_slice(&reference.stdout[start..start + 192 * 3]);
        }
        let difference = actual
            .iter()
            .zip(&expected)
            .map(|(a, b)| (f64::from(*a) - f64::from(*b)).abs())
            .sum::<f64>()
            / actual.len() as f64;
        println!("toolkit frame {frame}: mean difference {difference:.3}/255");
        assert!(difference < 2.0, "frame {frame}: {difference:.3}/255");
        if frame == 0 {
            shadowed = actual.clone();
        } else if frame == 1 {
            let shadow_change = actual
                .iter()
                .zip(&shadowed)
                .map(|(a, b)| (f64::from(*a) - f64::from(*b)).abs())
                .sum::<f64>()
                / actual.len() as f64;
            println!("shadow switch difference {shadow_change:.3}/255");
            assert!(
                shadow_change > 1.0,
                "the shadows switch did not change the frame"
            );
        }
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
}
