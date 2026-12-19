//! Render a frame range through the helper, encode it with FFmpeg, verify the
//! file with ffprobe and publish the MP4 with its JSON sidecar.
//!
//! Output is staged in a hidden folder beside the destination and linked into
//! place only after verification, so a failed export, or one interrupted
//! before publication, leaves neither file behind and an existing file is
//! never replaced. A signal that arrives during publication waits for it:
//! both files then exist and are kept, or the first link is rolled back.

use crate::{
    error::{Code, Error, Result},
    hash::sha256_file,
    helper::{self, HEIGHT, Helper, Pass, WIDTH},
    probe::{self, Expected},
    timing::{Beat, Film, Resolved, Selection, Shot},
    upstream,
};
use serde::Serialize;
use std::{
    fs::{self, File},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{Mutex, OnceLock},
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

/// Install the handler once per process; later calls report the first result.
pub fn install_signal_cleanup() -> Result<()> {
    static INSTALLED: OnceLock<std::result::Result<(), String>> = OnceLock::new();
    INSTALLED
        .get_or_init(|| ctrlc::set_handler(|| abandon_on_signal()).map_err(|e| e.to_string()))
        .clone()
        .map_err(Error::new)
}

/// The signal registry is process-wide; every test that touches it, here or
/// in `doctor`, holds this guard so none drains another's children or stage.
#[cfg(test)]
pub(crate) fn serial() -> std::sync::MutexGuard<'static, ()> {
    static SERIAL: Mutex<()> = Mutex::new(());
    SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A new, empty folder for a test, named for this process and the moment and
/// made with `create_dir`, so it can never be one that already held files.
#[cfg(test)]
pub(crate) fn test_root(label: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!(
        "mg-{label}-{}-{nanos}-{}",
        std::process::id(),
        COUNT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).expect("a new folder");
    dir
}

/// Run `command` to completion with its child registered for the signal
/// handler, so an interrupt stops it before its scratch folder is removed.
/// `input` is written to its stdin; stdout is discarded. Returns the exit
/// status and stderr.
pub fn run_tracked(mut command: Command, input: &[u8]) -> std::io::Result<(ExitStatus, String)> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let (mut stdin, mut stderr) = {
        let mut active = active();
        let mut child = command.spawn()?;
        let streams = (
            child.stdin.take().expect("stdin is piped"),
            child.stderr.take().expect("stderr is piped"),
        );
        active.children.push(child);
        streams
    };
    // Reading while writing keeps a chatty encoder from filling its pipe.
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = std::io::Read::read_to_string(&mut stderr, &mut text);
        text
    });
    // A failed write means the child stopped; its own log says why.
    let _ = stdin.write_all(input);
    drop(stdin);
    let status = loop {
        let mut active = active();
        let Some(child) = active.children.first_mut() else {
            break None;
        };
        if let Some(status) = child.try_wait()? {
            active.children.clear();
            break Some(status);
        }
        drop(active);
        std::thread::sleep(Duration::from_millis(5));
    };
    let log = reader.join().unwrap_or_default();
    match status {
        Some(status) => Ok((status, log)),
        None => Err(std::io::Error::other("the child was stopped")),
    }
}

pub struct Stage(PathBuf);

