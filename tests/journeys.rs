//! Intent: a first-time person and a coding agent can each go from `doctor` to
//! a verified export by following the guides. Each journey copies the project
//! to a temporary folder, builds it there, and runs the commands of
//! docs/DIRECTING.md and AGENTS.md against the real renderer and FFmpeg.

mod common;

use common::{parity, project::*, *};
use std::{fs, path::Path};

/// Switch the first camera of the copied film from the 34 mm lens to 50 mm.
fn lengthen_the_lens(project: &Path) {
    let file = project.join("films/my-film.rs");
    let text = fs::read_to_string(&file).unwrap();
    assert_eq!(text.matches("34.0").count(), 1);
    fs::write(file, text.replacen("34.0", "50.0", 1)).unwrap();
}

/// Mean absolute difference between a still and the same frame of its MP4,
/// both scaled to the parity size.
fn still_matches_the_mp4(still: &Path, mp4_frames: &[Vec<u8>], frame: usize) -> f64 {
    let decoded = parity::decode(still);
    assert_eq!(decoded.len(), 1, "{} is not one picture", still.display());
    parity::mean_abs_difference(&decoded[0], &mp4_frames[frame])
}

fn png_size(path: &Path) -> (u64, u64) {
    let streams = probe(path, "stream=width,height")["streams"][0].clone();
    (
        streams["width"].as_u64().unwrap(),
        streams["height"].as_u64().unwrap(),
    )
}

// A person's journey, reading plain text output.
#[test]
fn a_person_goes_from_doctor_to_a_verified_export() {
    require_ffmpeg();
    let dir = TempDir::new("journey-person");
    let project = copy_project(&dir);
    let bin = build(&project);

    let doctor = run(&bin, &project, &["doctor"]);
    assert!(doctor.status.success(), "{}", stdout(&doctor));
    assert_eq!(
        stdout(&doctor).matches("\nok ").count() + 1,
        4,
        "{}",
        stdout(&doctor)
    );
    assert!(stdout(&run(&bin, &project, &["list"])).starts_with("starter "));

    let created = run(&bin, &project, &["new", "my-film"]);
    assert!(created.status.success(), "{}", stderr(&created));
    assert!(stdout(&created).contains("Created films/my-film.rs"));
    let again = run(&bin, &project, &["new", "my-film"]);
    assert_eq!(again.status.code(), Some(6), "{}", stderr(&again));
    assert!(stderr(&again).starts_with("error[refused.film-exists]"));

    lengthen_the_lens(&project);
    let bin = build(&project);
    let list = stdout(&run(&bin, &project, &["list"]));
    assert!(
        list.contains("my-film") && list.contains("films/my-film.rs"),
        "{list}"
    );
    let info = stdout(&run(&bin, &project, &["info", "my-film"]));
    assert!(
        info.starts_with("my-film 24 fps, 96 frames, 4.000 s"),
        "{info}"
    );

    let shot = run(&bin, &project, &["render", "my-film", "--shot", "1"]);
    assert!(shot.status.success(), "{}", stderr(&shot));
    let first = project.join("renders/my-film/my-film-guide-shot01.mp4");
    assert!(first.is_file() && first.with_extension("json").is_file());
    // The same selection again keeps the first take.
    let second = run(&bin, &project, &["render", "my-film", "--shot", "1"]);
    assert!(second.status.success(), "{}", stderr(&second));
    assert!(
        project
            .join("renders/my-film/my-film-guide-shot01-take2.mp4")
            .is_file()
    );
    assert_eq!(
        sha256(&first),
        serde_json::from_str::<serde_json::Value>(
            &fs::read_to_string(first.with_extension("json")).unwrap()
        )
        .unwrap()["mp4"]["sha256"]
    );

    // Shot 2 of the custom film, as docs/DIRECTING.md shows it.
    let second_shot = run(&bin, &project, &["render", "my-film", "--shot", "2"]);
    assert!(second_shot.status.success(), "{}", stderr(&second_shot));
    parity::assert_stream(
        &project.join("renders/my-film/my-film-guide-shot02.mp4"),
        48,
    );

    let full = run(&bin, &project, &["render", "my-film"]);
    assert!(full.status.success(), "{}", stderr(&full));
    let mp4 = project.join("renders/my-film/my-film-guide.mp4");
    parity::assert_stream(&mp4, 96);

    let stills = run(
        &bin,
        &project,
        &["stills", "renders/my-film/my-film-guide.mp4"],
    );
    assert!(stills.status.success(), "{}", stderr(&stills));
    let folder = project.join("renders/my-film/my-film-guide-stills");
    assert_eq!(
        dir_names(&folder),
        [
            "cut-01-after-f0048.png",
            "cut-01-before-f0047.png",
            "shot-01-first-f0000.png",
            "shot-01-last-f0047.png",
            "shot-01-middle-f0023.png",
            "shot-02-first-f0048.png",
            "shot-02-last-f0095.png",
            "shot-02-middle-f0071.png",
        ]
    );
    let frames = parity::decode(&mp4);
    for (name, frame) in [
        ("shot-01-first-f0000", 0),
        ("cut-01-before-f0047", 47),
        ("cut-01-after-f0048", 48),
        ("shot-02-last-f0095", 95),
    ] {
        let still = folder.join(format!("{name}.png"));
        assert_eq!(png_size(&still), (1920, 1080));
        let worst = still_matches_the_mp4(&still, &frames, frame);
        assert!(worst < 0.5, "{name} differs from its MP4 frame by {worst}");
    }
    // The 50 mm lens fills more of the frame than Starter's 34 mm does.
    let starter = run(
        &bin,
        &project,
        &["render", "--shot", "1", "--out", "renders/starter-wide.mp4"],
    );
    assert!(starter.status.success(), "{}", stderr(&starter));
    let (mine, theirs) = (
        parity::decode(&first),
        parity::decode(&project.join("renders/starter-wide.mp4")),
    );
    assert!(parity::ball(&mine[47]).0 > parity::ball(&theirs[47]).0 * 3 / 2);
}

