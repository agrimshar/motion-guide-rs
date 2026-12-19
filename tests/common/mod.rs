//! Shared by the integration tests: disposable folders, stand-in renderers that
//! speak the helper protocol, and the Starter parity gate.
#![allow(dead_code)]

pub mod parity;
pub mod project;

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

/// GitHub's anchor for a heading: lowercase, spaces to hyphens, punctuation dropped.
pub fn slug(heading: &str) -> String {
    heading
        .trim_start_matches('#')
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

pub const CLI: &str = env!("CARGO_BIN_EXE_motion-guide");
/// Runs `render` against a stand-in renderer: `STAND_IN RENDERER render ...`.
pub const STAND_IN: &str = env!("CARGO_BIN_EXE_motion-guide-stand-in");
pub const FRAME_BYTES: usize = 1920 * 1080 * 3;

pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new(label: &str) -> TempDir {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("{label}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// Names of the entries directly inside `name`, or empty if it is absent.
    pub fn list(&self, name: &str) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(self.path(name))
            .map(|rd| {
                rd.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Fail loudly, rather than skip, when the encoder tools are missing.
pub fn require_ffmpeg() {
    for tool in ["ffmpeg", "ffprobe"] {
        let found = Command::new(tool)
            .arg("-version")
            .output()
            .is_ok_and(|o| o.status.success());
        assert!(
            found,
            "{tool} must be on PATH for these tests; run `motion-guide doctor`"
        );
    }
}

/// A shell script that answers the renderer protocol: the Starter shot table
/// with no arguments, and `render_body` when asked for frames. The body sees
/// $1 first frame, $2 frame count, $3 pass, $4 clean flag.
pub fn fake_helper(dir: &TempDir, render_body: &str) -> PathBuf {
    let path = dir.path("helper.sh");
    fs::write(
        &path,
        format!(
            "#!/bin/sh\nif [ $# -eq 0 ]; then printf '24\\n48\\tWide\\n48\\tTrack\\n'; exit 0; fi\n{render_body}\n"
        ),
    )
    .unwrap();
    Command::new("chmod").arg("+x").arg(&path).status().unwrap();
    path
}

/// Mid-grey 1920 x 1080 frames: $2 of them on stdout.
pub const GREY_FRAMES: &str = "echo 'Hardware adapter: Stand-in' >&2; head -c $(( $2 * 6220800 )) /dev/zero | LC_ALL=C tr '\\000' '\\200'";

pub fn render(helper: &Path, out: &Path, extra: &[&str]) -> Output {
    Command::new(STAND_IN)
        .arg(helper)
        .arg("render")
        .args(["--out"])
        .arg(out)
        .args(extra)
        .output()
        .unwrap()
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// ffprobe fields of the one video stream, read independently of the exporter.
pub fn probe(mp4: &Path, entries: &str) -> serde_json::Value {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-count_frames",
            "-of",
            "json",
            "-show_entries",
            entries,
        ])
        .arg(mp4)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

/// SHA-256 from the system's own `shasum`, so a digest regression in the
/// exporter cannot hide behind itself.
pub fn sha256(path: &Path) -> String {
    let output = Command::new("shasum")
        .args(["-a", "256"])
        .arg(path)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .next()
        .unwrap()
        .to_string()
}

/// A `bin` folder holding a stand-in `ffmpeg` that runs `body`; returns the
/// PATH to give the CLI so the stand-in is found first.
pub fn path_with_ffmpeg_stub(dir: &TempDir, body: &str) -> String {
    fs::create_dir_all(dir.path("bin")).unwrap();
    fs::write(dir.path("bin/ffmpeg"), format!("#!/bin/sh\n{body}\n")).unwrap();
    Command::new("chmod")
        .arg("+x")
        .arg(dir.path("bin/ffmpeg"))
        .status()
        .unwrap();
    format!(
        "{}:{}",
        dir.path("bin").display(),
        std::env::var("PATH").unwrap()
    )
}

pub fn process_exists(pid: i32) -> bool {
    // SAFETY: signal 0 only checks that the process exists.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// Read a pid a stand-in wrote, waiting for it to appear.
pub fn wait_for_pid(file: &Path) -> i32 {
    for _ in 0..200 {
        if let Some(pid) = fs::read_to_string(file)
            .ok()
            .and_then(|t| t.trim().parse().ok())
        {
            return pid;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("{} never appeared", file.display());
}

/// True once `pid` has exited.
pub fn exits_soon(pid: i32) -> bool {
    for _ in 0..100 {
        if !process_exists(pid) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    false
}