impl Stage {
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// A new private folder beside `beside`. Creation fails if the name is
    /// taken, so a folder this program did not make is never reused or removed.
    pub fn create(beside: &Path) -> Result<Stage> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = beside.join(format!(
            ".motion-guide-stage-{}-{nanos}",
            std::process::id()
        ));
        // The signal handler takes this lock, so it can never run between
        // creating the folder and registering it for deletion.
        let mut active = active();
        fs::create_dir(&dir)?;
        active.stage = Some(dir.clone());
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
    pub name: &'a str,
    pub film: &'a Film,
    pub resolved: Resolved,
    pub pass: Pass,
    /// The MP4 path; the sidecar is the same path ending in .json.
    pub destination: &'a Path,
    /// Set for a default name: the take-less path `destination` was chosen
    /// from. If another render takes that name while this one runs, publication
    /// moves to the next free take instead of repeating the export.
    pub retake: Option<&'a Path>,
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
    name: String,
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
            "scale=out_color_matrix=bt709:flags=lanczos,format=yuv420p,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709",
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

fn missing_code(tool: &str) -> Code {
    if tool == "ffprobe" {
        Code::FfprobeMissing
    } else {
        Code::FfmpegMissing
    }
}

/// A tool that cannot be started: absent from PATH is a setup problem with a
/// known fix; anything else is reported as the system said it.
pub fn tool_error(tool: &str, error: &std::io::Error) -> Error {
    if error.kind() == ErrorKind::NotFound {
        Error::coded(missing_code(tool), format!("{tool} was not found on PATH"))
    } else {
        Error::coded(missing_code(tool), format!("Cannot run {tool}: {error}"))
    }
}

pub fn tool_version(tool: &str) -> Result<String> {
    let output = Command::new(tool)
        .arg("-version")
        .output()
        .map_err(|e| tool_error(tool, &e))?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .map(str::to_string)
        .filter(|_| output.status.success())
        .ok_or_else(|| Error::coded(missing_code(tool), format!("{tool} -version failed")))
}

fn spawn_pair(
    helper: &Helper,
    request: &Request,
    stage: &Path,
    out: &Path,
    ffmpeg: &str,
) -> Result<()> {
    let range = request.resolved.range;
    let (layer, clean) = request.pass.arguments();
    // The lock comes first: a signal handler holding it is already deleting
    // the stage, and a file created meanwhile would survive that deletion.
    let mut active = active();
    // Open both logs before spawning, so no failure can strand a child.
    let renderer_log = create_in_stage(&stage.join("renderer.log"))?;
    let encoder_log = create_in_stage(&stage.join("ffmpeg.log"))?;
    let mut renderer = Command::new(&helper.exe)
        .args(&helper.prefix)
        .args([range.first, range.frames(), layer, u32::from(clean)].map(|n| n.to_string()))
        .current_dir(&helper.cwd)
        .stdout(Stdio::piped())
        .stderr(renderer_log)
        .spawn()
        .map_err(|e| Error::new(format!("Cannot run helper {}: {e}", helper.exe.display())))?;
    let pipe = renderer.stdout.take().expect("renderer stdout is piped");
    // The Command is a temporary, so the encoder holds the only read end and
    // the renderer sees a closed pipe if the encoder dies.
    let encoder = Command::new(ffmpeg)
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
            Err(tool_error(ffmpeg, &e))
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

/// Decode the whole file with ffprobe and check it against `expected`.
pub fn verify_file(path: &Path, expected: Expected) -> Result<probe::Stream> {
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
        .map_err(|e| tool_error("ffprobe", &e))?;
    if !output.status.success() {
        return Err(Error::coded(
            Code::VerifyFailed,
            format!(
                "ffprobe could not read the export: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }
    probe::verify(
        &probe::parse(&String::from_utf8_lossy(&output.stdout))?,
        expected,
    )
}

fn link_new(staged: &Path, destination: &Path) -> Result<()> {
    fs::hard_link(staged, destination).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => Error::coded(
            Code::OutputExists,
            format!("Refusing to overwrite {}", destination.display()),
        ),
        _ if lacks_hard_links(&e) => Error::coded(
            Code::HardLinksUnsupported,
            format!(
                "Cannot write {} (the destination folder must support hard links; use an APFS or HFS+ volume): {e}",
                destination.display()
            ),
        ),
        _ => Error::from(e).context(&format!("Cannot write {}", destination.display())),
    })
}

/// Errors a volume without hard links returns (exFAT, FAT, some network
/// shares); a missing folder or a denied write says nothing about links.
fn lacks_hard_links(error: &std::io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::EPERM | libc::ENOTSUP | libc::EXDEV | libc::EMLINK)
    )
}

/// A finished export: where it landed and what was recorded about it.
pub struct Rendered {
    pub destination: PathBuf,
    pub sidecar: Sidecar,
}

/// The first of `BASE.mp4`, `BASE-take2.mp4`, `BASE-take3.mp4`, ... for which
/// neither the MP4 nor its sidecar exists, so a repeated render keeps every
/// earlier take.
pub fn free_take(base: &Path, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let stem = base.with_extension("");
    let name = |take: u32| -> PathBuf {
        let mut text = stem.clone().into_os_string();
        if take == 1 {
            text.push(".mp4");
        } else {
            text.push(format!("-take{take}.mp4"));
        }
        PathBuf::from(text)
    };
    (1..)
        .map(name)
        .find(|mp4| !taken(mp4) && !taken(&sidecar_path(mp4)))
        .expect("an unbounded range has a free take")
}

/// The `render` command: resolve the selection against the helper's film,
/// export it, and return what was written. The helper is a parameter so tests
/// can run this whole path with a stand-in renderer; the shipped binary always
/// passes the native one. Without `out`, the name is the next free take.
pub fn render_command(
    helper: &Helper,
    name: &str,
    selection: Selection,
    pass: Pass,
    out: Option<PathBuf>,
) -> Result<Rendered> {
    install_signal_cleanup()?;
    let film = helper::film(helper)?;
    let resolved = film.resolve(selection)?;
    let default_base = PathBuf::from(format!(
        "renders/{name}/{name}-{}{}.mp4",
        pass.name(),
        film.suffix(&resolved)
    ));
    let (chosen, retake) = match out {
        Some(out) => (out, None),
        None => (
            free_take(&default_base, occupied),
            Some(default_base.as_path()),
        ),
    };
    export(
        helper,
        &Request {
            name,
            film: &film,
            resolved,
            pass,
            destination: &chosen,
            retake,
        },
    )
}

pub fn export(helper: &Helper, request: &Request) -> Result<Rendered> {
    let destination = request.destination;
    let json_path = sidecar_path(destination);
    if destination
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_lowercase)
        .as_deref()
        != Some("mp4")
    {
        return Err(
            Error::coded(Code::UnexpectedArgument, "Output must be an MP4")
                .hint("End the --out file name with .mp4."),
        );
    }
    // A default name can be taken between choosing it and here, as it can
    // during the render, so it moves on to the next take; an explicit one
    // is refused.
    let taken = [destination, json_path.as_path()]
        .into_iter()
        .find(|path| occupied(path));
    let chosen = match (taken, request.retake) {
        (None, _) => destination.to_path_buf(),
        (Some(_), Some(base)) => free_take(base, occupied),
        (Some(path), None) => {
            return Err(Error::coded(
                Code::OutputExists,
                format!("Refusing to overwrite {}", path.display()),
            ));
        }
    };
    let destination = chosen.as_path();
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
    spawn_pair(helper, request, &stage.0, &staged_mp4, "ffmpeg")?;
    let (rendered, encoded) = wait_pair()?;
    let seconds_taken = started.elapsed().as_secs_f64();

    let renderer_log = tail(&stage.0.join("renderer.log"));
    // A renderer of this crate ends its log with its own error as JSON, which
    // keeps the code, frame and shot across the process boundary.
    let reported = if rendered.success() {
        None
    } else {
        fs::read_to_string(stage.0.join("renderer.log"))
            .ok()
            .and_then(|log| log.lines().rev().find_map(Error::from_json))
    };
    // A renderer that names its own cause, such as a scene or Metal failure,
    // comes first even when the encoder also failed for lack of frames. Any
    // other renderer failure is read as the result of an encoder that died:
    // its pipe closed and the renderer's write failed.
    if let Some(error) = reported
        .clone()
        .filter(|error| error.code() != Code::RenderFailed)
    {
        return Err(error);
    }
    if !encoded.success() {
        return Err(Error::coded(
            Code::EncoderFailed,
            format!(
                "Encoder failed ({encoded}). {}",
                tail(&stage.0.join("ffmpeg.log"))
            ),
        ));
    }
    if !rendered.success() {
        return Err(reported.unwrap_or_else(|| {
            Error::coded(
                Code::RenderFailed,
                format!("Renderer failed ({rendered}). {renderer_log}"),
            )
        }));
    }

    let video = verify_file(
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
    let mut sidecar = Sidecar {
        schema: SCHEMA,
        upstream: Upstream {
            repository: upstream::REPOSITORY,
            commit: upstream::COMMIT,
            license: upstream::LICENSE,
        },
        renderer: helper.provenance.clone(),
        adapter: renderer_log
            .lines()
            .find_map(|line| line.strip_prefix("Hardware adapter: "))
            .unwrap_or_default()
            .to_string(),
        film: FilmInfo {
            name: request.name.to_string(),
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
    let mut destination = destination.to_path_buf();
    // A default name was free when the export started and may not be now. Only
    // the no-overwrite publication is repeated, with the new take's name in the
    // sidecar; the frames are already encoded.
    for attempt in 1.. {
        write_in_stage(
            &staged_json,
            &(serde_json::to_string_pretty(&sidecar)? + "\n"),
        )?;
        let json_path = sidecar_path(&destination);
        match publish(&staged_mp4, &staged_json, &destination, &json_path) {
            Ok(()) => break,
            Err(error) if error.code() == Code::OutputExists && attempt < 5 => {
                let Some(base) = request.retake else {
                    return Err(error);
                };
                destination = free_take(base, occupied);
                sidecar.mp4.file = destination
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
            }
            Err(error) => return Err(error),
        }
    }
    Ok(Rendered {
        destination,
        sidecar,
    })
}

/// Write a file inside the stage under the signal lock, for the reason in
/// `spawn_pair`: the handler deletes the stage while holding it.
fn write_in_stage(path: &Path, text: &str) -> Result<()> {
    let _held = active();
    create_in_stage(path)?.write_all(text.as_bytes())?;
    Ok(())
}

/// The two logs and the sidecar are created here, with the lock held. The
/// encoder creates the staged MP4 itself; the handler kills and reaps it
/// before deleting the stage, so that file cannot outlive the deletion.
fn create_in_stage(path: &Path) -> std::io::Result<File> {
    #[cfg(test)]
    tests::note_lock_state(path);
    File::create(path)
}

/// Link the MP4 and its sidecar into place, or neither. The lock is held so a
/// signal cannot land between the two links.
fn publish(staged_mp4: &Path, staged_json: &Path, mp4: &Path, json: &Path) -> Result<()> {
    publish_with(staged_mp4, staged_json, mp4, json, || {})
}

/// `between` runs after the MP4 is linked and before the sidecar is, so a test
/// can look at or disturb that window.
fn publish_with(
    staged_mp4: &Path,
    staged_json: &Path,
    mp4: &Path,
    json: &Path,
    between: impl FnOnce(),
) -> Result<()> {
    let _publishing = active();
    link_new(staged_mp4, mp4)?;
    between();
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
    use crate::{
        helper::FRAME_BYTES,
        timing::{Film, Selection},
    };
    use std::sync::{Mutex, TryLockError};

    use super::serial;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(label: &str) -> Scratch {
            Scratch(test_root(label))
        }

        fn path(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }

        fn script(&self, name: &str, body: &str) -> PathBuf {
            let path = self.path(name);
            fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            Command::new("chmod").arg("+x").arg(&path).status().unwrap();
            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn starter() -> Film {
        Film::parse("24\n48\tWide\n48\tTrack\n").unwrap()
    }

    fn helper_at(exe: PathBuf) -> Helper {
        Helper {
            cwd: exe.parent().unwrap().to_path_buf(),
            exe,
            prefix: Vec::new(),
            provenance: serde_json::Value::Null,
        }
    }

    fn nothing_registered() -> bool {
        let active = active();
        active.children.is_empty() && active.stage.is_none()
    }

    fn staged(scratch: &Scratch) -> (PathBuf, PathBuf) {
        fs::write(scratch.path("s.mp4"), "movie").unwrap();
        fs::write(scratch.path("s.json"), "sidecar").unwrap();
        (scratch.path("s.mp4"), scratch.path("s.json"))
    }

    // Intent: a signal handler takes the registry lock, so while publication
    // holds it between the two links, SIGINT or SIGTERM must wait there.
    #[test]
    fn the_signal_lock_is_held_between_the_two_links() {
        let _serial = serial();
        let scratch = Scratch::new("window");
        let (mp4, json) = staged(&scratch);
        let (out_mp4, out_json) = (scratch.path("a.mp4"), scratch.path("a.json"));
        publish_with(&mp4, &json, &out_mp4, &out_json, || {
            assert!(out_mp4.exists() && !out_json.exists());
            assert!(matches!(ACTIVE.try_lock(), Err(TryLockError::WouldBlock)));
        })
        .unwrap();
        assert!(out_mp4.exists() && out_json.exists());
        assert!(ACTIVE.try_lock().is_ok());
    }

    // Intent: complete or roll back. A sidecar that appears after the early
    // collision check must not leave an MP4 without its own sidecar.
    #[test]
    fn a_sidecar_that_appears_late_rolls_the_mp4_back() {
        let _serial = serial();
        let scratch = Scratch::new("late");
        let (mp4, json) = staged(&scratch);
        let (out_mp4, out_json) = (scratch.path("a.mp4"), scratch.path("a.json"));
        let error = publish_with(&mp4, &json, &out_mp4, &out_json, || {
            fs::write(&out_json, "theirs").unwrap();
        })
        .unwrap_err();
        assert!(
            error.to_string().contains("Refusing to overwrite"),
            "{error}"
        );
        assert!(!out_mp4.exists());
        assert_eq!(fs::read_to_string(&out_json).unwrap(), "theirs");
    }

    // Intent: scratch space is only ever made new. A folder that is already
    // there, even one with this process's name pattern, is left as it is.
    #[test]
    fn a_staging_folder_is_new_and_removing_it_leaves_other_folders_alone() {
        let _serial = serial();
        let scratch = Scratch::new("stage-owned");
        let beside = scratch.path("");
        let theirs = beside.join(format!(".motion-guide-stage-{}-0", std::process::id()));
        fs::create_dir(&theirs).unwrap();
        fs::write(theirs.join("keep"), "theirs").unwrap();
        let (first, second) = (
            Stage::create(&beside).unwrap(),
            Stage::create(&beside).unwrap(),
        );
        assert_ne!(first.path(), second.path());
        assert_ne!(first.path(), theirs);
        let first_path = first.path().to_path_buf();
        drop(first);
        assert!(!first_path.exists());
        assert!(second.path().exists());
        assert_eq!(fs::read_to_string(theirs.join("keep")).unwrap(), "theirs");
    }

    // Intent: a signal handler waits on the registry lock, so the staging
    // folder must not exist before that lock is held and it is registered.
    #[test]
    fn a_staging_folder_is_created_and_registered_under_the_signal_lock() {
        let _serial = serial();
        let scratch = Scratch::new("stage");
        let beside = scratch.path("");
        let held = active();
        let worker =
            std::thread::spawn(move || Stage::create(&beside).map(|stage| stage.0.clone()));
        std::thread::sleep(Duration::from_millis(300));
        let early: Vec<_> = fs::read_dir(scratch.path("")).unwrap().collect();
        assert!(early.is_empty(), "folder created without the lock");
        drop(held);
        let dir = worker.join().unwrap().unwrap();
        assert!(!dir.exists(), "Stage dropped its folder");
        assert!(nothing_registered());
    }

    /// File name and whether the signal lock was held when it was created.
    static CREATED: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());

    pub(super) fn note_lock_state(path: &Path) {
        let held = matches!(ACTIVE.try_lock(), Err(TryLockError::WouldBlock));
        CREATED.lock().unwrap().push((
            path.file_name().unwrap().to_string_lossy().into_owned(),
            held,
        ));
    }

    // Intent: the signal handler deletes the stage while holding the registry
    // lock, so the logs and the sidecar must be created holding it too.
    // The lock state is read where each file is created, on this thread, so
    // the test does not depend on scheduling.
    #[test]
    fn the_logs_and_sidecar_are_created_only_under_the_signal_lock() {
        let _serial = serial();
        let scratch = Scratch::new("stage-writes");
        CREATED.lock().unwrap().clear();
        let exe = scratch.script("helper.sh", "exit 0");
        let film = starter();
        let out = scratch.path("o.mp4");
        spawn_pair(
            &helper_at(exe),
            &request(&film, &out),
            &scratch.path(""),
            &out,
            "true",
        )
        .unwrap();
        write_in_stage(&scratch.path("output.json"), "{}\n").unwrap();
        reap_children(&mut active());

        let created = CREATED.lock().unwrap().clone();
        let names: Vec<_> = created.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["renderer.log", "ffmpeg.log", "output.json"]);
        assert!(created.iter().all(|(_, held)| *held), "{created:?}");
        assert_eq!(
            fs::read_to_string(scratch.path("output.json")).unwrap(),
            "{}\n"
        );
        assert!(scratch.path("renderer.log").exists() && scratch.path("ffmpeg.log").exists());
    }

    #[test]
    fn only_link_errors_recommend_a_hard_link_volume() {
        for code in [libc::EPERM, libc::ENOTSUP, libc::EXDEV] {
            assert!(lacks_hard_links(&std::io::Error::from_raw_os_error(code)));
        }
        for code in [libc::ENOENT, libc::EACCES, libc::ENOSPC] {
            assert!(!lacks_hard_links(&std::io::Error::from_raw_os_error(code)));
        }
    }

    #[test]
    fn a_missing_destination_folder_is_not_blamed_on_hard_links() {
        let _serial = serial();
        let scratch = Scratch::new("links");
        let (mp4, json) = staged(&scratch);
        let error = publish(
            &mp4,
            &json,
            &scratch.path("missing/a.mp4"),
            &scratch.path("missing/a.json"),
        )
        .unwrap_err();
        let text = error.to_string();
        assert!(text.contains("Cannot write"), "{text}");
        assert!(!text.contains("hard links"), "{text}");
    }

    fn request<'a>(film: &'a Film, out: &'a Path) -> Request<'a> {
        Request {
            name: "starter",
            film,
            resolved: film.resolve(Selection::default()).unwrap(),
            pass: Pass::Guide,
            destination: out,
            retake: None,
        }
    }

    // Intent: a repeated default render keeps every earlier take: the first
    // name is plain, then -take2, -take3, and a lone sidecar still counts as
    // taken.
    #[test]
    fn the_next_free_take_skips_every_taken_name() {
        let base = Path::new("renders/starter/starter-guide.mp4");
        let taken = |names: &'static [&'static str]| {
            move |path: &Path| names.iter().any(|name| path == Path::new(name))
        };
        assert_eq!(free_take(base, taken(&[])), base);
        assert_eq!(
            free_take(base, taken(&["renders/starter/starter-guide.mp4"])),
            Path::new("renders/starter/starter-guide-take2.mp4")
        );
        assert_eq!(
            free_take(
                base,
                taken(&[
                    "renders/starter/starter-guide.json",
                    "renders/starter/starter-guide-take2.mp4",
                ])
            ),
            Path::new("renders/starter/starter-guide-take3.mp4")
        );
    }

    // Intent: no failure between spawning the renderer and the encoder may
    // strand a child, so both logs are opened before either starts.
    #[test]
    fn a_log_that_cannot_be_opened_starts_no_process() {
        let _serial = serial();
        let scratch = Scratch::new("logs");
        let marker = scratch.path("renderer-ran");
        let exe = scratch.script(
            "helper.sh",
            &format!("echo ran > '{}'; sleep 5", marker.display()),
        );
        let stage = scratch.path("stage");
        fs::create_dir_all(stage.join("ffmpeg.log")).unwrap();
        let film = starter();
        let out = stage.join("o.mp4");

        let result = spawn_pair(
            &helper_at(exe),
            &request(&film, &out),
            &stage,
            &out,
            "ffmpeg",
        );
        assert!(result.is_err());
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            !marker.exists(),
            "the renderer started before the logs were open"
        );
        assert!(nothing_registered());
    }

    #[test]
    fn a_missing_encoder_program_stops_the_renderer_already_started() {
        let _serial = serial();
        let scratch = Scratch::new("no-encoder");
        let exe = scratch.script("helper.sh", "sleep 1; echo survived > survived");
        let stage = scratch.path("stage");
        fs::create_dir_all(&stage).unwrap();
        let film = starter();
        let out = stage.join("o.mp4");

        let error = spawn_pair(
            &helper_at(exe),
            &request(&film, &out),
            &stage,
            &out,
            "motion-guide-no-such-encoder",
        )
        .unwrap_err();
        assert_eq!(error.code(), Code::FfmpegMissing);
        assert!(
            error
                .to_string()
                .contains("motion-guide-no-such-encoder was not found on PATH"),
            "{error}"
        );
        assert!(nothing_registered());
        // A renderer that was not killed would write its marker after a second.
        std::thread::sleep(Duration::from_millis(1500));
        assert!(!scratch.path("survived").exists());
    }

    #[test]
    fn a_helper_that_cannot_start_leaves_nothing_registered_or_written() {
        let _serial = serial();
        let scratch = Scratch::new("no-helper");
        let film = starter();
        let out = scratch.path("out/x.mp4");
        let Err(error) = export(
            &helper_at(scratch.path("absent-helper")),
            &request(&film, &out),
        ) else {
            panic!("export succeeded without a helper");
        };
        assert!(error.to_string().contains("Cannot run helper"), "{error}");
        assert!(nothing_registered());
        assert_eq!(fs::read_dir(scratch.path("out")).unwrap().count(), 0);
    }

    // Intent: a default name taken before the export starts moves on to the
    // next take, while the same collision on an explicit --out is a refusal.
    // The absent helper fails after the existence check, so the error shows
    // which side of that check each request reached.
    #[test]
    fn a_taken_default_name_passes_the_preflight_and_an_explicit_one_does_not() {
        let _serial = serial();
        let scratch = Scratch::new("preflight");
        let film = starter();
        let base = scratch.path("out/clip.mp4");
        fs::create_dir_all(scratch.path("out")).unwrap();
        fs::write(&base, "rival").unwrap();
        let helper = helper_at(scratch.path("absent-helper"));
        let default_name = Request {
            retake: Some(&base),
            ..request(&film, &base)
        };
        let Err(moved_on) = export(&helper, &default_name) else {
            panic!("export succeeded without a helper");
        };
        assert!(
            moved_on.to_string().contains("Cannot run helper"),
            "{moved_on}"
        );
        let Err(refused) = export(&helper, &request(&film, &base)) else {
            panic!("export overwrote an explicit destination");
        };
        assert_eq!(refused.code(), Code::OutputExists);
        assert_eq!(fs::read_to_string(&base).unwrap(), "rival");
    }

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
