//! Intent: the parity gate holds the recorded upstream frames and fails a
//! renderer that is wrong.

mod common;

use common::{parity::*, require_ffmpeg};

// Intent: the recorded references are the upstream frames the gate relies
// on; they must satisfy the approved framing anchors themselves.
#[test]
fn the_recorded_reference_satisfies_the_framing_anchors() {
    require_ffmpeg();
    assert_framing(&reference());
}

// Intent: the gate rejects frames from the wrong moment.
#[test]
#[should_panic(expected = "mean difference")]
fn the_gate_rejects_frames_from_the_wrong_moment() {
    require_ffmpeg();
    let reference = reference();
    let late: Vec<_> = reference[10..].to_vec();
    assert_matches_reference(&late, &reference[..late.len()]);
}

// Intent: the committed picture is the one the capture record in
// tests/data/README.md describes (pinned upstream Metal renderer, not this
// crate). This is a digest comparison: it catches a changed picture, while
// the record's helper and engine hashes tie it to the capture itself.
#[test]
fn the_reference_picture_matches_its_capture_record() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let record = std::fs::read_to_string(data.join("README.md")).unwrap();
    assert!(
        record.contains("M5 Max"),
        "the capture record names no device"
    );
    for picture in [
        "starter-guide-192x108.png",
        "toolkit-guide-192x108.png",
        "alpine-guide-192x108.png",
        "alpine-clean-192x108.png",
        "alpine-wire-192x108.png",
        "alpine-depth-192x108.png",
        "alpine-ids-192x108.png",
    ] {
        let digest = common::sha256(&data.join(picture));
        assert!(
            record.contains(&format!("`{digest}`")),
            "{picture}'s digest {digest} is not in the capture record"
        );
    }
}
