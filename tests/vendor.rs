//! Intent: the plan says to retain the complete 2026 Chase AI MIT notice and
//! the upstream pin, and to leave upstream sources untouched.

use motion_guide::{helper, vendor};
use std::{fs, path::Path};

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn vendored_source_matches_the_pinned_checksums() {
    assert_eq!(
        vendor::mismatches(&helper::vendor_dir()).unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn a_changed_or_missing_upstream_file_is_named() {
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("vendor-copy-{}", std::process::id()));
    copy_tree(&helper::vendor_dir(), &root);
    fs::write(root.join("engine/api.hpp"), "// edited").unwrap();
    fs::remove_file(root.join("films/starter/film.cpp")).unwrap();
    let mut bad = vendor::mismatches(&root).unwrap();
    bad.sort();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(bad, ["engine/api.hpp", "films/starter/film.cpp"]);
}

/// Intent: the pin must mean what doctor says; dropping a row from the
/// checksum list must not let a changed source pass.
#[test]
fn a_checksum_list_with_a_row_removed_is_rejected() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("vendor-manifest-{}", std::process::id()));
    copy_tree(&helper::vendor_dir(), &root);
    fs::write(root.join("engine/api.hpp"), "// edited").unwrap();
    let sums = fs::read_to_string(root.join("SHA256SUMS.txt")).unwrap();
    let without_row: String = sums
        .lines()
        .filter(|l| !l.ends_with(" engine/api.hpp"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(sums, without_row);
    fs::write(root.join("SHA256SUMS.txt"), without_row).unwrap();
    let bad = vendor::mismatches(&root).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(bad, ["SHA256SUMS.txt"]);
}

#[test]
fn the_complete_mit_notice_and_pin_are_kept() {
    let ours = fs::read_to_string(helper::source_root().join("LICENSE")).unwrap();
    let upstream = fs::read_to_string(helper::vendor_dir().join("LICENSE")).unwrap();
    assert_eq!(ours, upstream);
    assert!(ours.contains("Copyright (c) 2026 Chase AI"));
    assert!(ours.contains("THE SOFTWARE IS PROVIDED \"AS IS\""));
    let notice = fs::read_to_string(helper::source_root().join("NOTICE.md")).unwrap();
    assert!(notice.contains(vendor::UPSTREAM_COMMIT));
    assert!(notice.contains(vendor::UPSTREAM_REPOSITORY));
}
