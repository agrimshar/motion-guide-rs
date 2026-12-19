//! Alpine: a single tracking shot of an air racer over a mountain valley.
//! Ported from upstream's `films/alpine/film.cpp` at the pinned revision.

use crate::native::scene::{
    BACKDROP, Frame, IDENTITY, LEAD, SET, Scene, V, X, Y, mix, noise, rx, ry, rz, v,
};
use crate::timing::Beat;
use std::f64::consts::TAU;

pub const FPS: u32 = 24;
pub const SHOTS: [(&str, u32); 1] = [("Alpine pass", 120)];
const ORANGE: u32 = 0xff511b;
const CREAM: u32 = 0xfff3cc;
const NAVY: u32 = 0x1a2840;

// Fixed colors keep the intended side of each ridge in shadow.
fn ink(color: u32) -> u32 {
    0x1000000 | color
}

#[derive(Clone, Copy)]
struct Section {
    x: f64,
    y: f64,
    height: f64,
    width: f64,
}

fn section(x: f64, y: f64, height: f64, width: f64) -> Section {
    Section {
        x,
        y,
        height,
        width,
    }
}

fn shell(s: &mut Scene, f: Frame, a: Section, b: Section, color: u32) {
    let point = |q: Section, u: f64| f.apply(v(q.x, q.y + q.height * u.cos(), q.width * u.sin()));
    for i in 0..12 {
        let u = TAU * f64::from(i) / 12.0;
        let w = TAU * f64::from(i + 1) / 12.0;
        s.quad(point(a, u), point(a, w), point(b, w), point(b, u), color);
    }
}