fn dir_names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// An agent's journey: every command with --json, reading one object each, and
// following the machine-readable hint of a deliberate mistake.
#[test]
fn an_agent_goes_from_doctor_to_a_verified_export_with_json_only() {
    require_ffmpeg();
    let dir = TempDir::new("journey-agent");
    let project = copy_project(&dir);
    let bin = build(&project);

    let doctor = json_out(&run(&bin, &project, &["doctor", "--json"]));
    assert_eq!(
        (doctor["schema"].as_str(), doctor["ok"].as_bool()),
        (Some("motion-guide.doctor.v1"), Some(true))
    );
    let names: Vec<_> = doctor["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["ffmpeg", "ffprobe", "encode", "Metal"]);

    let list = json_out(&run(&bin, &project, &["list", "--json"]));
    assert_eq!(list["schema"], "motion-guide.list.v1");
    assert_eq!(list["films"][0]["name"], "starter");
    assert_eq!(list["films"][0]["frames"], 96);

    // A typo: the error says what to run instead.
    let typo = run(&bin, &project, &["rendr", "--json"]);
    let error = json_error_alone(&typo, "usage.unknown-command", 2);
    assert!(
        error["hint"]
            .as_str()
            .unwrap()
            .contains("motion-guide render --help")
    );

    let created = json_out(&run(&bin, &project, &["new", "my-film", "--json"]));
    assert_eq!(
        (created["schema"].as_str(), created["file"].as_str()),
        (Some("motion-guide.new.v1"), Some("films/my-film.rs"))
    );
    let missing = run(&bin, &project, &["info", "my-film", "--json"]);
    json_error_alone(&missing, "setup.film-not-built", 3);
    lengthen_the_lens(&project);
    let bin = build(&project);

    let info = json_out(&run(&bin, &project, &["info", "my-film", "--json"]));
    assert_eq!(info["schema"], "motion-guide.info.v1");
    assert_eq!(
        (info["frames"].as_u64(), info["seconds"].as_f64()),
        (Some(96), Some(4.0))
    );
    assert_eq!(info["cuts"], serde_json::json!([48]));
    assert_eq!(info["shots"][1]["first"], 48);

    let render = json_out(&run(
        &bin,
        &project,
        &["render", "my-film", "--start=45", "--frames=5", "--json"],
    ));
    assert_eq!(render["schema"], "motion-guide.render.v1");
    assert_eq!(render["export"]["schema"], "motion-guide.export.v1");
    let mp4 = project.join(render["mp4"].as_str().unwrap());
    assert!(
        mp4.ends_with("renders/my-film/my-film-guide-f45-49.mp4"),
        "{}",
        mp4.display()
    );
    assert_eq!(render["export"]["mp4"]["sha256"], sha256(&mp4));
    parity::assert_stream(&mp4, 5);

    let stills = json_out(&run(
        &bin,
        &project,
        &["stills", render["mp4"].as_str().unwrap(), "--json"],
    ));
    assert_eq!(stills["schema"], "motion-guide.stills.v1");
    let frames: Vec<u64> = stills["stills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["frame"].as_u64().unwrap())
        .collect();
    assert_eq!(frames.iter().copied().min(), Some(45));
    assert_eq!(frames.iter().copied().max(), Some(49));
    for still in stills["stills"].as_array().unwrap() {
        assert_eq!(
            png_size(&project.join(still["file"].as_str().unwrap())),
            (1920, 1080)
        );
    }

    // Following a refusal's hint: the same render without --out succeeds.
    let out = "renders/fixed-name.mp4";
    assert!(
        run(
            &bin,
            &project,
            &["render", "my-film", "--shot=1", "--out", out, "--json"]
        )
        .status
        .success()
    );
    let refused = run(
        &bin,
        &project,
        &["render", "my-film", "--shot=1", "--out", out, "--json"],
    );
    json_error_alone(&refused, "refused.output-exists", 6);
    let retried = json_out(&run(
        &bin,
        &project,
        &["render", "my-film", "--shot=1", "--json"],
    ));
    assert!(
        retried["mp4"]
            .as_str()
            .unwrap()
            .ends_with("my-film-guide-shot01.mp4")
    );

    // Shot 2 of the custom film.
    let second_shot = json_out(&run(
        &bin,
        &project,
        &["render", "my-film", "--shot=2", "--json"],
    ));
    assert_eq!(second_shot["export"]["range"]["shot"], 2);
    assert_eq!(second_shot["export"]["range"]["first"], 48);
    parity::assert_stream(&project.join(second_shot["mp4"].as_str().unwrap()), 48);

    // The full film: hashed, with its export time, and its stills.
    let full = json_out(&run(&bin, &project, &["render", "my-film", "--json"]));
    let full_mp4 = project.join(full["mp4"].as_str().unwrap());
    assert!(full_mp4.ends_with("renders/my-film/my-film-guide.mp4"));
    assert_eq!(full["export"]["mp4"]["sha256"], sha256(&full_mp4));
    assert_eq!(full["export"]["range"]["frames"], 96);
    assert!(full["export"]["export_seconds"].as_f64().unwrap() > 0.0);
    parity::assert_stream(&full_mp4, 96);
    let full_stills = json_out(&run(
        &bin,
        &project,
        &["stills", full["mp4"].as_str().unwrap(), "--json"],
    ));
    assert_eq!(full_stills["stills"].as_array().unwrap().len(), 8);
    // The 50 mm lens of the film fills more of the frame than Starter's.
    let starter = json_out(&run(
        &bin,
        &project,
        &[
            "render",
            "--shot",
            "1",
            "--out",
            "renders/starter-wide.mp4",
            "--json",
        ],
    ));
    let (mine, theirs) = (
        parity::decode(&full_mp4),
        parity::decode(&project.join(starter["mp4"].as_str().unwrap())),
    );
    assert!(parity::ball(&mine[47]).0 > parity::ball(&theirs[47]).0 * 3 / 2);

    // A tampered MP4 is refused with a code and no stills; the original is accepted.
    let good = fs::read(&full_mp4).unwrap();
    let mut tampered = good.clone();
    tampered.push(0);
    fs::write(&full_mp4, &tampered).unwrap();
    let before = dir_names(&project.join("renders/my-film"));
    let refused = run(
        &bin,
        &project,
        &["stills", full["mp4"].as_str().unwrap(), "--json"],
    );
    json_error_alone(&refused, "render.verify-failed", 5);
    assert_eq!(dir_names(&project.join("renders/my-film")), before);
    fs::write(&full_mp4, good).unwrap();
    let accepted = run(
        &bin,
        &project,
        &["stills", full["mp4"].as_str().unwrap(), "--json"],
    );
    assert!(accepted.status.success(), "{}", stderr(&accepted));

    // Stills never write into a folder that exists, even an empty one.
    fs::create_dir(project.join("renders/taken")).unwrap();
    let refused = run(
        &bin,
        &project,
        &[
            "stills",
            full["mp4"].as_str().unwrap(),
            "--out",
            "renders/taken",
            "--json",
        ],
    );
    json_error_alone(&refused, "refused.output-exists", 6);
    assert!(dir_names(&project.join("renders/taken")).is_empty());

    let version = json_out(&run(&bin, &project, &["--version", "--json"]));
    assert_eq!(
        version["upstream"]["commit"],
        "59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d"
    );
}
