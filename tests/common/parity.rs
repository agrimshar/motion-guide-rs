//! The Starter parity gate, shared by every renderer that claims to draw the
//! Starter film: the Stage 1 C++ export now, native Rust rendering later.
//! Intent: the approved port plan's checks (framing anchors at frames
//! 0/47/48/95, a more than 4x ball-area cut at 48, a mean absolute RGB
//! difference under 2 per downscaled frame, and one silent 1080p BT.709
//! stream of 96 frames at 1/24 s).

use super::probe;
use std::{
    path::Path,
    process::{Command, Stdio},
};

pub const W: usize = 192;
pub const H: usize = 108;
pub const FRAME: usize = W * H * 3;
// swscale's default conversion from yuv420p biases every channel by about
// -2.5/255; accurate_rnd and full_chroma_int remove it, so a mean difference
// measures the encode and not the decoder.
const DOWNSCALE: &str =
    "scale=192:108:flags=area+accurate_rnd+full_chroma_int:in_color_matrix=bt709";

fn frames(raw: Vec<u8>) -> Vec<Vec<u8>> {
    raw.chunks(FRAME).map(<[u8]>::to_vec).collect()
}

/// Decode an MP4 to 192 x 108 RGB frames.
pub fn decode(mp4: &Path) -> Vec<Vec<u8>> {
    let output = Command::new("ffmpeg")
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(mp4)
        .args([
            "-vf", DOWNSCALE, "-pix_fmt", "rgb24", "-f", "rawvideo", "pipe:1",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    frames(output.stdout)
}

/// The reference every renderer is compared with: the frames the pinned C++
/// Metal helper writes, piped straight into a plain FFmpeg command that does
/// not go through this crate, then decoded like the file under test so both
/// carry the same compression. `renderer` is the helper command with its
/// arguments; it must draw `frames` frames.
pub fn reference_from_renderer(
    renderer: &mut Command,
    fps: u32,
    frames: usize,
    scratch: &Path,
) -> Vec<Vec<u8>> {
    let mp4 = scratch.join("reference.mp4");
    let mut helper = renderer
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let encoder = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-nostdin",
            "-f",
            "rawvideo",
            "-pixel_format",
            "rgb24",
        ])
        .args([
            "-video_size",
            "1920x1080",
            "-framerate",
            &fps.to_string(),
            "-i",
            "pipe:0",
        ])
        .args([
            "-vf",
            "scale=out_color_matrix=bt709:flags=lanczos,format=yuv420p",
        ])
        .args(["-c:v", "libx264", "-preset", "fast", "-crf", "14"])
        .args([
            "-colorspace",
            "bt709",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
        ])
        .arg(&mp4)
        .stdin(Stdio::from(helper.stdout.take().unwrap()))
        .status()
        .unwrap();
    assert!(
        helper.wait().unwrap().success(),
        "reference renderer failed"
    );
    assert!(encoder.success(), "reference encoder failed");
    let decoded = decode(&mp4);
    assert_eq!(decoded.len(), frames, "reference frame count");
    decoded
}

/// Orange ball pixels: count and centroid on the 192 x 108 grid.
pub fn ball(frame: &[u8]) -> (usize, f64, f64) {
    let (mut x, mut y, mut count) = (0usize, 0usize, 0usize);
    for (i, px) in frame.chunks(3).enumerate() {
        let (r, g, b) = (px[0] as i32, px[1] as i32, px[2] as i32);
        if r > 115 && r > g + 40 && g > b + 6 && b < 105 {
            x += i % W;
            y += i / W;
            count += 1;
        }
    }
    let n = count.max(1) as f64;
    (count, x as f64 / n, y as f64 / n)
}

pub fn mean_abs_difference(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(p, q)| (*p as f64 - *q as f64).abs())
        .sum::<f64>()
        / a.len() as f64
}

