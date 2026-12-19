//! `stills`: PNGs of the frames that show whether shots and cuts work, decoded
//! from an MP4 only after it has been verified against its export record.

use crate::{
    error::{Code, Error, Result},
    export::{self, tool_error},
    hash::sha256_file,
    helper::{HEIGHT, WIDTH},
    probe::Expected,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Deserialize)]
struct ShotRecord {
    shot: u32,
    first: u32,
    frames: u32,
}

#[derive(Deserialize)]
struct FilmRecord {
    fps: u32,
    shots: Vec<ShotRecord>,
}

#[derive(Deserialize)]
struct RangeRecord {
    first: u32,
    end: u32,
}

#[derive(Deserialize)]
struct Mp4Record {
    sha256: String,
}

/// The parts of an export record `stills` relies on.
#[derive(Deserialize)]
struct Record {
    schema: String,
    film: FilmRecord,
    range: RangeRecord,
    mp4: Mp4Record,
}

/// One PNG to write: its file name, and the film frame it shows.
#[derive(Debug, PartialEq, Eq)]
pub struct Still {
    pub name: String,
    pub frame: u32,
    pub shot: u32,
}

/// Which frames to show for the exported range `first..end`: the first, middle
/// and last frame of each shot that has frames in it, and both sides of each
/// cut that falls inside it. A shot cut short by the range shows its visible
/// part.
pub fn plan(shots: &[(u32, u32, u32)], first: u32, end: u32) -> Vec<Still> {
    let mut stills = Vec::new();
    for &(shot, start, frames) in shots {
        let (from, to) = (start.max(first), (start + frames).min(end));
        if from >= to {
            continue;
        }
        for (label, frame) in [
            ("first", from),
            ("middle", from + (to - from - 1) / 2),
            ("last", to - 1),
        ] {
            stills.push(Still {
                name: format!("shot-{shot:02}-{label}-f{frame:04}.png"),
                frame,
                shot,
            });
        }
    }
    for pair in shots.windows(2) {
        let (before, after) = (pair[0], pair[1]);
        let cut = after.1;
        if cut > first && cut < end {
            for (label, frame, shot) in [("before", cut - 1, before.0), ("after", cut, after.0)] {
                stills.push(Still {
                    name: format!("cut-{:02}-{label}-f{frame:04}.png", before.0),
                    frame,
                    shot,
                });
            }
        }
    }
    stills
}

fn no_record(mp4: &Path, why: &str) -> Error {
    Error::coded(
        Code::SidecarMissing,
        format!("Cannot check {}: {why}", mp4.display()),
    )
}

fn read_record(mp4: &Path) -> Result<Record> {
    let path = mp4.with_extension("json");
    let text = fs::read_to_string(&path)
        .map_err(|_| no_record(mp4, &format!("{} is missing", path.display())))?;
    let record: Record = serde_json::from_str(&text).map_err(|e| {
        no_record(
            mp4,
            &format!("{} is not an export record: {e}", path.display()),
        )
    })?;
    if record.schema != export::SCHEMA {
        return Err(no_record(
            mp4,
            &format!(
                "{} has schema {}, not {}",
                path.display(),
                record.schema,
                export::SCHEMA
            ),
        ));
    }
    Ok(record)
}

/// The folder `stills` writes to when none is given: `FILE-stills`, or the
/// next free `FILE-stills-takeN`.
fn default_folder(mp4: &Path) -> PathBuf {
    let stem = mp4.with_extension("");
    let base = |suffix: String| {
        let mut name = stem.clone().into_os_string();
        name.push(suffix);
        PathBuf::from(name)
    };
    (1..)
        .map(|take| {
            base(if take == 1 {
                "-stills".to_string()
            } else {
                format!("-stills-take{take}")
            })
        })
        .find(|folder| folder.symlink_metadata().is_err())
        .expect("an unbounded range has a free folder")
}

pub struct Written {
    pub folder: PathBuf,
    pub stills: Vec<(Still, PathBuf)>,
}

