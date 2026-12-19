//! `stills`: PNGs of the frames that show whether shots and cuts work, decoded
//! from an MP4 only after it has been verified against its export record.

use crate::{
    error::{Code, Error, Result},
    export::{self, Stage, tool_error},
    hash::sha256_file,
    helper::{HEIGHT, WIDTH},
    probe::Expected,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    ffi::CString,
    fs, io,
    os::unix::ffi::OsStrExt,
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

/// Why an export record's numbers cannot describe an MP4, or None. `stills`
/// subtracts and adds these numbers, so a record edited by hand must be refused
/// before any arithmetic or output.
fn inconsistency(record: &Record) -> Option<String> {
    let film = &record.film;
    if film.fps == 0 {
        return Some("the film has no frame rate".into());
    }
    let mut next = 0u32;
    for shot in &film.shots {
        if shot.first != next || shot.frames == 0 {
            return Some(format!(
                "shot {} does not start at frame {next} with at least one frame",
                shot.shot
            ));
        }
        let Some(after) = shot.first.checked_add(shot.frames) else {
            return Some(format!(
                "shot {} runs past the largest frame number",
                shot.shot
            ));
        };
        next = after;
    }
    if film.shots.is_empty() {
        return Some("the film has no shots".into());
    }
    let RangeRecord { first, end } = record.range;
    if first >= end || end > next {
        return Some(format!(
            "the frame range {first} to {end} is empty or outside the film's {next} frames"
        ));
    }
    None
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
    if let Some(why) = inconsistency(&record) {
        return Err(no_record(
            mp4,
            &format!("{} is not consistent: {why}", path.display()),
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
    export::install_signal_cleanup()?;
    // The staging folder is created exclusively and removed, with nothing
    // else, when this function ends or a signal arrives.
    let stage = Stage::create(parent)?;
    extract(mp4, stage.path(), &wanted)?;
    let mut written = Vec::new();
    for still in stills {
        let index = wanted
            .binary_search(&(still.frame - record.range.first))
            .expect("every planned frame was requested");
        let from = stage.path().join(format!("{:04}.png", index + 1));
        let to = stage.path().join(&still.name);
        fs::copy(&from, &to)?;
        written.push((still, folder.join(&to.file_name().expect("a file name"))));
    }
    for index in 0..wanted.len() {
        fs::remove_file(stage.path().join(format!("{:04}.png", index + 1)))?;
    }
    rename_new(stage.path(), &folder).map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => Error::coded(
            Code::OutputExists,
            format!("Refusing to overwrite {}", folder.display()),
        ),
        _ => Error::from(e),
    })?;
    Ok(Written {
        folder,
        stills: written,
    })
}

/// Rename `from` to `to`, failing with AlreadyExists when anything, even an
/// empty folder made a moment ago, is at `to`. A plain rename would replace an
/// empty folder.
fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    let as_c = |path: &Path| {
        CString::new(path.as_os_str().as_bytes())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "a path holds a NUL byte"))
    };
    let (from, to) = (as_c(from)?, as_c(to)?);
    // SAFETY: both pointers are valid NUL-terminated strings for the call.
    let status = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) };
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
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

    fn record(shots: &str, range: (u32, u32), fps: u32) -> Record {
        serde_json::from_str(&format!(
            r#"{{"schema":"{}","film":{{"fps":{fps},"shots":{shots}}},"range":{{"first":{},"end":{}}},"mp4":{{"sha256":"x"}}}}"#,
            export::SCHEMA, range.0, range.1
        ))
        .unwrap()
    }

    const TWO_SHOTS: &str =
        r#"[{"shot":1,"first":0,"frames":48},{"shot":2,"first":48,"frames":48}]"#;

    // Intent: an export record whose numbers cannot describe the film is
    // refused before any arithmetic or output.
    #[test]
    fn a_record_that_does_not_describe_a_film_is_refused() {
        assert_eq!(inconsistency(&record(TWO_SHOTS, (0, 96), 24)), None);
        assert_eq!(inconsistency(&record(TWO_SHOTS, (45, 50), 24)), None);
        let gap = r#"[{"shot":1,"first":0,"frames":48},{"shot":2,"first":49,"frames":48}]"#;
        let overlap = r#"[{"shot":1,"first":0,"frames":48},{"shot":2,"first":47,"frames":48}]"#;
        let late = r#"[{"shot":1,"first":1,"frames":48}]"#;
        let empty_shot = r#"[{"shot":1,"first":0,"frames":0}]"#;
        let overflow = r#"[{"shot":1,"first":0,"frames":4294967295},{"shot":2,"first":4294967295,"frames":2}]"#;
        for (name, bad) in [
            ("a gap", record(gap, (0, 96), 24)),
            ("an overlap", record(overlap, (0, 95), 24)),
            ("a late first shot", record(late, (1, 40), 24)),
            ("an empty shot", record(empty_shot, (0, 1), 24)),
            ("overflowing shots", record(overflow, (0, 5), 24)),
            ("no shots", record("[]", (0, 1), 24)),
            ("no frame rate", record(TWO_SHOTS, (0, 96), 0)),
            ("an inverted range", record(TWO_SHOTS, (50, 45), 24)),
            ("an empty range", record(TWO_SHOTS, (7, 7), 24)),
            ("a range past the film", record(TWO_SHOTS, (0, 97), 24)),
        ] {
            assert!(inconsistency(&bad).is_some(), "{name} was accepted");
        }
    }

    // Intent: nothing is written for a record that cannot be trusted, and the
    // MP4 and record are left as they were.
    #[test]
    fn an_inconsistent_record_writes_nothing_and_changes_nothing() {
        let dir = std::env::temp_dir().join(format!("mg-stills-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mp4 = dir.join("a.mp4");
        std::fs::write(&mp4, "not a video").unwrap();
        let shots = r#"[{"shot":1,"first":0,"frames":48},{"shot":2,"first":49,"frames":47}]"#;
        let text = format!(
            r#"{{"schema":"{}","film":{{"fps":24,"shots":{shots}}},"range":{{"first":0,"end":96}},"mp4":{{"sha256":"x"}}}}"#,
            export::SCHEMA
        );
        std::fs::write(dir.join("a.json"), &text).unwrap();
        let error = write(&mp4, Some(dir.join("out"))).err().expect("an error");
        let mut left: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        let record = std::fs::read_to_string(dir.join("a.json")).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(error.code(), Code::SidecarMissing);
        assert!(
            error
                .to_string()
                .contains("shot 2 does not start at frame 48"),
            "{error}"
        );
        assert_eq!(left, ["a.json", "a.mp4"]);
        assert_eq!(record, text);
    }

    // Intent: stills never replace a destination, even an empty folder made
    // after the early check.
    #[test]
    fn publishing_refuses_any_existing_destination_and_keeps_both_folders() {
        let dir = std::env::temp_dir().join(format!("mg-stills-rename-{}", std::process::id()));
        let (from, taken, free) = (dir.join("from"), dir.join("taken"), dir.join("free"));
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(&taken).unwrap();
        std::fs::write(from.join("a.png"), "x").unwrap();
        let refused = rename_new(&from, &taken).unwrap_err();
        let both = (from.join("a.png").exists(), taken.exists());
        rename_new(&from, &free).unwrap();
        let moved = free.join("a.png").exists() && !from.exists();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(refused.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(both, (true, true));
        assert!(moved);
    }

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
