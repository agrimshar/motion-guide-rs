//! Scene primitives for code-first films: metres, Y up, right-handed. Maths
//! runs in f64 and meets the GPU as f32, as in the upstream C++ engine.

use bytemuck::{Pod, Zeroable};
use std::f64::consts::PI;
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct V {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const fn v(x: f64, y: f64, z: f64) -> V {
    V { x, y, z }
}

pub const Y: V = v(0.0, 1.0, 0.0);

impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        v(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}

impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        v(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}

impl Mul<f64> for V {
    type Output = V;
    fn mul(self, k: f64) -> V {
        v(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for V {
    type Output = V;
    fn neg(self) -> V {
        v(-self.x, -self.y, -self.z)
    }
}

impl V {
    pub fn times(self, b: V) -> V {
        v(self.x * b.x, self.y * b.y, self.z * b.z)
    }

    pub fn dot(self, b: V) -> f64 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }

    pub fn cross(self, b: V) -> V {
        v(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
        )
    }

    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn unit(self) -> V {
        self * (1.0 / self.len().max(1e-10))
    }
}

pub fn mix(a: V, b: V, t: f64) -> V {
    a + (b - a) * t
}

/// A rotation, as the three images of the axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Basis {
    pub x: V,
    pub y: V,
    pub z: V,
}

pub const IDENTITY: Basis = Basis {
    x: v(1.0, 0.0, 0.0),
    y: v(0.0, 1.0, 0.0),
    z: v(0.0, 0.0, 1.0),
};

impl Basis {
    pub fn apply(&self, p: V) -> V {
        self.x * p.x + self.y * p.y + self.z * p.z
    }

    pub fn then(&self, b: Basis) -> Basis {
        Basis {
            x: self.apply(b.x),
            y: self.apply(b.y),
            z: self.apply(b.z),
        }
    }
}

pub fn rz(a: f64) -> Basis {
    Basis {
        x: v(a.cos(), a.sin(), 0.0),
        y: v(-a.sin(), a.cos(), 0.0),
        z: v(0.0, 0.0, 1.0),
    }
}

/// A position and orientation that places a primitive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub o: V,
    pub b: Basis,
}

pub const WORLD: Frame = Frame {
    o: v(0.0, 0.0, 0.0),
    b: IDENTITY,
};

impl Frame {
    pub fn apply(&self, p: V) -> V {
        self.o + self.b.apply(p)
    }

    pub fn at(&self, p: V, r: Basis) -> Frame {
        Frame {
            o: self.apply(p),
            b: self.b.then(r),
        }
    }
}

/// The group a triangle is drawn as; the shader treats some groups (the
/// ground, backdrop and effects) differently when it casts shadows.
pub const GROUND: u32 = 0;
pub const SET: u32 = 1;
pub const LEAD: u32 = 4;

/// One triangle exactly as the shader reads it: 44 bytes, packed corners.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct Triangle {
    pub a: [f32; 3],
    pub color: u32,
    pub b: [f32; 3],
    pub group: u32,
    pub c: [f32; 3],
}

fn f32s(p: V) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

#[derive(Debug, Clone)]
pub struct Scene {
    pub triangles: Vec<Triangle>,
    pub cam: V,
    pub look: V,
    /// Focal length in millimetres on a 36 mm wide sensor.
    pub lens: f64,
    pub roll: f64,
    pub far_fog: f64,
    /// Sky colours, 0..255 per channel: `high` at the zenith, `low` at the horizon.
    pub high: V,
    pub low: V,
    pub sun: V,
    pub group: u32,
}

impl Default for Scene {
    fn default() -> Scene {
        Scene {
            triangles: Vec::new(),
            cam: V::default(),
            look: V::default(),
            lens: 35.0,
            roll: 0.0,
            far_fog: 90.0,
            high: v(117.0, 133.0, 150.0),
            low: v(232.0, 225.0, 206.0),
            sun: v(0.65, 0.83, 0.42),
            group: GROUND,
        }
    }
}

impl Scene {
    pub fn camera(&mut self, cam: V, look: V, lens: f64) {
        self.cam = cam;
        self.look = look;
        self.lens = lens;
    }

    pub fn tri(&mut self, a: V, b: V, c: V, color: u32) {
        self.triangles.push(Triangle {
            a: f32s(a),
            color,
            b: f32s(b),
            group: self.group,
            c: f32s(c),
        });
    }

    pub fn quad(&mut self, a: V, b: V, c: V, d: V, color: u32) {
        self.tri(a, b, c, color);
        self.tri(a, c, d, color);
    }

