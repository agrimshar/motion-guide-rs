//! Intent: the failures a first-time person or agent is most likely to
//! hit each print their documented code, exit with their class, and name a
//! next step that, once followed, makes the same command succeed.

mod common;

use common::{project::*, *};
use std::{fs, path::Path, process::Command};

/// A PATH that holds every system tool but no FFmpeg.
const PATH_WITHOUT_FFMPEG: &str = "/usr/bin:/bin";

fn real_tool(name: &str) -> String {
    let found = Command::new("which").arg(name).output().unwrap();
    String::from_utf8(found.stdout).unwrap().trim().to_string()
}

fn doctor_json(path: &str) -> std::process::Output {
    Command::new(CLI)
        .args(["doctor", "--json"])
        .env("PATH", path)
        .output()
        .unwrap()
}

// 1. FFmpeg is not installed.
#[test]
fn a_missing_ffmpeg_names_the_install_step_and_doctor_passes_once_installed() {
    require_ffmpeg();
    let failed = doctor_json(PATH_WITHOUT_FFMPEG);
    let error = json_error(&failed, "setup.ffmpeg-missing", 3);
    assert!(
        error["hint"]
            .as_str()
            .unwrap()
            .contains("brew install ffmpeg")
    );
    // doctor still reports every check on stdout, so an agent sees the whole picture.
    let report = json_out(&failed);
    assert_eq!(report["ok"], false);
    assert_eq!(report["checks"][0]["error"]["code"], "setup.ffmpeg-missing");

    // The hint: install it, which puts it on PATH.
    let tools = real_tool("ffmpeg");
    let folder = Path::new(&tools).parent().unwrap().display().to_string();
    let fixed = doctor_json(&format!("{folder}:{PATH_WITHOUT_FFMPEG}"));
    assert!(fixed.status.success(), "{}", stderr(&fixed));
    assert_eq!(json_out(&fixed)["ok"], true);
}

/// A PATH folder whose `ffmpeg` runs the real one without the colour tags,
/// the way an FFmpeg build that omits them behaves.
fn untagging_ffmpeg(dir: &TempDir) -> String {
    let real = real_tool("ffmpeg");
    path_with_ffmpeg_stub(
        dir,
        &format!(
            "n=$#; skip=0; filter=0\nwhile [ $n -gt 0 ]; do\n  a=\"$1\"; shift; n=$((n - 1))\n  if [ $skip = 1 ]; then skip=0; continue; fi\n  if [ $filter = 1 ]; then filter=0; a=$(printf '%s' \"$a\" | sed 's/,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709//g'); fi\n  case \"$a\" in\n    -color_primaries|-color_trc) skip=1; continue;;\n    -vf) filter=1;;\n  esac\n  set -- \"$@\" \"$a\"\ndone\nexec '{real}' \"$@\""
        ),
    )
}

// 2. Reproduce the missing-tag behavior of the two tested FFmpeg 9.1 builds.
#[test]
fn an_ffmpeg_that_omits_colour_tags_fails_doctor_and_render_and_keeps_nothing() {
    require_ffmpeg();
    let dir = TempDir::new("untagged");
    let path = untagging_ffmpeg(&dir);
    let doctor = doctor_json(&path);
    let error = json_error(&doctor, "setup.ffmpeg-colour-untagged", 3);
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("color primaries missing")
    );
    assert!(
        error["hint"]
            .as_str()
            .unwrap()
            .contains("another FFmpeg build")
    );

    let render = Command::new(CLI)
        .args(["render", "--frames", "2", "--out"])
        .arg(dir.path("out/clip.mp4"))
        .env("PATH", &path)
        .output()
        .unwrap();
    assert_eq!(render.status.code(), Some(3), "{}", stderr(&render));
    assert!(stderr(&render).starts_with("error[setup.ffmpeg-colour-untagged]"));
    assert_eq!(dir.list("out"), Vec::<String>::new());

    // The hint: use another build, here the real one.
    let again = Command::new(CLI)
        .args(["render", "--frames", "2", "--out"])
        .arg(dir.path("out/clip.mp4"))
        .output()
        .unwrap();
    assert!(again.status.success(), "{}", stderr(&again));
}

// 3. A film whose camera cannot be drawn at one frame.
#[test]
fn a_scene_that_cannot_be_drawn_names_its_frame_and_shot_and_renders_once_fixed() {
    require_ffmpeg();
    let dir = TempDir::new("scene-failure");
    let project = copy_project(&dir);
    assert!(
        run(&build(&project), &project, &["new", "broken", "--json"])
            .status
            .success()
    );
    let film = project.join("films/broken.rs");
    let good = fs::read_to_string(&film).unwrap();
    let bad = good.replacen(
        "    if scene.empty {",
        "    if beat.frame == 50 {\n        scene.camera(v(0.0, 1.0, 0.0), v(0.0, 5.0, 0.0), 35.0);\n    }\n    if scene.empty {",
        1,
    );
    assert_ne!(bad, good);
    fs::write(&film, bad).unwrap();
    let bin = build(&project);

    let failed = run(&bin, &project, &["render", "broken", "--json"]);
    let error = json_error_alone(&failed, "scene.invalid-camera", 4);
    assert_eq!(
        (error["frame"].as_u64(), error["shot"].as_u64()),
        (Some(50), Some(2))
    );
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("frame 50, shot 2")
    );
    assert!(
        error["hint"]
            .as_str()
            .unwrap()
            .contains("straight above or below")
    );
    assert!(
        !project
            .join("renders/broken")
            .read_dir()
            .is_ok_and(|mut d| d.next().is_some())
    );

    // The hint: fix the camera at that frame.
    fs::write(&film, good).unwrap();
    let bin = build(&project);
    let fixed = run(&bin, &project, &["render", "broken", "--json"]);
    assert!(fixed.status.success(), "{}", stderr(&fixed));
}