/// One H.264 yuv420p BT.709 1920 x 1080 video stream, no audio, `frames`
/// frames at 24 fps, lasting exactly frames / 24 seconds: stream duration and
/// every presentation timestamp are checked as integers in the time base.
pub fn assert_stream(mp4: &Path, frames: usize) {
    let entries = "stream=codec_type,codec_name,pix_fmt,width,height,r_frame_rate,nb_read_frames,duration_ts,time_base,color_space,color_primaries,color_transfer";
    let streams = probe(mp4, entries)["streams"].as_array().unwrap().clone();
    assert_eq!(
        streams.len(),
        1,
        "expected one stream and no audio: {streams:?}"
    );
    let s = &streams[0];
    let text = |key: &str| s[key].as_str().unwrap_or_default().to_string();
    assert_eq!(
        [text("codec_type"), text("codec_name"), text("pix_fmt")],
        ["video", "h264", "yuv420p"]
    );
    assert_eq!(
        (s["width"].as_u64(), s["height"].as_u64()),
        (Some(1920), Some(1080))
    );
    assert_eq!(text("r_frame_rate"), "24/1");
    assert_eq!(text("nb_read_frames"), frames.to_string());
    for key in ["color_space", "color_primaries", "color_transfer"] {
        assert_eq!(text(key), "bt709", "{key}");
    }
    let time_base = text("time_base");
    let (num, den) = time_base.split_once('/').unwrap();
    let (num, den): (u32, u32) = (num.parse().unwrap(), den.parse().unwrap());
    assert!(num > 0 && den > 0, "invalid time base {time_base}");
    let (num, den) = (i128::from(num), i128::from(den));
    // ticks * num / den seconds == frames / 24, so a frame is den / (24 * num) ticks.
    let ticks = i128::from(s["duration_ts"].as_i64().unwrap());
    assert_eq!(
        ticks * num * 24,
        frames as i128 * den,
        "duration {ticks} ticks of {time_base}"
    );

    let packets = probe(mp4, "packet=pts")["packets"]
        .as_array()
        .unwrap()
        .clone();
    let mut pts: Vec<i128> = packets
        .iter()
        .map(|p| i128::from(p["pts"].as_i64().unwrap()))
        .collect();
    pts.sort();
    assert_eq!(pts.len(), frames);
    for (index, pts) in pts.iter().enumerate() {
        assert_eq!(
            pts * num * 24,
            index as i128 * den,
            "frame {index} presented at {pts} of {time_base}"
        );
    }
}

/// Upstream's reference ball positions at frames 0, 47, 48 and 95, and the
/// cut from the 34 mm Wide lens to the 41 mm Track lens at frame 48.
pub fn assert_framing(decoded: &[Vec<u8>]) {
    for (index, x, y) in [
        (0, 28.0, 66.0),
        (47, 154.0, 44.0),
        (48, 100.0, 31.0),
        (95, 98.0, 67.0),
    ] {
        let (count, bx, by) = ball(&decoded[index]);
        println!("framing: frame {index} ball at {bx:.1},{by:.1} ({count} px), expected {x},{y}");
        assert!(count > 150, "frame {index}: only {count} orange pixels");
        assert!(
            (bx - x).abs() < 4.0 && (by - y).abs() < 4.0,
            "frame {index}: ball at {bx:.1},{by:.1}"
        );
    }
    let (before, after) = (ball(&decoded[47]).0, ball(&decoded[48]).0);
    println!("framing: ball area frame 47 {before} px -> frame 48 {after} px");
    assert!(
        after > 4 * before,
        "ball area {before} -> {after} does not show the closer lens"
    );
}

/// In an export of frames 45..50, positions 2 and 3 are global frames 47 and
/// 48: the cut from the Wide lens to the closer Track lens.
pub fn assert_framing_across_cut(clip: &[Vec<u8>]) {
    let (before, after) = (ball(&clip[2]).0, ball(&clip[3]).0);
    println!("framing: ball area across the cut {before} px -> {after} px");
    assert!(
        after > 4 * before,
        "ball area {before} -> {after} across the cut"
    );
}

/// Every downscaled frame of `decoded` is within 2/255 on average of the
/// same frame of `reference`. Returns the worst frame's difference.
pub fn assert_matches_reference(decoded: &[Vec<u8>], reference: &[Vec<u8>]) -> f64 {
    assert_eq!(decoded.len(), reference.len(), "frame count");
    let mut worst = 0.0f64;
    for (index, (a, b)) in decoded.iter().zip(reference).enumerate() {
        let difference = mean_abs_difference(a, b);
        assert!(
            difference < 2.0,
            "frame {index}: mean difference {difference:.3}/255"
        );
        worst = worst.max(difference);
    }
    worst
}

/// The whole gate for the full 96-frame Starter export.
pub fn assert_full_starter(mp4: &Path, reference: &[Vec<u8>]) -> (Vec<Vec<u8>>, f64) {
    assert_stream(mp4, 96);
    let decoded = decode(mp4);
    assert_eq!(decoded.len(), 96);
    assert_framing(&decoded);
    let worst = assert_matches_reference(&decoded, reference);
    (decoded, worst)
}
