//! Intent: the plan keeps upstream's WHITEOUT.md and BENCHMARK.md word for
//! word in docs/upstream/ and the complete MIT license in LICENSE, each checked
//! against the SHA-256 values upstream publishes (kept in
//! tests/data/upstream-docs.sha256), and keeps the upstream pin in the notice.

mod common;

use common::{CLI, sha256};
use motion_guide::upstream;
use std::{fs, path::Path, process::Command};

fn root(path: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn published() -> Vec<(String, String)> {
    let sums = fs::read_to_string(root("tests/data/upstream-docs.sha256")).unwrap();
    sums.lines()
        .map(|line| {
            let (digest, name) = line.split_once("  ").unwrap();
            (digest.to_string(), name.to_string())
        })
        .collect()
}

#[test]
fn the_kept_upstream_files_match_upstreams_published_digests() {
    let sums = published();
    let names: Vec<_> = sums.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(names, ["BENCHMARK.md", "WHITEOUT.md", "LICENSE"]);
    for (digest, name) in sums {
        let file = match name.as_str() {
            "LICENSE" => root("LICENSE"),
            _ => root("docs/upstream").join(&name),
        };
        assert_eq!(sha256(&file), digest, "{name} differs from upstream");
    }
}

/// GitHub's anchor for a heading: lowercase, spaces to hyphens, punctuation dropped.
fn slug(heading: &str) -> String {
    heading
        .trim_start_matches('#')
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

// Intent: moving the guides must not break their relative links, so each one
// resolves to a file here and, with an anchor, to a heading in it.
#[test]
fn the_relative_links_of_the_kept_guides_resolve() {
    let folder = root("docs/upstream");
    for name in ["WHITEOUT.md", "BENCHMARK.md"] {
        let text = fs::read_to_string(folder.join(name)).unwrap();
        for target in text.split("](").skip(1) {
            let target = target.split(')').next().unwrap();
            if target.starts_with("http") {
                continue;
            }
            let (file, anchor) = target.split_once('#').unwrap_or((target, ""));
            let file = if file.is_empty() { name } else { file };
            let linked = fs::read_to_string(folder.join(file))
                .unwrap_or_else(|_| panic!("{name} links to missing {file}"));
            assert!(
                anchor.is_empty()
                    || linked
                        .lines()
                        .any(|line| line.starts_with('#') && slug(line) == anchor),
                "{name} links to {file}#{anchor}, which has no such heading"
            );
        }
    }
}

#[test]
fn the_notice_names_the_upstream_pin() {
    let notice = fs::read_to_string(root("NOTICE.md")).unwrap();
    assert!(notice.contains(upstream::COMMIT));
    assert!(notice.contains(upstream::REPOSITORY));
}

// Intent: the C++ renderer's options fail with an error saying it was
// removed, through the real binary, and do no work.
#[test]
fn the_removed_cpp_options_fail_through_the_binary() {
    for args in [
        &["render", "--renderer", "cpp"][..],
        &["render", "--helper", "h"],
        &["render", "--cache-dir", "c"],
        &["doctor", "--renderer", "cpp"],
        &["info", "--renderer", "native"],
    ] {
        let output = Command::new(CLI).args(args).output().unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{args:?} was accepted");
        assert!(error.contains("removed with the C++ renderer"), "{error}");
        assert!(output.stdout.is_empty(), "{args:?} printed output");
    }
}
