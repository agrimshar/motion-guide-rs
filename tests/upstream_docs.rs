//! Intent: the plan keeps upstream's WHITEOUT.md and BENCHMARK.md word for
//! word in docs/upstream/, checked against the SHA-256 values upstream
//! publishes (kept in tests/data/upstream-docs.sha256), and keeps the MIT
//! notice and the upstream pin in the repository.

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
fn whiteout_and_benchmark_match_upstreams_published_digests() {
    let sums = published();
    let names: Vec<_> = sums.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(names, ["BENCHMARK.md", "WHITEOUT.md"]);
    for (digest, name) in sums {
        assert_eq!(
            sha256(&root("docs/upstream").join(&name)),
            digest,
            "docs/upstream/{name} differs from upstream"
        );
    }
}

#[test]
fn the_mit_notice_and_the_upstream_pin_stay_in_the_repository() {
    let license = fs::read_to_string(root("LICENSE")).unwrap();
    assert!(license.starts_with("MIT License\n\nCopyright (c) 2026 Chase AI"));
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
