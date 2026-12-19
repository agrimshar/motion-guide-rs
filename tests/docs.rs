//! Intent: the guides and the program cannot drift apart. The commands the
//! guides print parse, the help text equals docs/CLI.md, the error table
//! matches the program's codes and exit statuses, every link and anchor
//! resolves, and docs/UPSTREAM.md covers upstream's checksum list.

mod common;

use common::{CLI, slug};
use motion_guide::{
    cli::{self, Command, Topic},
    error::{CATALOG, Class},
    upstream,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command as Process,
};

fn root(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn read(path: &str) -> String {
    fs::read_to_string(root(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The guides this project wrote, as paths from the root.
const GUIDES: [&str; 12] = [
    "README.md",
    "AGENTS.md",
    "NOTICE.md",
    "PROMPT.txt",
    "films/README.md",
    "docs/SETUP.md",
    "docs/DIRECTING.md",
    "docs/WORKFLOW.md",
    "docs/CLI.md",
    "docs/UPSTREAM.md",
    "docs/upstream/README.md",
    "tests/data/README.md",
];

/// What the guides write where a person supplies a value.
const PLACEHOLDERS: [(&str, &str); 8] = [
    ("N", "2"),
    ("F", "0"),
    ("FILE.mp4", "renders/starter/starter-guide.mp4"),
    ("FILM", "starter"),
    ("NAME", "my-film"),
    ("COMMAND", "render"),
    ("TOPIC", "render"),
    ("FILE", "starter-guide.mp4"),
];

/// The arguments of a command written as `motion-guide ...` or
/// `target/release/motion-guide ...` or `cargo run --release -- ...`, if `text` is one, with each placeholder
/// replaced by a real value so the whole line is parsed.
fn arguments(text: &str) -> Option<Vec<String>> {
    let text = text.split(" # ").next()?.trim();
    let rest = text
        .strip_prefix("target/release/motion-guide ")
        .or_else(|| text.strip_prefix("cargo run --release -- "))
        .or_else(|| text.strip_prefix("motion-guide "))?;
    Some(
        rest.split_whitespace()
            .map(|word| {
                // One-letter placeholders match whole words only.
                PLACEHOLDERS
                    .iter()
                    .fold(word.to_string(), |word, (from, to)| {
                        if from.len() == 1 {
                            if word == *from { to.to_string() } else { word }
                        } else {
                            word.replace(from, to)
                        }
                    })
            })
            .collect(),
    )
}

/// Every command a guide shows, in a `sh` block or as inline code.
fn documented_commands(text: &str) -> Vec<Vec<String>> {
    let mut found = Vec::new();
    let mut fence: Option<bool> = None;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fence = match fence {
                Some(_) => None,
                None => Some(line.trim_start().starts_with("```sh")),
            };
            continue;
        }
        match fence {
            Some(true) => found.extend(arguments(line)),
            Some(false) => {}
            None => {
                for span in line.split('`').skip(1).step_by(2) {
                    found.extend(arguments(span));
                }
            }
        }
    }
    found
}

#[test]
fn every_command_the_guides_show_parses() {
    let mut count = 0;
    for guide in GUIDES {
        for args in documented_commands(&read(guide)) {
            if let Err(error) = cli::parse(args.clone()) {
                panic!("{guide}: `{}` does not parse: {error}", args.join(" "));
            }
            count += 1;
        }
    }
    // A broken extractor would find nothing and pass; the guides show dozens.
    assert!(count >= 30, "only {count} documented commands were found");
}

#[test]
fn the_command_extractor_reads_blocks_spans_and_comments() {
    let text = "```sh\ntarget/release/motion-guide info my-film # shots\nopen x.mp4\n```\nUse `motion-guide render --shot=2` or `motion-guide help COMMAND`.\n```text\nmotion-guide nonsense\n```\n";
    let found = documented_commands(text);
    assert_eq!(
        found,
        [
            vec!["info".to_string(), "my-film".to_string()],
            vec!["render".to_string(), "--shot=2".to_string()],
            vec!["help".to_string(), "render".to_string()],
        ]
    );
}

fn topic_block(cli_md: &str, topic: Topic) -> String {
    let marker = format!("<!-- help:{} -->\n```text\n", topic.name());
    let start = cli_md
        .find(&marker)
        .unwrap_or_else(|| panic!("docs/CLI.md has no block for {}", topic.name()))
        + marker.len();
    let length = cli_md[start..].find("```").expect("a closing fence");
    cli_md[start..start + length].to_string()
}

#[test]
fn help_equals_docs_cli_md_and_the_binary() {
    let cli_md = read("docs/CLI.md");
    for topic in Topic::ALL {
        let expected = cli::help_text(topic);
        assert_eq!(topic_block(&cli_md, topic), expected, "{}", topic.name());
        let mut spellings = vec![vec!["help", topic.name()]];
        if topic != Topic::Overview && topic != Topic::Errors {
            spellings.push(vec![topic.name(), "--help"]);
        }
        for args in spellings {
            let output = Process::new(CLI).args(&args).output().unwrap();
            assert!(output.status.success(), "{args:?}");
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                expected,
                "{args:?}"
            );
        }
    }
}

#[test]
fn error_codes_and_exit_statuses_match_docs_cli_md() {
    let cli_md = read("docs/CLI.md");
    for entry in &CATALOG {
        assert!(
            cli_md.contains(entry.name),
            "{} is not in docs/CLI.md",
            entry.name
        );
    }
    for class in Class::ALL {
        let row = format!("| {} | {} |", class.exit_status(), class.name());
        assert!(cli_md.contains(&row), "docs/CLI.md lacks the row {row}");
    }
    // Every code a guide mentions is a real one: a renamed code fails here.
    let known: Vec<&str> = CATALOG.iter().map(|e| e.name).collect();
    for guide in GUIDES {
        let text = read(guide);
        let mut rest = text.as_str();
        while let Some(at) = rest.find(['.']) {
            let before = &rest[..at];
            let word_start = before
                .rfind(|c: char| !c.is_ascii_lowercase())
                .map_or(0, |i| i + 1);
            let class = &before[word_start..];
            let after = &rest[at + 1..];
            let word_end = after
                .find(|c: char| !(c.is_ascii_lowercase() || c == '-'))
                .unwrap_or(after.len());
            let tail = &after[..word_end];
            if ["usage", "setup", "scene", "render", "refused"].contains(&class)
                && tail.contains('-')
            {
                let code = format!("{class}.{tail}");
                assert!(
                    known.contains(&code.as_str()),
                    "{guide} names the unknown code {code}"
                );
            }
            rest = after;
        }
    }
}

/// Heading anchors and explicit `<a name>` anchors of a Markdown file.
fn anchors(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        }
        if !in_fence && line.starts_with('#') {
            found.push(slug(line));
        }
        if let Some(name) = line.split("<a name=\"").nth(1) {
            found.extend(name.split('"').next().map(String::from));
        }
    }
    found
}

