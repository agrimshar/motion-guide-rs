//! Export behavior against stand-in renderers that speak the helper
//! protocol, so failures can be forced without a GPU.
//! Intent: the approved Stage 1 plan: verified MP4 and JSON sidecar, no
//! overwrite, and no partial output after an invalid, failed or interrupted
//! export.

mod common;

use common::*;
use std::{fs, path::Path, process::Command, time::Duration};

fn json(path: &Path) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn assert_nothing_left(dir: &TempDir, out_folder: &str) {
    assert_eq!(
        dir.list(out_folder),
        Vec::<String>::new(),
        "files left in {out_folder}"
    );
}

#[test]
fn five_frames_export_with_exact_duration_and_a_matching_sidecar() {
    require_ffmpeg();
    let dir = TempDir::new("five-frames");
    let helper = fake_helper(&dir, GREY_FRAMES);
    let out = dir.path("out/clip.mp4");

    let output = render(&helper, &out, &["--start", "45", "--frames", "5"]);
    assert!(output.status.success(), "{}", stderr(&output));

    let side = json(&dir.path("out/clip.json"));
    assert_eq!(side["schema"], "motion-guide.export.v1");
    assert_eq!(side["mp4"]["sha256"], sha256(&out));
    assert_eq!(side["mp4"]["bytes"], fs::metadata(&out).unwrap().len());
    assert_eq!(side["mp4"]["file"], "clip.mp4");
    assert_eq!(
        side["upstream"]["commit"],
        "59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d"
    );
    assert_eq!(side["adapter"], "Stand-in");
    assert_eq!(side["renderer"]["kind"], "prebuilt-helper");
    let range = &side["range"];
    assert_eq!(
        (
            range["first"].as_u64(),
            range["end"].as_u64(),
            range["frames"].as_u64()
        ),
        (Some(45), Some(50), Some(5))
    );
    // Frame 47 is the last of shot 1 and frame 48 the first of shot 2.
    assert_eq!(range["first_moment"]["shot"], 1);
    assert_eq!(range["last_moment"]["frame"], 49);
    assert_eq!(range["last_moment"]["shot"], 2);
    assert_eq!(range["last_moment"]["local"], 1);
    assert_eq!(side["film"]["shots"][1]["seconds"], 2.0);

    let streams = probe(&out, "stream=codec_type,nb_read_frames,duration");
    assert_eq!(streams["streams"].as_array().unwrap().len(), 1);
    assert_eq!(streams["streams"][0]["nb_read_frames"], "5");
    assert_eq!(streams["streams"][0]["duration"], "0.208333");
    assert_eq!(
        dir.list("out"),
        ["clip.json", "clip.mp4"],
        "staging folder was not removed"
    );
}

#[test]
fn an_existing_export_is_never_overwritten() {
    require_ffmpeg();
    let dir = TempDir::new("no-overwrite");
    let helper = fake_helper(&dir, GREY_FRAMES);
    let out = dir.path("clip.mp4");
    assert!(render(&helper, &out, &["--frames", "2"]).status.success());
    let (mp4, side) = (sha256(&out), sha256(&dir.path("clip.json")));

    let again = render(&helper, &out, &["--frames", "3"]);
    assert!(!again.status.success());
    assert!(
        stderr(&again).contains("Refusing to overwrite"),
        "{}",
        stderr(&again)
    );
    assert_eq!((sha256(&out), sha256(&dir.path("clip.json"))), (mp4, side));
    assert_eq!(dir.list("."), ["clip.json", "clip.mp4", "helper.sh"]);
}

#[test]
fn a_lone_sidecar_blocks_the_export_and_stays_untouched() {
    require_ffmpeg();
    let dir = TempDir::new("lone-sidecar");
    let helper = fake_helper(&dir, GREY_FRAMES);
    fs::write(dir.path("clip.json"), "keep me").unwrap();

    let output = render(&helper, &dir.path("clip.mp4"), &["--frames", "1"]);
    assert!(!output.status.success());
    assert_eq!(
        fs::read_to_string(dir.path("clip.json")).unwrap(),
        "keep me"
    );
    assert_eq!(dir.list("."), ["clip.json", "helper.sh"]);
}

#[test]
fn invalid_selections_fail_before_anything_is_written() {
    require_ffmpeg();
    let dir = TempDir::new("invalid-ranges");
    let helper = fake_helper(&dir, GREY_FRAMES);
    for args in [
        ["--shot", "0"].as_slice(),
        &["--shot", "3"],
        &["--start", "95", "--frames", "2"],
        &["--start", "-1"],
        &["--start", "96"],
        &["--frames", "0"],
        &["--shot", "1", "--start", "3"],
    ] {
        let output = render(&helper, &dir.path("out/x.mp4"), args);
        assert!(!output.status.success(), "accepted {args:?}");
        assert!(
            stderr(&output).starts_with("error[usage.bad-range]:"),
            "{args:?}: {}",
            stderr(&output)
        );
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(!dir.path("out").exists(), "created output for {args:?}");
    }
}

