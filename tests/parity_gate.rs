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

// Intent: the gate must fail a renderer that is wrong: // another lens or the wrong moment is rejected.
#[test]
#[should_panic(expected = "mean difference")]
fn the_gate_rejects_frames_from_the_wrong_moment() {
    require_ffmpeg();
    let reference = reference();
    let late: Vec<_> = reference[10..].to_vec();
    assert_matches_reference(&late, &reference[..late.len()]);
}