/// Every relative link in `text`, written in `guide`, that points at a missing
/// file or a heading the file does not have, and how many links were checked.
fn broken_links(guide: &str, text: &str) -> (Vec<String>, usize) {
    let (mut broken, mut checked) = (Vec::new(), 0);
    let folder = root(guide).parent().unwrap().to_path_buf();
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        }
        if in_fence {
            continue;
        }
        for target in line.split("](").skip(1) {
            let target = target.split(')').next().unwrap();
            if target.starts_with("http") || target.starts_with("mailto:") {
                continue;
            }
            checked += 1;
            let (file, anchor) = target.split_once('#').unwrap_or((target, ""));
            let linked = if file.is_empty() {
                root(guide)
            } else {
                folder.join(file)
            };
            if !linked.exists() {
                broken.push(format!("{guide} links to missing {target}"));
            } else if !anchor.is_empty()
                && !anchors(&fs::read_to_string(&linked).unwrap())
                    .iter()
                    .any(|a| a == anchor)
            {
                broken.push(format!(
                    "{guide} links to {target}, which has no such heading"
                ));
            }
        }
    }
    (broken, checked)
}

#[test]
fn every_link_and_anchor_in_the_guides_resolves() {
    let mut checked = 0;
    for guide in GUIDES.iter().filter(|g| g.ends_with(".md")) {
        let (broken, count) = broken_links(guide, &read(guide));
        assert!(broken.is_empty(), "{broken:?}");
        checked += count;
    }
    assert!(checked >= 60, "only {checked} links were checked");
}

