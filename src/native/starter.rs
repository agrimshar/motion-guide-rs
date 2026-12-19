//! The Starter film in code: a ball crosses a row of posts while a wide lens
//! and then a tracking lens watch the same action. This is the Rust twin of
//! upstream's `films/starter/film.cpp`; edit `stage` to make a film of your own.

use super::scene::{GROUND, LEAD, SET, Scene, WORLD, mix, rz, v};
use crate::timing::Beat;

pub const FPS: u32 = 24;
/// Shot names and lengths in frames, in order.
pub const SHOTS: [(&str, u32); 2] = [("Wide", 48), ("Track", 48)];

/// The shot table exactly as the C++ helper prints it with no arguments.
pub fn table() -> String {
    let mut text = format!("{FPS}\n");
    for (name, frames) in SHOTS {
        text += &format!("{frames}\t{name}\n");
    }
    text
}

pub fn stage(scene: &mut Scene, beat: &mut Beat) {
    let x = -4.8 + 2.4 * beat.seconds; // 2.4 metres per second
    let phase = (beat.seconds % 0.8) / 0.8;
    let centre = v(x, 0.48 + 3.136 * phase * (1.0 - phase), 0.0);
    if beat.shot == 1 {
        scene.camera(
            v(-2.8 + 2.0 * beat.progress, 1.2, 7.0),
            v(-2.25, 1.0, 0.0),
            34.0,
        );
    } else {
        scene.camera(
            v(x + 0.45, 0.46, 2.8),
            mix(centre, v(x, 1.0, 0.0), 0.7),
            41.0,
        );
    }
    scene.group = GROUND;
    scene.cuboid(WORLD, v(0.0, -0.1, 0.0), v(80.0, 0.2, 50.0), 0xb6b3a1);
    scene.group = SET;
    for i in -12..=12 {
        scene.cuboid(
            WORLD,
            v(f64::from(i), 1.5, -3.0),
            v(0.35, 3.0, 0.3),
            0x557282,
        );
    }
    if scene.empty {
        return;
    }
    scene.group = LEAD;
    scene.ball(
        WORLD,
        centre,
        v(0.48, 0.48, 0.48),
        0xe75a27,
        rz(-x / 0.48),
        16,
    );
}
