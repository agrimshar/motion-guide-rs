//! Native rendering: scenes in Rust, drawn by wgpu on Metal with WGSL.
//! It speaks the helper protocol the exporter launches:
//! `native-frames FILM` prints the shot table; `native-frames FILM FIRST COUNT
//! PASS CLEAN` writes that many packed RGB24 frames to stdout.

pub mod films;
pub mod gpu;
pub mod scene;
pub mod starter;

use crate::{
    error::{Class, Code, Error, Result, SceneSpot},
    timing::Film,
};
use films::FilmDef;
use scene::Scene;
use std::{
    collections::VecDeque,
    io::{self, Write},
};

/// Subcommand the exporter launches; not for people.
pub const COMMAND: &str = "native-frames";

/// The scene of one global frame.
pub fn sample(def: &FilmDef, film: &Film, frame: u32) -> Result<Scene> {
    sample_with(film, frame, false, def.stage)
}

/// Sample a film stage with upstream's empty-scene and per-beat shadow switches.
pub fn sample_with(
    film: &Film,
    frame: u32,
    empty: bool,
    stage: impl FnOnce(&mut Scene, &mut crate::timing::Beat),
) -> Result<Scene> {
    let mut beat = film
        .beat(frame)
        .ok_or_else(|| Error::new(format!("Frame {frame} is outside the film")))?;
    let mut scene = Scene {
        empty,
        ..Scene::default()
    };
    stage(&mut scene, &mut beat);
    scene.shadows = beat.shadows;
    Ok(scene)
}

/// Render `count` frames from `first` to `out`, with a few in flight. A scene
/// that cannot be drawn is reported with its frame and shot.
pub fn render(
    def: &FilmDef,
    first: u32,
    count: u32,
    layer: u32,
    clean: bool,
    out: &mut impl Write,
) -> Result<()> {
    let film = def.film()?;
    let mut renderer = gpu::Renderer::new()?;
    eprintln!("Hardware adapter: {}", renderer.adapter);
    let mut pending = VecDeque::new();
    for i in 0..count {
        if pending.len() == gpu::RING_SIZE {
            let slot = pending.pop_front().expect("ring is full");
            renderer.write(slot, out)?;
        }
        let slot = i as usize % gpu::RING_SIZE;
        let frame = first + i;
        let scene = sample_with(&film, frame, clean, def.stage)?;
        renderer
            .submit_layer(&scene, slot, layer)
            .map_err(|error| {
                if error.class() != Class::Scene {
                    return error;
                }
                let shot = film.beat(frame).map_or(0, |beat| beat.shot);
                Error::coded(
                    error.code(),
                    format!("{} frame {frame}, shot {shot}: {error}", def.name),
                )
                .at(SceneSpot { frame, shot })
            })?;
        pending.push_back(slot);
    }
    for slot in pending {
        renderer.write(slot, out)?;
    }
    out.flush()?;
    Ok(())
}