/// Verify `mp4` against its record, then write the stills of `plan` to
/// `folder` (or the default one). Nothing is left behind on failure.
pub fn write(mp4: &Path, folder: Option<PathBuf>) -> Result<Written> {
    let record = read_record(mp4)?;
    let actual =
        sha256_file(mp4).map_err(|e| e.context(&format!("Cannot read {}", mp4.display())))?;
    if actual != record.mp4.sha256 {
        return Err(Error::coded(
            Code::VerifyFailed,
            format!(
                "{} is not the file its record describes: its SHA-256 is {actual}, the record says {}",
                mp4.display(),
                record.mp4.sha256
            ),
        )
        .hint("Use the MP4 exactly as `motion-guide render` wrote it, or render again."));
    }
    let frames = record.range.end - record.range.first;
    export::verify_file(
        mp4,
        Expected {
            width: WIDTH,
            height: HEIGHT,
            fps: record.film.fps,
            frames,
        },
    )?;

    let folder = match folder {
        Some(folder) if folder.symlink_metadata().is_ok() => {
            return Err(Error::coded(
                Code::OutputExists,
                format!("Refusing to overwrite {}", folder.display()),
            ));
        }
        Some(folder) => folder,
        None => default_folder(mp4),
    };
    let shots: Vec<(u32, u32, u32)> = record
        .film
        .shots
        .iter()
        .map(|s| (s.shot, s.first, s.frames))
        .collect();
    let stills = plan(&shots, record.range.first, record.range.end);

    // Frames in the MP4 are numbered from the start of the exported range.
    let mut wanted: Vec<u32> = stills
        .iter()
        .map(|s| s.frame - record.range.first)
        .collect();
    wanted.sort_unstable();
    wanted.dedup();
    let parent = folder
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let staging = parent.join(format!(".motion-guide-stills-{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir(&staging)?;
    let outcome = extract(mp4, &staging, &wanted).and_then(|()| {
        let mut written = Vec::new();
        for still in stills {
            let index = wanted
                .binary_search(&(still.frame - record.range.first))
                .expect("every planned frame was requested");
            let from = staging.join(format!("{:04}.png", index + 1));
            let to = staging.join(&still.name);
            fs::copy(&from, &to)?;
            written.push((still, folder.join(to.file_name().expect("a file name"))));
        }
        for index in 0..wanted.len() {
            fs::remove_file(staging.join(format!("{:04}.png", index + 1)))?;
        }
        fs::rename(&staging, &folder)?;
        Ok(written)
    });
    if outcome.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    Ok(Written {
        folder,
        stills: outcome?,
    })
}

/// Decode exactly the frames `wanted` (zero-based positions in the MP4) into
/// numbered PNGs in `into`, in order.
///
/// The conversion names BT.709 because FFmpeg's default for yuv to RGB is
/// BT.601, which shifts every colour of an export that is tagged BT.709.
fn extract(mp4: &Path, into: &Path, wanted: &[u32]) -> Result<()> {
    let select = wanted
        .iter()
        .map(|n| format!("eq(n\\,{n})"))
        .collect::<Vec<_>>()
        .join("+");
    let output = Command::new("ffmpeg")
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(mp4)
        .arg("-vf")
        .arg(format!(
            "select={select},scale=in_color_matrix=bt709:out_color_matrix=bt709:flags=accurate_rnd+full_chroma_int,format=rgb24"
        ))
        .args(["-fps_mode", "passthrough"])
        .arg(into.join("%04d.png"))
        .output()
        .map_err(|e| tool_error("ffmpeg", &e))?;
    let written = fs::read_dir(into)?.count();
    if !output.status.success() || written != wanted.len() {
        return Err(Error::coded(
            Code::EncoderFailed,
            format!(
                "ffmpeg wrote {written} of {} stills ({}). {}",
                wanted.len(),
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }
    Ok(())
}

impl Written {
    pub fn to_json(&self, mp4: &Path) -> Value {
        json!({
            "schema": "motion-guide.stills.v1",
            "source": mp4.display().to_string(),
            "folder": self.folder.display().to_string(),
            "stills": self.stills.iter().map(|(still, path)| json!({
                "file": path.display().to_string(),
                "frame": still.frame,
                "shot": still.shot,
            })).collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STARTER: [(u32, u32, u32); 2] = [(1, 0, 48), (2, 48, 48)];

    fn named(stills: &[Still]) -> Vec<(&str, u32)> {
        stills.iter().map(|s| (s.name.as_str(), s.frame)).collect()
    }

    // Intent: the approved plan's list of frames: the first, middle and last
    // of each shot, and both sides of each cut.
    #[test]
    fn the_whole_starter_film_shows_three_frames_per_shot_and_both_sides_of_the_cut() {
        assert_eq!(
            named(&plan(&STARTER, 0, 96)),
            [
                ("shot-01-first-f0000.png", 0),
                ("shot-01-middle-f0023.png", 23),
                ("shot-01-last-f0047.png", 47),
                ("shot-02-first-f0048.png", 48),
                ("shot-02-middle-f0071.png", 71),
                ("shot-02-last-f0095.png", 95),
                ("cut-01-before-f0047.png", 47),
                ("cut-01-after-f0048.png", 48),
            ]
        );
    }

    // Intent: a short export across the cut shows only the frames it holds.
    #[test]
    fn a_range_shows_only_what_it_contains() {
        let stills = plan(&STARTER, 45, 50);
        assert_eq!(
            named(&stills),
            [
                ("shot-01-first-f0045.png", 45),
                ("shot-01-middle-f0046.png", 46),
                ("shot-01-last-f0047.png", 47),
                ("shot-02-first-f0048.png", 48),
                ("shot-02-middle-f0048.png", 48),
                ("shot-02-last-f0049.png", 49),
                ("cut-01-before-f0047.png", 47),
                ("cut-01-after-f0048.png", 48),
            ]
        );
        // One shot alone has no cut to show.
        assert!(
            plan(&STARTER, 48, 96)
                .iter()
                .all(|s| !s.name.starts_with("cut"))
        );
        // A range that ends at the cut does not hold its far side.
        assert!(
            plan(&STARTER, 0, 48)
                .iter()
                .all(|s| !s.name.starts_with("cut"))
        );
    }
}