// Intent: the drift checks can fail. A mistyped option in a documented stills
// command and a link to a missing file or heading are both found.
#[test]
fn a_mistyped_command_and_a_broken_link_are_caught() {
    let text = "```sh\ntarget/release/motion-guide stills FILE.mp4 --oot folder\n```\n";
    let commands = documented_commands(text);
    assert_eq!(commands.len(), 1);
    assert!(cli::parse(commands[0].clone()).is_err());
    let cargo =
        documented_commands("```sh\ncargo run --release -- stills FILE.mp4 --oot folder\n```\n");
    assert_eq!(cargo.len(), 1);
    assert!(cli::parse(cargo[0].clone()).is_err());
    let good = documented_commands("`motion-guide stills FILE.mp4 --out folder`");
    assert!(cli::parse(good[0].clone()).is_ok());

    let (broken, checked) = broken_links(
        "docs/upstream/README.md",
        "[a](nowhere.md) [b](../UPSTREAM.md#no-such-heading) [c](../UPSTREAM.md)",
    );
    assert_eq!((broken.len(), checked), (2, 3), "{broken:?}");
}

// Intent: the plan's docs/UPSTREAM.md lists every upstream file, its status
// and a link to the original at the pinned commit.
#[test]
fn upstream_md_covers_every_file_in_upstreams_checksum_list() {
    let sums = read("tests/data/upstream-sha256sums.txt");
    let mut paths: Vec<&str> = sums
        .lines()
        .map(|line| line.split_once("  ").expect("digest and path").1)
        .collect();
    // The list does not name itself; upstream has the file.
    paths.push("SHA256SUMS.txt");
    assert_eq!(paths.len(), 28);
    let page = read("docs/UPSTREAM.md");
    let statuses = [
        "kept word for word",
        "adapted",
        "replaced",
        "ported",
        "not carried",
        "not ported yet",
        "kept as test data",
    ];
    for path in paths {
        let original = format!(
            "https://github.com/cth9191/cpp-motion-guide/blob/{}/{}",
            upstream::COMMIT,
            path.replace(' ', "%20")
        );
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("| [`{path}`]({original})")))
            .unwrap_or_else(|| panic!("docs/UPSTREAM.md has no row linking {path} at the pin"));
        let status = row.split(" | ").nth(1).unwrap();
        assert!(statuses.contains(&status), "{path}: status {status:?}");
    }
}

#[test]
fn every_adapted_guide_is_credited_and_listed_in_the_notice() {
    let notice = read("NOTICE.md");
    for guide in [
        "README.md",
        "docs/SETUP.md",
        "docs/DIRECTING.md",
        "docs/WORKFLOW.md",
        "PROMPT.txt",
    ] {
        assert!(
            notice.contains(&format!("`{guide}`")),
            "NOTICE.md omits {guide}"
        );
        let text = read(guide);
        assert!(
            text.contains("Adapted from") && text.contains("Chase AI"),
            "{guide} does not credit its original"
        );
    }
}

#[test]
fn agents_md_is_the_one_source_for_agents() {
    assert_eq!(read("CLAUDE.md"), "@AGENTS.md\n");
    let agents = read("AGENTS.md");
    let mut tests: Vec<String> = fs::read_dir(root("tests"))
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".rs"))
        .collect();
    tests.sort();
    for name in tests {
        assert!(
            agents.contains(&format!("`{name}`")),
            "AGENTS.md omits tests/{name}"
        );
    }
    assert!(!agents.contains("--renderer"));
}

#[test]
fn the_version_names_the_upstream_pin() {
    let output = Process::new(CLI)
        .args(["--version", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["schema"], "motion-guide.version.v1");
    assert_eq!(value["upstream"]["commit"], upstream::COMMIT);
    assert_eq!(value["version"], env!("CARGO_PKG_VERSION"));
    let text = Process::new(CLI).arg("--version").output().unwrap();
    assert!(String::from_utf8_lossy(&text.stdout).contains(&upstream::COMMIT[..7]));
    assert!(matches!(
        cli::parse(["--version".to_string()]).unwrap().command,
        Command::Version
    ));
}
