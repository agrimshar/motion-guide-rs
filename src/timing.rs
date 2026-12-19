//! Whole-frame timing and selection. The native renderer samples its scene
//! with this `Beat`, which mirrors upstream's, so each frame is the same moment
//! as in the upstream film; Rust owns which frames are requested and how they
//! are described.

use crate::error::{Code, Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shot {
    /// One-based, as the CLI and the shot table present it.
    pub shot: u32,
    pub name: String,
    pub first: u32,
    pub frames: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Film {
    pub fps: u32,
    pub shots: Vec<Shot>,
}

/// Half-open range of global, zero-based frames: `first..end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRange {
    pub first: u32,
    pub end: u32,
}

impl FrameRange {
    pub fn frames(&self) -> u32 {
        self.end - self.first
    }

    pub fn last(&self) -> u32 {
        self.end - 1
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Beat {
    pub frame: u32,
    pub shot: u32,
    pub local: u32,
    pub length: u32,
    /// Global and local seconds are frame / fps.
    pub seconds: f64,
    pub local_seconds: f64,
    /// local / max(1, length - 1): 0 on a shot's first frame, 1 on its last.
    pub progress: f64,
    /// Whether the guide pass projects shadows onto the ground.
    pub shadows: bool,
}

/// What the caller asked for, before it is checked against a film.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Selection {
    pub shot: Option<i64>,
    pub start: Option<i64>,
    pub frames: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolved {
    pub range: FrameRange,
    pub shot: Option<u32>,
}

impl Film {
    /// Parse the helper's no-argument output: the frame rate, then one
    /// `length<TAB>name` line per shot.
    pub fn parse(table: &str) -> Result<Film> {
        let mut lines = table.lines();
        let fps: u32 = lines
            .next()
            .and_then(|line| line.trim().parse().ok())
            .filter(|fps| (1..=240).contains(fps))
            .ok_or_else(|| Error::new("Shot table does not start with a frame rate"))?;
        let mut shots = Vec::new();
        let mut first = 0u32;
        for (index, line) in lines.enumerate() {
            let (length, name) = line
                .split_once('\t')
                .ok_or_else(|| Error::new(format!("Shot table line {} has no tab", index + 2)))?;
            let frames: u32 = length
                .parse()
                .ok()
                .filter(|frames| *frames >= 1)
                .ok_or_else(|| Error::new(format!("Shot {} has no valid length", index + 1)))?;
            shots.push(Shot {
                shot: index as u32 + 1,
                name: name.to_string(),
                first,
                frames,
            });
            first = first
                .checked_add(frames)
                .ok_or_else(|| Error::new("Film is too long"))?;
        }
        if shots.is_empty() {
            return Err(Error::new("Shot table lists no shots"));
        }
        Ok(Film { fps, shots })
    }

    pub fn total_frames(&self) -> u32 {
        self.shots.last().map_or(0, |shot| shot.first + shot.frames)
    }

    pub fn beat(&self, frame: u32) -> Option<Beat> {
        let shot = self
            .shots
            .iter()
            .find(|shot| (shot.first..shot.first + shot.frames).contains(&frame))?;
        let local = frame - shot.first;
        let fps = f64::from(self.fps);
        Some(Beat {
            frame,
            shot: shot.shot,
            local,
            length: shot.frames,
            seconds: f64::from(frame) / fps,
            local_seconds: f64::from(local) / fps,
            progress: f64::from(local) / f64::from((shot.frames - 1).max(1)),
            shadows: true,
        })
    }

    pub fn resolve(&self, selection: Selection) -> Result<Resolved> {
        let total = i64::from(self.total_frames());
        if let Some(shot) = selection.shot {
            if selection.start.is_some() || selection.frames.is_some() {
                return Err(Error::coded(
                    Code::BadRange,
                    "Choose --shot or a frame range, not both",
                ));
            }
            let chosen = usize::try_from(shot)
                .ok()
                .and_then(|number| number.checked_sub(1))
                .and_then(|index| self.shots.get(index))
                .ok_or_else(|| {
                    Error::coded(
                        Code::BadRange,
                        format!(
                            "Shot {shot} is outside the film, which has {} shots",
                            self.shots.len()
                        ),
                    )
                })?;
            return Ok(Resolved {
                range: FrameRange {
                    first: chosen.first,
                    end: chosen.first + chosen.frames,
                },
                shot: Some(chosen.shot),
            });
        }
        let start = selection.start.unwrap_or(0);
        // Compare before subtracting: the inputs are any i64 the user typed.
        let count = selection.frames.unwrap_or(if (0..total).contains(&start) {
            total - start
        } else {
            0
        });
        if !(0..total).contains(&start) || count < 1 || count > total - start {
            return Err(Error::coded(
                Code::BadRange,
                format!(
                    "Frame range start {start}, count {count} is outside the film's {total} frames"
                ),
            ));
        }
        Ok(Resolved {
            range: FrameRange {
                first: start as u32,
                end: (start + count) as u32,
            },
            shot: None,
        })
    }

    /// File-name suffix that tells the selections apart.
    pub fn suffix(&self, resolved: &Resolved) -> String {
        match resolved.shot {
            Some(shot) => format!("-shot{shot:02}"),
            None if resolved.range.first == 0 && resolved.range.end == self.total_frames() => {
                String::new()
            }
            None => format!("-f{}-{}", resolved.range.first, resolved.range.last()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The pinned Starter film's own output: 24 fps, two 48-frame shots.
    const STARTER: &str = "24\n48\tWide\n48\tTrack\n";

    fn starter() -> Film {
        Film::parse(STARTER).unwrap()
    }

    #[test]
    fn starter_table_gives_cumulative_starts() {
        let film = starter();
        assert_eq!(film.fps, 24);
        assert_eq!(film.total_frames(), 96);
        let starts: Vec<_> = film
            .shots
            .iter()
            .map(|s| (s.shot, s.first, s.frames))
            .collect();
        assert_eq!(starts, [(1, 0, 48), (2, 48, 48)]);
        assert_eq!(film.shots[1].name, "Track");
    }

    #[test]
    fn beats_switch_shot_between_frames_47_and_48() {
        let film = starter();
        let last_wide = film.beat(47).unwrap();
        assert_eq!(
            (last_wide.shot, last_wide.local, last_wide.progress),
            (1, 47, 1.0)
        );
        let first_track = film.beat(48).unwrap();
        assert_eq!(
            (first_track.shot, first_track.local, first_track.progress),
            (2, 0, 0.0)
        );
        assert_eq!(first_track.seconds, 2.0);
        assert_eq!(first_track.local_seconds, 0.0);
        assert_eq!(film.beat(95).unwrap().local_seconds, 47.0 / 24.0);
        assert!(film.beat(96).is_none());
    }

    #[test]
    fn one_frame_shot_has_progress_zero_not_nan() {
        let film = Film::parse("24\n1\tStill\n3\tMove\n").unwrap();
        assert_eq!(film.beat(0).unwrap().progress, 0.0);
        assert_eq!(film.beat(2).unwrap().progress, 0.5);
    }

    #[test]
    fn malformed_tables_are_rejected() {
        for table in [
            "",
            "x\n",
            "0\n1\tA\n",
            "24\n",
            "24\n48 Wide\n",
            "24\n0\tA\n",
            "24\n-3\tA\n",
        ] {
            assert!(Film::parse(table).is_err(), "accepted {table:?}");
        }
    }

    fn pick(
        film: &Film,
        shot: Option<i64>,
        start: Option<i64>,
        frames: Option<i64>,
    ) -> Result<(u32, u32, String)> {
        let resolved = film.resolve(Selection {
            shot,
            start,
            frames,
        })?;
        Ok((
            resolved.range.first,
            resolved.range.end,
            film.suffix(&resolved),
        ))
    }

    #[test]
    fn selections_resolve_to_half_open_ranges() {
        let film = starter();
        let cases = [
            ((None, None, None), (0, 96, "")),
            ((Some(2), None, None), (48, 96, "-shot02")),
            ((Some(1), None, None), (0, 48, "-shot01")),
            ((None, Some(45), Some(5)), (45, 50, "-f45-49")),
            ((None, Some(90), None), (90, 96, "-f90-95")),
            ((None, None, Some(1)), (0, 1, "-f0-0")),
            ((None, Some(0), Some(96)), (0, 96, "")),
        ];
        for ((shot, start, frames), (first, end, suffix)) in cases {
            let got = pick(&film, shot, start, frames).unwrap();
            assert_eq!(
                got,
                (first, end, suffix.to_string()),
                "{shot:?} {start:?} {frames:?}"
            );
        }
    }

    #[test]
    fn invalid_or_ambiguous_selections_are_rejected() {
        let film = starter();
        let cases = [
            (Some(0), None, None),
            (Some(3), None, None),
            (Some(-1), None, None),
            (Some(1), Some(3), None),
            (Some(1), None, Some(2)),
            (None, Some(-1), None),
            (None, Some(96), None),
            (None, Some(95), Some(2)),
            (None, None, Some(0)),
            (None, None, Some(97)),
            (None, Some(0), Some(-4)),
            (Some(i64::MIN), None, None),
            (Some(i64::MAX), None, None),
            (None, Some(i64::MIN), None),
            (None, Some(i64::MAX), None),
            (None, None, Some(i64::MIN)),
            (None, None, Some(i64::MAX)),
            (None, Some(1), Some(i64::MAX)),
            (None, Some(i64::MIN), Some(i64::MAX)),
        ];
        for (shot, start, frames) in cases {
            assert!(
                pick(&film, shot, start, frames).is_err(),
                "accepted {shot:?} {start:?} {frames:?}"
            );
        }
    }
}
