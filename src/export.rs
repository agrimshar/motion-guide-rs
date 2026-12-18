//! Render a frame range through the helper, encode it with FFmpeg, verify the
//! file with ffprobe and publish the MP4 with its JSON sidecar.
//!
//! Output is staged in a hidden folder beside the destination and moved into
//! place only after verification, so a failed or interrupted export leaves
//! neither file behind and an existing file is never replaced.

use crate::{
    error::{Error, Result},
    hash::sha256_file,
    helper::{HEIGHT, Helper, Pass, WIDTH},
    probe::{self, Expected},
    timing::{Beat, Film, Resolved, Shot},
    vendor,
};
use serde::Serialize;
use std::{
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::Mutex,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const SCHEMA: &str = "motion-guide.export.v1";
const CRF: u32 = 14;
const PRESET: &str = "fast";
const LOG_TAIL: usize = 2000;

/// Everything a signal handler must undo. Children are owned here, not by
/// PID, so a handler can never signal a reaped process or miss one that was
/// spawned a moment earlier: spawning, registering and publishing all hold the
/// lock, which makes a signal wait for them.
struct Active {
    stage: Option<PathBuf>,
    /// The renderer, then the encoder.
    children: Vec<Child>,
}

static ACTIVE: Mutex<Active> = Mutex::new(Active {
    stage: None,
    children: Vec::new(),
});

fn active() -> std::sync::MutexGuard<'static, Active> {
    ACTIVE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn reap_children(active: &mut Active) {
    for child in active.children.drain(..).rev() {
        let mut child = child;
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Stop the renderer and encoder, delete the staging folder and exit. Run on
/// SIGINT and SIGTERM, when no destructor will. Publication holds the lock, so
/// a signal during it waits: the MP4 and sidecar then both exist or neither.
pub fn abandon_on_signal() -> ! {
    let mut active = active();
    reap_children(&mut active);
    if let Some(stage) = active.stage.take() {
        let _ = fs::remove_dir_all(stage);
    }
    std::process::exit(130)
}

pub fn install_signal_cleanup() -> Result<()> {
    ctrlc::set_handler(|| abandon_on_signal()).map_err(|e| Error::new(e.to_string()))
}

struct Stage(PathBuf);

impl Stage {
    fn create(beside: &Path) -> Result<Stage> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = beside.join(format!(
            ".motion-guide-stage-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir(&dir)?;
        active().stage = Some(dir.clone());
        Ok(Stage(dir))
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let mut active = active();
        reap_children(&mut active);
        active.stage = None;
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub struct Request<'a> {
    pub film: &'a Film,
    pub resolved: Resolved,
    pub pass: Pass,
    /// The MP4 path; the sidecar is the same path ending in .json.
    pub destination: &'a Path,
}

#[derive(Serialize)]
struct ShotRow {
    shot: u32,
    name: String,
    first: u32,
    frames: u32,
    seconds: f64,
}

#[derive(Serialize)]
struct Moment {
    frame: u32,
    shot: u32,
    local: u32,
    seconds: f64,
    local_seconds: f64,
    progress: f64,
}

impl From<Beat> for Moment {
    fn from(beat: Beat) -> Self {
        let round = |value: f64| (value * 1e5).round() / 1e5;
        Moment {
            frame: beat.frame,
            shot: beat.shot,
            local: beat.local,
            seconds: round(beat.seconds),
            local_seconds: round(beat.local_seconds),
            progress: round(beat.progress),
        }
    }
}

#[derive(Serialize)]
struct RangeInfo {
    /// First frame, and the frame after the last: a half-open range.
    first: u32,
    end: u32,
    frames: u32,
    shot: Option<u32>,
    pass: &'static str,
    first_moment: Moment,
    last_moment: Moment,
}

#[derive(Serialize)]
struct Upstream {
    repository: &'static str,
    commit: &'static str,
    license: &'static str,
}

#[derive(Serialize)]
struct EncoderInfo {
    codec: &'static str,
    crf: u32,
    preset: &'static str,
    ffmpeg: String,
}

#[derive(Serialize)]
struct FilmInfo {
    name: &'static str,
    fps: u32,
    frames: u32,
    shots: Vec<ShotRow>,
}

#[derive(Serialize)]
struct Mp4Info {
    file: String,
    bytes: u64,
    sha256: String,
}

#[derive(Serialize)]
pub struct Sidecar {
    schema: &'static str,
    upstream: Upstream,
    renderer: serde_json::Value,
    adapter: String,
    film: FilmInfo,
    range: RangeInfo,
    encoder: EncoderInfo,
    video: probe::Stream,
    mp4: Mp4Info,
    export_seconds: f64,
}

fn seconds(frame: u32, fps: u32) -> f64 {
    (f64::from(frame) / f64::from(fps) * 1e5).round() / 1e5
}

fn shot_row(shot: &Shot, fps: u32) -> ShotRow {
    ShotRow {
        shot: shot.shot,
        name: shot.name.clone(),
        first: shot.first,
        frames: shot.frames,
        seconds: seconds(shot.first, fps),
    }
}

fn sidecar_path(mp4: &Path) -> PathBuf {
    mp4.with_extension("json")
}

fn occupied(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn tail(path: &Path) -> String {
    let text = fs::read_to_string(path).unwrap_or_default();
    let text = text.trim();
    let start = text.len().saturating_sub(LOG_TAIL);
    text[text.ceil_char_boundary(start)..].to_string()
}

pub fn ffmpeg_arguments(fps: u32, out: &Path) -> Vec<String> {
    let mut args: Vec<String> = [
        "-v",
        "error",
        "-nostdin",
        "-y",
        "-f",
        "rawvideo",
        "-framerate",
    ]
    .map(String::from)
    .to_vec();
    args.push(fps.to_string());
    args.extend(["-pixel_format", "rgb24", "-video_size"].map(String::from));
    args.push(format!("{WIDTH}x{HEIGHT}"));
    args.extend(
        [
            "-i",
            "pipe:0",
            "-vf",
            "scale=out_color_matrix=bt709:flags=lanczos,format=yuv420p",
            "-an",
            "-c:v",
            "libx264",
            "-preset",
            PRESET,
            "-threads",
            "8",
            "-crf",
        ]
        .map(String::from),
    );
    args.push(CRF.to_string());
    args.extend(
        [
            "-color_primaries",
            "bt709",
            "-colorspace",
            "bt709",
            "-color_trc",
            "bt709",
            "-movflags",
            "+faststart",
            // The default 1 kHz movie clock rounds a clip such as five frames
            // at 24 fps (208.33 ms); a clock of fps * 1000 keeps it exact.
            "-movie_timescale",
        ]
        .map(String::from),
    );
    args.push((fps * 1000).to_string());
    args.push(out.display().to_string());
    args
}

pub fn tool_version(tool: &str) -> Result<String> {
    let output = Command::new(tool)
        .arg("-version")
        .output()
        .map_err(|e| Error::new(format!("Cannot run {tool}: {e}")))?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .map(str::to_string)
        .filter(|_| output.status.success())
        .ok_or_else(|| Error::new(format!("{tool} -version failed")))
}

fn spawn_pair(helper: &Helper, request: &Request, stage: &Path, out: &Path) -> Result<()> {
    let range = request.resolved.range;
    let (layer, clean) = request.pass.arguments();
    // Open both logs before spawning, so no failure can strand a child.
    let renderer_log = File::create(stage.join("renderer.log"))?;
    let encoder_log = File::create(stage.join("ffmpeg.log"))?;
    let mut active = active();
    let mut renderer = Command::new(&helper.exe)
        .args([range.first, range.frames(), layer, u32::from(clean)].map(|n| n.to_string()))
        .current_dir(&helper.cwd)
        .stdout(Stdio::piped())
        .stderr(renderer_log)
        .spawn()
        .map_err(|e| Error::new(format!("Cannot run helper {}: {e}", helper.exe.display())))?;
    let pipe = renderer.stdout.take().expect("renderer stdout is piped");
    // The Command is a temporary, so the encoder holds the only read end and
    // the renderer sees a closed pipe if the encoder dies.
    let encoder = Command::new("ffmpeg")
        .args(ffmpeg_arguments(request.film.fps, out))
        .stdin(Stdio::from(pipe))
        .stdout(Stdio::null())
        .stderr(encoder_log)
        .spawn();
    match encoder {
        Ok(encoder) => {
            active.children.extend([renderer, encoder]);
            Ok(())
        }
        Err(e) => {
            let _ = renderer.kill();
            let _ = renderer.wait();
            Err(Error::new(format!("Cannot run ffmpeg: {e}")))
        }
    }
}

fn wait_child(index: usize) -> Result<ExitStatus> {
    loop {
        if let Some(status) = active().children[index].try_wait()? {
            return Ok(status);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Wait for the encoder, then the renderer. A failed encoder reads nothing
/// more, so the renderer is stopped rather than waited for.
fn wait_pair() -> Result<(ExitStatus, ExitStatus)> {
    let encoded = wait_child(1)?;
    if !encoded.success() {
        let _ = active().children[0].kill();
    }
    Ok((wait_child(0)?, encoded))
}

fn probe_file(path: &Path, expected: Expected) -> Result<probe::Stream> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-count_frames",
            "-of",
            "json",
            "-show_entries",
            probe::SHOW_ENTRIES,
        ])
        .arg(path)
        .output()
        .map_err(|e| Error::new(format!("Cannot run ffprobe: {e}")))?;
    if !output.status.success() {
        return Err(Error::new(format!(
            "ffprobe could not read the export: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    probe::verify(
        &probe::parse(&String::from_utf8_lossy(&output.stdout))?,
        expected,
    )
}

fn link_new(staged: &Path, destination: &Path) -> Result<()> {
    fs::hard_link(staged, destination).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => {
            Error::new(format!("Refusing to overwrite {}", destination.display()))
        }
        _ => Error::from(e).context(&format!("Cannot write {}", destination.display())),
    })
}

pub fn export(helper: &Helper, request: &Request) -> Result<Sidecar> {
    let destination = request.destination;
    let json_path = sidecar_path(destination);
    if destination
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_lowercase)
        .as_deref()
        != Some("mp4")
    {
        return Err(Error::new("Output must be an MP4"));
    }
    for path in [destination, json_path.as_path()] {
        if occupied(path) {
            return Err(Error::new(format!(
                "Refusing to overwrite {}",
                path.display()
            )));
        }
    }
    let folder = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(folder)?;

    let film = request.film;
    let range = request.resolved.range;
    let stage = Stage::create(folder)?;
    let staged_mp4 = stage.0.join("output.mp4");
    let started = Instant::now();
    spawn_pair(helper, request, &stage.0, &staged_mp4)?;
    let (rendered, encoded) = wait_pair()?;
    let seconds_taken = started.elapsed().as_secs_f64();

    let renderer_log = tail(&stage.0.join("renderer.log"));
    // The encoder is named first: when it dies, its pipe closes and the
    // renderer fails as a consequence, whereas a renderer that fails alone
    // just ends the encoder's input cleanly.
    if !encoded.success() {
        return Err(Error::new(format!(
            "Encoder failed ({encoded}). {}",
            tail(&stage.0.join("ffmpeg.log"))
        )));
    }
    if !rendered.success() {
        return Err(Error::new(format!(
            "Renderer failed ({rendered}). {renderer_log}"
        )));
    }

    let video = probe_file(
        &staged_mp4,
        Expected {
            width: WIDTH,
            height: HEIGHT,
            fps: film.fps,
            frames: range.frames(),
        },
    )?;
    let moment = |frame| {
        film.beat(frame)
            .map(Moment::from)
            .expect("range was resolved against this film")
    };
    let sidecar = Sidecar {
        schema: SCHEMA,
        upstream: Upstream {
            repository: vendor::UPSTREAM_REPOSITORY,
            commit: vendor::UPSTREAM_COMMIT,
            license: vendor::UPSTREAM_LICENSE,
        },
        renderer: helper.provenance.clone(),
        adapter: renderer_log
            .lines()
            .find_map(|line| line.strip_prefix("Hardware adapter: "))
            .unwrap_or_default()
            .to_string(),
        film: FilmInfo {
            name: crate::helper::FILM,
            fps: film.fps,
            frames: film.total_frames(),
            shots: film
                .shots
                .iter()
                .map(|shot| shot_row(shot, film.fps))
                .collect(),
        },
        range: RangeInfo {
            first: range.first,
            end: range.end,
            frames: range.frames(),
            shot: request.resolved.shot,
            pass: request.pass.name(),
            first_moment: moment(range.first),
            last_moment: moment(range.last()),
        },
        encoder: EncoderInfo {
            codec: "libx264",
            crf: CRF,
            preset: PRESET,
            ffmpeg: tool_version("ffmpeg")?,
        },
        video,
        mp4: Mp4Info {
            file: destination
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            bytes: fs::metadata(&staged_mp4)?.len(),
            sha256: sha256_file(&staged_mp4)?,
        },
        export_seconds: (seconds_taken * 1e4).round() / 1e4,
    };
    let staged_json = stage.0.join("output.json");
    fs::write(&staged_json, serde_json::to_string_pretty(&sidecar)? + "\n")?;

    publish(&staged_mp4, &staged_json, destination, &json_path)?;
    Ok(sidecar)
}

/// Link the MP4 and its sidecar into place, or neither. The lock is held so a
/// signal cannot land between the two links.
fn publish(staged_mp4: &Path, staged_json: &Path, mp4: &Path, json: &Path) -> Result<()> {
    let _publishing = active();
    link_new(staged_mp4, mp4)?;
    link_new(staged_json, json).inspect_err(|_| {
        let _ = fs::remove_file(mp4);
    })
}

impl Sidecar {
    pub fn summary(&self, destination: &Path) -> String {
        format!(
            "{} | {} frames | {:.3} s from launch to MP4 | {}",
            self.adapter,
            self.range.frames,
            self.export_seconds,
            destination.display()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helper::FRAME_BYTES;

    #[test]
    fn five_frames_at_24_fps_use_an_exact_movie_clock() {
        let args = ffmpeg_arguments(24, Path::new("out.mp4"));
        let at = args.iter().position(|a| a == "-movie_timescale").unwrap();
        assert_eq!(args[at + 1], "24000");
        assert_eq!(args.last().unwrap(), "out.mp4");
        assert!(args.windows(2).any(|w| w == ["-pixel_format", "rgb24"]));
        assert!(args.windows(2).any(|w| w == ["-video_size", "1920x1080"]));
        assert!(args.windows(2).any(|w| w == ["-colorspace", "bt709"]));
    }

    #[test]
    fn frame_size_is_packed_rgb24_at_1080p() {
        assert_eq!(FRAME_BYTES, 6_220_800);
    }
}