fn racer(s: &mut Scene, f: Frame, phase: f64) {
    s.group = LEAD;
    let body = [
        section(-3.72, 0.16, 0.055, 0.06),
        section(-3.42, 0.15, 0.18, 0.12),
        section(-2.62, 0.09, 0.29, 0.23),
        section(-2.24, 0.06, 0.34, 0.27),
        section(-0.45, 0.0, 0.57, 0.50),
        section(0.92, 0.02, 0.62, 0.54),
        section(1.86, 0.035, 0.55, 0.495),
        section(2.06, 0.035, 0.49, 0.45),
        section(2.24, 0.035, 0.39, 0.37),
    ];
    for i in 0..8 {
        shell(
            s,
            f,
            body[i],
            body[i + 1],
            if i == 2 || i == 6 { CREAM } else { ORANGE },
        );
    }
    for side in [-1.0, 1.0] {
        for i in 2..=4 {
            let (a, b) = (body[i], body[i + 1]);
            let left = v(a.x, a.y + 0.065, (a.width + 0.011) * side);
            let right = v(b.x, b.y + 0.065, (b.width + 0.011) * side);
            s.quad(
                f.apply(left),
                f.apply(right),
                f.apply(right + Y * 0.061),
                f.apply(left + Y * 0.061),
                ink(0xffdfac),
            );
        }
        for i in 0..3 {
            let i = f64::from(i);
            s.box_with(
                f,
                v(1.21 + i * 0.20, 0.05, (0.537 - i * 0.011) * side),
                v(0.09, 0.21, 0.025),
                NAVY,
                rz(0.26),
                v(1.0, 1.0, 1.0),
                0.0,
            );
        }
    }
    s.ball(
        f,
        v(-0.39, 0.43, 0.0),
        v(1.06, 0.25, 0.39),
        NAVY,
        IDENTITY,
        14,
    );
    s.ball(
        f,
        v(-0.36, 0.51, 0.0),
        v(0.91, 0.53, 0.377),
        0x244662,
        IDENTITY,
        16,
    );
    shell(
        s,
        f,
        section(-0.80, 0.49, 0.485, 0.352),
        section(-0.74, 0.49, 0.50, 0.365),
        ORANGE,
    );
    s.beam(
        f,
        v(-0.22, 0.986, 0.17),
        v(0.17, 0.913, 0.135),
        0.026,
        0.012,
        ink(0xbaf6ff),
        5,
        1.0,
    );
    for side in [-1.0, 1.0] {
        let wing = f.at(v(0.0, -0.18, 0.0), rx(-0.052 * side));
        for (z, end, color) in [
            (0.10, 3.10, ORANGE),
            (3.10, 3.46, CREAM),
            (3.46, 3.62, ORANGE),
            (3.62, 3.81, CREAM),
            (3.81, 4.43, ORANGE),
        ] {
            let edge = |distance: f64, leading| {
                wing.apply(v(
                    if leading {
                        1.0 - 0.245 * distance
                    } else {
                        -0.91 + 0.04 * distance
                    },
                    0.0,
                    side * distance,
                ))
            };
            let (a, b, c, d) = (
                edge(z, false),
                edge(z, true),
                edge(end, true),
                edge(end, false),
            );
            let ridge = wing.b.y * 0.096;
            s.quad(a, b + ridge, c + ridge, d, color);
            s.quad(a, d, c, b, color);
            s.quad(b, c, c + ridge, b + ridge, color);
            s.tri(d, c, c + ridge, color);
        }
        s.quad(
            f.apply(v(-3.72, 0.15, 0.0)),
            f.apply(v(-2.31, 0.15, 0.0)),
            f.apply(v(-3.05, 0.14, 1.4 * side)),
            f.apply(v(-3.55, 0.14, 1.4 * side)),
            ink(0xe54b20),
        );
    }
    s.quad(
        f.apply(v(-3.64, 0.21, 0.0)),
        f.apply(v(-2.33, 0.30, 0.0)),
        f.apply(v(-3.18, 1.43, 0.0)),
        f.apply(v(-3.57, 1.43, 0.0)),
        ink(0xc63118),
    );
    s.quad(
        f.apply(v(-3.57, 1.43, 0.0)),
        f.apply(v(-3.18, 1.43, 0.0)),
        f.apply(v(-3.30, 1.60, 0.0)),
        f.apply(v(-3.57, 1.60, 0.0)),
        CREAM,
    );
    // At 24 fps, a 25 Hz propeller aliases to one turn per second, keeping blades readable.
    let prop = f.at(v(2.31, 0.035, 0.0), rx(phase * 125.0));
    s.beam(
        f,
        v(2.18, 0.035, 0.0),
        v(2.32, 0.035, 0.0),
        0.396,
        0.35,
        NAVY,
        12,
        1.0,
    );
    for i in 0..3 {
        let blade = prop.at(v(0.0, 0.0, 0.0), rx(TAU * f64::from(i) / 3.0));
        s.beam(
            blade,
            v(0.0, 0.24, 0.0),
            v(0.0, 1.23, 0.055),
            0.096,
            0.058,
            NAVY,
            5,
            0.46,
        );
        s.beam(
            blade,
            v(0.0, 1.23, 0.055),
            v(0.0, 1.34, 0.06),
            0.058,
            0.024,
            CREAM,
            5,
            0.46,
        );
    }
    shell(
        s,
        f,
        section(2.35, 0.035, 0.338, 0.338),
        section(2.62, 0.035, 0.211, 0.211),
        ORANGE,
    );
    shell(
        s,
        f,
        section(2.62, 0.035, 0.211, 0.211),
        section(2.74, 0.035, 0.0, 0.0),
        ORANGE,
    );
}

fn peak(s: &mut Scene, base: V, h: f64, w: f64, light: u32, dark: u32, seed: u32) {
    let top = base + v(w * (noise(seed) - 0.5) * 0.5, h, 0.0);
    let fold = base + v((0.5 - noise(seed + 17)) * 0.8 * w, 0.0, w * 0.28);
    for side in [-1.0, 1.0] {
        let foot = base + X * (side * w);
        let (mut prev, mut last) = (v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0));
        for k in 0..=6 {
            let rim = mix(foot, fold, f64::from(k) / 6.0);
            let cap = mix(
                top,
                rim,
                if k == 6 {
                    0.29
                } else {
                    0.12 + 0.24 * noise(seed + k + 74)
                },
            );
            if k != 0 {
                s.tri(
                    top,
                    last,
                    cap,
                    ink(if side < 0.0 { 0xfff5d6 } else { 0x98bfce }),
                );
                s.quad(
                    last,
                    prev,
                    rim,
                    cap,
                    ink(if side < 0.0 { light } else { dark }),
                );
            }
            last = cap;
            prev = rim;
        }
    }
}