    /// A box of width, height and depth `whd` centred on `p` in frame `t`.
    pub fn cuboid(&mut self, t: Frame, p: V, whd: V, color: u32) {
        let t = t.at(p, IDENTITY);
        let corner = |i: usize| {
            let half = |bit: usize| if i & bit != 0 { 0.5 } else { -0.5 };
            t.apply(v(half(1), half(2), half(4)).times(whd))
        };
        let pts: [V; 8] = std::array::from_fn(corner);
        for q in [
            [0, 1, 3, 2],
            [4, 6, 7, 5],
            [0, 4, 5, 1],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 5, 7, 3],
        ] {
            self.quad(pts[q[0]], pts[q[1]], pts[q[2]], pts[q[3]], color);
        }
    }

    /// A UV sphere of `n` segments (4 to 32), stretched to `size`.
    pub fn ball(&mut self, t: Frame, p: V, size: V, color: u32, r: Basis, n: usize) {
        let t = t.at(p, r);
        let n = n.clamp(4, 32);
        let mut ring = [V::default(); 33];
        for j in 0..=n / 2 {
            let a = PI * (j as f64 / (n / 2) as f64 - 0.5);
            let (mut prev, mut last) = (V::default(), V::default());
            for (i, above) in ring.iter_mut().enumerate().take(n + 1) {
                let b = 2.0 * PI * i as f64 / n as f64;
                let p = t.apply(v(a.cos() * b.sin(), a.sin(), a.cos() * b.cos()).times(size));
                if i > 0 && j > 0 {
                    if j > 1 {
                        self.tri(prev, *above, p, color);
                    }
                    if j < n / 2 {
                        self.tri(prev, p, last, color);
                    }
                }
                prev = *above;
                last = p;
                *above = p;
            }
        }
    }
}

/// What the shader needs to know about the camera, laid out as its uniform:
/// seven vec4 followed by `layer` and `shadow` flags. The `w` components
/// carry look distance, near depth, pixels per metre of focal length, far
/// fog distance, the shadow switch and the output size.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct Camera {
    pub origin: [f32; 4],
    pub forward: [f32; 4],
    pub horizontal: [f32; 4],
    pub vertical: [f32; 4],
    pub sun: [f32; 4],
    pub horizon: [f32; 4],
    pub zenith: [f32; 4],
    pub settings: [u32; 4],
}

/// The exporter reads headerless RGB24 of exactly this size.
pub use crate::helper::{HEIGHT, WIDTH};
/// Sensor width the lens is measured against.
const SENSOR_MM: f64 = 36.0;
/// Depth at which geometry meets the camera plane.
const NEAR: f64 = 0.035;

fn f4(p: V, w: f64) -> [f32; 4] {
    [p.x as f32, p.y as f32, p.z as f32, w as f32]
}

impl Scene {
    pub fn camera_uniform(&self) -> Result<Camera, &'static str> {
        let forward = (self.look - self.cam).unit();
        let mut right = forward.cross(Y).unit();
        let up = right.cross(forward);
        let sun_ok = self.sun.len() > 1e-6;
        if !(right.len() > 0.99
            && self.lens > 0.0
            && self.far_fog > 0.0
            && sun_ok
            && self.roll.is_finite())
        {
            return Err("Choose a valid lens, sun and camera. Avoid looking straight up or down.");
        }
        right = right * self.roll.cos() + up * self.roll.sin();
        let up = right.cross(forward);
        let sun = self.sun.unit();
        Ok(Camera {
            origin: f4(self.cam, (self.look - self.cam).len()),
            forward: f4(forward, NEAR),
            horizontal: f4(right, self.lens * f64::from(WIDTH) / SENSOR_MM),
            vertical: f4(up, self.far_fog),
            sun: f4(sun, if sun.y > 0.0001 { 1.0 } else { 0.0 }),
            horizon: f4(self.low, f64::from(WIDTH)),
            zenith: f4(self.high, f64::from(HEIGHT)),
            settings: [0; 4],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Intent: native primitives must match the upstream C++ ones; counts and
    // sizes are worked out from their definitions, not from this code.
    #[test]
    fn a_box_is_twelve_triangles_and_a_16_segment_ball_is_224() {
        let mut scene = Scene::default();
        scene.cuboid(WORLD, v(0.0, 0.0, 0.0), v(1.0, 1.0, 1.0), 0);
        assert_eq!(scene.triangles.len(), 12);
        let mut scene = Scene::default();
        scene.ball(WORLD, V::default(), v(1.0, 1.0, 1.0), 0, IDENTITY, 16);
        // Rows 1..=8 of 16 quads: 2 triangles each, minus one at each pole row.
        assert_eq!(scene.triangles.len(), 16 * 2 * 8 - 16 * 2);
        assert_eq!(std::mem::size_of::<Triangle>(), 44);
        assert_eq!(std::mem::size_of::<Camera>(), 128);
    }

    #[test]
    fn the_36_mm_sensor_sets_the_focal_scale() {
        let mut scene = Scene::default();
        scene.camera(v(0.0, 0.0, 7.0), v(0.0, 0.0, 0.0), 34.0);
        let camera = scene.camera_uniform().unwrap();
        assert_eq!(camera.horizontal[3], (34.0f64 * 1920.0 / 36.0) as f32);
        assert_eq!(camera.forward[0..3], [0.0, 0.0, -1.0]);
    }

    #[test]
    fn looking_straight_up_is_refused() {
        let mut scene = Scene::default();
        scene.camera(v(0.0, 0.0, 0.0), v(0.0, 5.0, 0.0), 35.0);
        assert!(scene.camera_uniform().is_err());
    }
}