#[test]
fn output_must_be_an_mp4() {
    require_ffmpeg();
    let dir = TempDir::new("not-mp4");
    let helper = fake_helper(&dir, GREY_FRAMES);
    let output = render(&helper, &dir.path("clip.mov"), &["--frames", "1"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("MP4"));
    assert_eq!(dir.list("."), ["helper.sh"]);
}

#[test]
fn a_renderer_that_fails_midway_leaves_no_output() {
    require_ffmpeg();
    let dir = TempDir::new("renderer-fails");
    let helper = fake_helper(
        &dir,
        "head -c 12441600 /dev/zero; echo 'Frame 1: scene exploded' >&2; exit 3",
    );
    let output = render(&helper, &dir.path("out/x.mp4"), &["--frames", "4"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("Renderer failed"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("scene exploded"),
        "{}",
        stderr(&output)
    );
    assert_nothing_left(&dir, "out");
}

#[test]
fn a_renderer_that_stops_short_is_caught_by_verification() {
    require_ffmpeg();
    let dir = TempDir::new("renderer-short");
    // Asked for 4 frames, writes 2 and claims success.
    let helper = fake_helper(
        &dir,
        "head -c 12441600 /dev/zero | LC_ALL=C tr '\\000' '\\200'",
    );
    let output = render(&helper, &dir.path("out/x.mp4"), &["--frames", "4"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("2 decoded frames"),
        "{}",
        stderr(&output)
    );
    assert_nothing_left(&dir, "out");
}

#[test]
fn an_encoder_that_fails_stops_a_renderer_that_has_written_nothing() {
    require_ffmpeg();
    let dir = TempDir::new("encoder-fails");
    let pid_file = dir.path("renderer.pid");
    // The renderer never writes, so it cannot learn of the failure from a
    // closed pipe: the CLI itself has to stop it.
    let helper = fake_helper(
        &dir,
        &format!("echo $$ > '{}'; exec sleep 60", pid_file.display()),
    );
    // Fail only once the renderer has registered, or the test could end
    // before a PID exists to check.
    let path = path_with_ffmpeg_stub(
        &dir,
        &format!(
            "n=0\nwhile [ ! -s '{}' ]; do\n  n=$((n+1))\n  if [ $n -gt 200 ]; then echo 'FIXTURE ERROR: renderer never wrote its PID' >&2; exit 3; fi\n  sleep 0.05\ndone\necho 'encoder exploded' >&2\nexit 1",
            pid_file.display()
        ),
    );

    let started = std::time::Instant::now();
    let output = Command::new(STAND_IN)
        .arg(&helper)
        .arg("render")
        .args(["--frames", "2", "--out"])
        .arg(dir.path("out/x.mp4"))
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "waited for the renderer"
    );
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("Encoder failed"),
        "{}",
        stderr(&output)
    );
    assert!(
        !stderr(&output).contains("FIXTURE ERROR"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("encoder exploded"),
        "{}",
        stderr(&output)
    );
    assert_nothing_left(&dir, "out");
    assert!(
        exits_soon(wait_for_pid(&pid_file)),
        "renderer still running"
    );
}

// Intent: the renderer's own scene or Metal failure is the cause to report
// when no frame was drawn and the encoder then fails for lack of frames.
#[test]
fn a_scene_failure_before_any_frame_is_reported_over_the_encoders() {
    let dir = TempDir::new("scene-before-encoder");
    let helper = fake_helper(
        &dir,
        r#"echo '{"schema":"motion-guide.error.v1","code":"scene.invalid-camera","class":"scene","exit":4,"message":"starter frame 0, shot 1: bad lens","hint":"Fix the lens","frame":0,"shot":1}' >&2; exit 4"#,
    );
    let path = path_with_ffmpeg_stub(&dir, "cat >/dev/null; echo 'no frames' >&2; exit 1");
    let output = render_with_path(&helper, &dir, &path);
    assert_eq!(output.status.code(), Some(4), "{}", stderr(&output));
    assert!(
        stderr(&output).starts_with("error[scene.invalid-camera]"),
        "{}",
        stderr(&output)
    );
    assert_nothing_left(&dir, "out");
}

// Intent: a renderer that only reports a closed pipe is the result of an
// encoder that died, so the encoder's failure is the one reported.
#[test]
fn an_encoder_failure_is_reported_over_the_renderers_broken_pipe() {
    let dir = TempDir::new("encoder-before-pipe");
    let helper = fake_helper(
        &dir,
        r#"echo '{"schema":"motion-guide.error.v1","code":"render.renderer-failed","class":"render","exit":5,"message":"Broken pipe","hint":"x"}' >&2; exit 5"#,
    );
    let path = path_with_ffmpeg_stub(&dir, "cat >/dev/null; echo 'encoder exploded' >&2; exit 1");
    let output = render_with_path(&helper, &dir, &path);
    assert_eq!(output.status.code(), Some(5), "{}", stderr(&output));
    assert!(
        stderr(&output).starts_with("error[render.encoder-failed]"),
        "{}",
        stderr(&output)
    );
    assert_nothing_left(&dir, "out");
}

fn render_with_path(helper: &Path, dir: &TempDir, path: &str) -> std::process::Output {
    Command::new(STAND_IN)
        .arg(helper)
        .arg("render")
        .args(["--frames", "2", "--out"])
        .arg(dir.path("out/x.mp4"))
        .env("PATH", path)
        .output()
        .unwrap()
}

#[test]
fn an_interrupted_export_removes_its_staging_and_stops_both_processes() {
    let dir = TempDir::new("interrupted");
    let renderer_pid = dir.path("renderer.pid");
    let encoder_pid = dir.path("encoder.pid");
    let helper = fake_helper(
        &dir,
        &format!("echo $$ > '{}'; exec sleep 60", renderer_pid.display()),
    );
    let path = path_with_ffmpeg_stub(
        &dir,
        &format!("echo $$ > '{}'; exec sleep 60", encoder_pid.display()),
    );
    let mut cli = Command::new(STAND_IN)
        .arg(&helper)
        .arg("render")
        .args(["--frames", "2", "--out"])
        .arg(dir.path("out/x.mp4"))
        .env("PATH", path)
        .spawn()
        .unwrap();

    let (renderer, encoder) = (wait_for_pid(&renderer_pid), wait_for_pid(&encoder_pid));
    assert!(
        dir.list("out")
            .iter()
            .any(|n| n.starts_with(".motion-guide-stage-"))
    );

    // SAFETY: sends SIGINT to the child this test just started.
    unsafe { libc::kill(cli.id() as i32, libc::SIGINT) };
    assert!(!cli.wait().unwrap().success());
    assert_nothing_left(&dir, "out");
    assert!(exits_soon(renderer), "renderer {renderer} still running");
    assert!(exits_soon(encoder), "encoder {encoder} still running");
}

// Intent: `doctor` writes its test clip in scratch space of its own, and an
// interrupt stops the encoder before that space is removed, as for `render`.
#[test]
fn an_interrupted_doctor_stops_its_encoder_and_removes_its_scratch_folder() {
    let dir = TempDir::new("doctor-interrupted");
    let pid_file = dir.path("encoder.pid");
    let path = path_with_ffmpeg_stub(
        &dir,
        &format!(
            "case \"$*\" in\n  *-encoders*) echo ' V....D libx264 stub'; exit 0;;\n  *-version*) echo 'ffmpeg version stub'; exit 0;;\nesac\necho $$ > '{}'\nexec sleep 60",
            pid_file.display()
        ),
    );
    fs::write(
        dir.path("bin/ffprobe"),
        "#!/bin/sh\necho 'ffprobe version stub'\n",
    )
    .unwrap();
    Command::new("chmod")
        .arg("+x")
        .arg(dir.path("bin/ffprobe"))
        .status()
        .unwrap();
    fs::create_dir(dir.path("tmp")).unwrap();
    let mut cli = Command::new(CLI)
        .arg("doctor")
        .env("PATH", path)
        .env("TMPDIR", dir.path("tmp"))
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let encoder = wait_for_pid(&pid_file);
    assert_eq!(dir.list("tmp").len(), 1, "no scratch folder while encoding");

    // SAFETY: sends SIGINT to the child this test just started.
    unsafe { libc::kill(cli.id() as i32, libc::SIGINT) };
    assert!(!cli.wait().unwrap().success());
    assert!(exits_soon(encoder), "encoder {encoder} still running");
    assert_eq!(dir.list("tmp"), Vec::<String>::new());
}

// Intent: a default name another render takes first is not an error. The
// stand-in renderer makes the chosen take itself while it draws, as a second
// render finishing first would.
#[test]
fn a_default_take_taken_during_the_render_moves_on_to_the_next_take() {
    require_ffmpeg();
    let dir = TempDir::new("take-race");
    let folder = dir.path("renders/starter");
    let rival = folder.join("starter-guide-f0-1.mp4");
    let runs = dir.path("renderer-runs");
    let helper = fake_helper(
        &dir,
        &format!(
            "mkdir -p '{0}'; echo run >> '{3}'; [ -e '{1}' ] || echo rival > '{1}'; {2}",
            folder.display(),
            rival.display(),
            GREY_FRAMES,
            runs.display()
        ),
    );
    let output = Command::new(STAND_IN)
        .arg(&helper)
        .args(["render", "--frames", "2"])
        .current_dir(&dir.0)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(fs::read_to_string(&rival).unwrap(), "rival\n");
    assert!(folder.join("starter-guide-f0-1-take2.mp4").is_file());
    assert!(folder.join("starter-guide-f0-1-take2.json").is_file());
    // Only the publication moves on; the frames are not drawn a second time.
    assert_eq!(fs::read_to_string(&runs).unwrap().lines().count(), 1);
    let sidecar: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(folder.join("starter-guide-f0-1-take2.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(sidecar["mp4"]["file"], "starter-guide-f0-1-take2.mp4");
}