fn valley(s: &mut Scene, u: f64) {
    s.group = BACKDROP;
    let sun = v(34.0, 5.6, -142.0);
    for i in 0..64 {
        let edge = |k| {
            let a = TAU * f64::from(k) / 64.0;
            sun + v(a.cos(), a.sin(), 0.0) * 16.5
        };
        s.tri(sun, edge(i), edge(i + 1), ink(0xfffada));
    }
    let tops = [3.0, 8.0, -3.0, 1.0, -8.0, -4.0, -9.0, -1.0, 8.0, 0.0];
    for (i, height) in tops.into_iter().enumerate() {
        peak(
            s,
            v((i as f64 - 4.4) * 16.0, -38.0, -98.0 - (i % 3) as f64 * 5.0),
            38.0 + height,
            40.0,
            0x749eae,
            0x3d6789,
            i as u32 + 81,
        );
    }
    s.group = SET;
    for i in -4..=6 {
        let k = (i + 6) % 3;
        peak(
            s,
            v(
                f64::from(i) * 17.0 - 51.0 * u,
                -29.0,
                -45.0 - f64::from(k) * 2.0,
            ),
            22.4 + noise((k + 9) as u32) * 6.0,
            31.0,
            0x375d7c,
            0x193754,
            (k + 91) as u32,
        );
    }
    s.quad(
        v(-80.0, -23.0, -68.0),
        v(80.0, -23.0, -68.0),
        v(80.0, -42.0, -68.0),
        v(-80.0, -42.0, -68.0),
        ink(0x294368),
    );
    for i in -4..=6 {
        let k = (i + 6) % 3;
        let p = v(f64::from(i) * 10.0 - 30.0 * u, -25.0, -11.0 - f64::from(k));
        let crest = p + v(-2.0, 18.45 + noise((77 + k) as u32) * 4.1, 0.5);
        let toe = p + v(-8.0, 0.0, 4.0);
        s.tri(crest, p - X * 33.0, toe, ink(0x173554));
        s.tri(crest, toe, p + X * 33.0, ink(0x09223d));
    }
    for i in -45..=134 {
        let k = (i + 80) % 80;
        let x = (f64::from(i) - 80.0 * u) * 0.32 + 0.16 * noise((k + 11) as u32);
        let y = -6.2
            + 0.84 * (TAU * f64::from(k) / 80.0).cos()
            + 0.24 * (TAU * f64::from(k) / 20.0).cos()
            + 0.32 * noise((k + 32) as u32);
        let h = 0.48 + noise((k + 123) as u32) * 0.88;
        let p = v(x, y, -6.0);
        s.tri(p - X * 0.36, p + Y * h, p + X * 0.36, ink(0x0b2034));
        s.tri(
            p - X * 0.25 + Y * (h * 0.52),
            p + Y * (h * 1.28),
            p + X * 0.25 + Y * (h * 0.52),
            ink(0x0b2034),
        );
        s.quad(
            p - X * 0.34,
            p + X * 0.34,
            p + X * 0.34 - Y * 3.0,
            p - X * 0.34 - Y * 3.0,
            ink(0x0b2034),
        );
    }
}

pub fn stage(s: &mut Scene, beat: &mut Beat) {
    let u = f64::from(beat.frame) / 120.0;
    let a = TAU * u;
    beat.shadows = false;
    // Extrapolate the sky gradient to bring blue down near the horizon.
    s.high = v(-168.0, 107.0, 222.0);
    s.low = v(255.0, 216.0, 169.0);
    s.far_fog = 230.0;
    s.sun = v(0.57, 0.97, 0.35);
    // Change the lens or bank first when directing a different shot.
    let lens = 38.0;
    let bank = 0.31 + 0.21 * a.sin();
    s.camera_with_roll(
        v(0.0, 1.35, 15.25),
        v(0.0, 0.36, 0.0),
        lens,
        0.025 * a.sin(),
    );
    valley(s, u);
    if s.empty {
        return;
    }
    let center = v(0.55 + 0.42 * a.sin(), 0.21 + 0.31 * a.cos(), 0.53 * a.sin());
    let attitude = ry(-0.63 - 0.12 * a.cos())
        .then(rz(0.085 - 0.048 * a.sin()))
        .then(rx(bank));
    racer(
        s,
        Frame {
            o: center,
            b: attitude,
        },
        a,
    );
}