// 4. An explicit output name that is already taken.
#[test]
fn an_existing_out_is_refused_with_a_next_step_that_works() {
    require_ffmpeg();
    let dir = TempDir::new("output-exists");
    let render = |args: &[&str]| {
        Command::new(CLI)
            .args(["render", "--frames", "2"])
            .args(args)
            .current_dir(&dir.0)
            .output()
            .unwrap()
    };
    assert!(render(&["--out", "clip.mp4"]).status.success());
    let refused = render(&["--out=clip.mp4"]);
    assert_eq!(refused.status.code(), Some(6), "{}", stderr(&refused));
    let text = stderr(&refused);
    assert!(text.starts_with("error[refused.output-exists]"), "{text}");
    assert!(
        text.contains("leave `--out` off to get the next free take"),
        "{text}"
    );
    assert_eq!(dir.list("."), ["clip.json", "clip.mp4"]);

    // The hint: leave --out off. Twice, to show the takes.
    assert!(render(&[]).status.success());
    assert!(render(&[]).status.success());
    assert_eq!(
        dir.list("renders/starter"),
        [
            "starter-guide-f0-1-take2.json",
            "starter-guide-f0-1-take2.mp4",
            "starter-guide-f0-1.json",
            "starter-guide-f0-1.mp4",
        ]
    );
}

// 5. A film that was made but not built into the program yet.
#[test]
fn a_film_that_is_not_built_yet_says_to_rebuild_and_works_after() {
    require_ffmpeg();
    let dir = TempDir::new("film-not-built");
    let project = copy_project(&dir);
    let bin = build(&project);
    assert!(run(&bin, &project, &["new", "later"]).status.success());

    let failed = run(&bin, &project, &["render", "later", "--shot", "1"]);
    assert_eq!(failed.status.code(), Some(3), "{}", stderr(&failed));
    let text = stderr(&failed);
    assert!(text.starts_with("error[setup.film-not-built]"), "{text}");
    assert!(text.contains("cargo build --release"), "{text}");
    let unlisted = stdout(&run(&bin, &project, &["list"]));
    assert!(
        unlisted.contains("later") && unlisted.contains("not built yet"),
        "{unlisted}"
    );

    // The hint: rebuild, which the hint names.
    let bin = build(&project);
    let fixed = run(&bin, &project, &["render", "later", "--shot", "1"]);
    assert!(fixed.status.success(), "{}", stderr(&fixed));
}

// 6. No Metal device, as on a Mac session without a GPU: the approved
// recovery is to run where one exists, here by leaving the exclusion out.
#[test]
fn an_unavailable_metal_device_fails_doctor_and_render_and_works_without_the_exclusion() {
    require_ffmpeg();
    let dir = TempDir::new("no-metal");
    let out = dir.path("out/clip.mp4");
    let excluded = |args: &[&str]| {
        Command::new(CLI)
            .args(args)
            .env("WGPU_BACKEND", "vulkan")
            .output()
            .unwrap()
    };
    let doctor = excluded(&["doctor", "--json"]);
    let error = json_error(&doctor, "setup.metal-unavailable", 3);
    assert!(
        error["hint"]
            .as_str()
            .unwrap()
            .contains("Apple Silicon Mac")
    );
    let report = json_out(&doctor);
    assert_eq!(report["ok"], false);
    // The tools passed, so only Metal is reported as failed.
    assert_eq!(report["checks"][2]["ok"], true);
    assert_eq!(report["checks"][3]["ok"], false);
    let render = excluded(&[
        "render",
        "--frames",
        "2",
        "--json",
        "--out",
        out.to_str().unwrap(),
    ]);
    json_error_alone(&render, "setup.metal-unavailable", 3);
    assert!(!out.exists());

    let fixed = Command::new(CLI)
        .args(["render", "--frames", "2", "--out"])
        .arg(&out)
        .output()
        .unwrap();
    assert!(fixed.status.success(), "{}", stderr(&fixed));
}

// 7. A shot number past the end of the film.
#[test]
fn a_shot_past_the_end_names_the_shot_table_and_the_corrected_command_works() {
    require_ffmpeg();
    let dir = TempDir::new("bad-shot");
    let out = dir.path("out/clip.mp4");
    let render = |shot: &str| {
        Command::new(CLI)
            .args(["render", "--shot", shot, "--json", "--out"])
            .arg(&out)
            .output()
            .unwrap()
    };
    let failed = render("3");
    let error = json_error_alone(&failed, "usage.bad-range", 2);
    assert!(
        error["hint"]
            .as_str()
            .unwrap()
            .contains("motion-guide info"),
        "{error}"
    );
    assert!(!out.exists());
    let fixed = render("2");
    assert!(fixed.status.success(), "{}", stderr(&fixed));
    assert!(out.is_file());
}