/// Entry point of `motion-guide native-frames FILM [FIRST COUNT PASS CLEAN]`.
pub fn run(args: &[String]) -> Result<()> {
    let Some((name, rest)) = args.split_first() else {
        return Err(Error::new("native-frames takes a film name"));
    };
    let def = films::find(name)
        .ok_or_else(|| Error::coded(Code::FilmUnknown, format!("No film is named {name}")))?;
    if rest.is_empty() {
        print!("{}", def.table());
        return Ok(());
    }
    let film = def.film()?;
    let [first, count, pass, clean] = rest else {
        return Err(Error::new(
            "native-frames takes FILM FIRST COUNT PASS CLEAN",
        ));
    };
    let number = |text: &String| {
        text.parse::<u32>()
            .map_err(|_| Error::new(format!("Not a whole number: {text}")))
    };
    let (first, count) = (number(first)?, number(count)?);
    let (layer, clean) = (number(pass)?, number(clean)?);
    if layer > 3 || clean > 1 || (layer != 0 && clean != 0) {
        return Err(Error::coded(Code::BadPass, "Check pass and clean flag"));
    }
    let total = film.total_frames();
    if first >= total || count < 1 || count > total - first {
        return Err(Error::coded(Code::BadRange, "Check frame range and pass"));
    }
    render(
        &def,
        first,
        count,
        layer,
        clean != 0,
        &mut io::stdout().lock(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use scene::LEAD;

    fn film() -> Film {
        films::starter().film().unwrap()
    }

    fn sample(film: &Film, frame: u32) -> Result<Scene> {
        super::sample(&films::starter(), film, frame)
    }

    // Intent: the native Starter keeps upstream's action: two 48-frame shots
    // at 24 fps, a 34 mm Wide lens then a 41 mm Track lens at frame 48.
    #[test]
    fn the_native_table_is_the_starter_table() {
        let film = film();
        assert_eq!((film.fps, film.total_frames()), (24, 96));
        assert_eq!(films::starter().table(), "24\n48\tWide\n48\tTrack\n");
    }

    // Intent: upstream tests raw sun height before normalizing lighting, for each beat switch.
    #[test]
    fn raw_sun_height_and_beat_control_shadow_eligibility() {
        let film = film();
        for (sun, enabled, expected) in [
            (scene::v(0.0, 0.00005, 0.0), true, 0.0),
            (scene::v(0.0, 0.00005, 0.0), false, 0.0),
            (scene::v(2.0, 0.00015, 0.0), true, 1.0),
            (scene::v(2.0, 0.00015, 0.0), false, 0.0),
            (scene::v(0.65, 0.83, 0.42), true, 1.0),
            (scene::v(0.65, 0.83, 0.42), false, 0.0),
        ] {
            let sampled = sample_with(&film, 0, false, |scene, beat| {
                scene.camera(scene::v(0.0, 1.0, 5.0), scene::v(0.0, 0.0, 0.0), 35.0);
                scene.sun = sun;
                beat.shadows = enabled;
            })
            .unwrap();
            let camera = sampled.camera_uniform().unwrap();
            assert_eq!(camera.sun[3], expected, "sun {sun:?}, shadows {enabled}");
            let unit = sun.unit();
            assert_eq!(
                camera.sun[..3],
                [unit.x as f32, unit.y as f32, unit.z as f32]
            );
        }
    }

    #[test]
    fn the_cut_at_frame_48_changes_lens_and_camera_position() {
        let film = film();
        let wide = sample(&film, 47).unwrap();
        let track = sample(&film, 48).unwrap();
        assert_eq!((wide.lens, track.lens), (34.0, 41.0));
        // Wide ends at x = -2.8 + 2; Track starts at ball x (-4.8 + 2.4 * 2) + 0.45.
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(near(wide.cam.x, -0.8) && near(wide.cam.y, 1.2) && near(wide.cam.z, 7.0));
        assert!(near(track.cam.x, 0.45) && near(track.cam.y, 0.46) && near(track.cam.z, 2.8));
    }

    #[test]
    fn frame_0_has_the_ground_25_posts_and_a_ball_left_of_the_posts_start() {
        let scene = sample(&film(), 0).unwrap();
        // 12 per box (ground and 25 posts) and 224 for the 16-segment ball.
        assert_eq!(scene.triangles.len(), 26 * 12 + 224);
        let ball: Vec<_> = scene.triangles.iter().filter(|t| t.group == LEAD).collect();
        assert_eq!(ball.len(), 224);
        let xs: Vec<f32> = ball.iter().flat_map(|t| [t.a[0], t.b[0], t.c[0]]).collect();
        let (low, high) = (
            xs.iter().copied().fold(f32::MAX, f32::min),
            xs.iter().copied().fold(f32::MIN, f32::max),
        );
        // Centre x is -4.8 and the radius 0.48.
        assert!(
            (low + 5.28).abs() < 0.01 && (high + 4.32).abs() < 0.01,
            "{low} {high}"
        );
    }

    #[test]
    fn a_frame_outside_the_film_is_an_error() {
        assert!(sample(&film(), 96).is_err());
    }
}
