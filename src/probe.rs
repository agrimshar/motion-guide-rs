//! Reading and judging ffprobe's description of an exported MP4.

use crate::error::{Code, Error, Result};
use serde::{Deserialize, Serialize};

/// ffprobe prints most numbers as strings; they are kept as printed so the
/// sidecar shows what the probe said.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Stream {
    pub codec_type: String,
    #[serde(default)]
    pub codec_name: String,
    #[serde(default)]
    pub pix_fmt: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub r_frame_rate: String,
    #[serde(default)]
    pub avg_frame_rate: String,
    #[serde(default)]
    pub nb_read_frames: String,
    #[serde(default)]
    pub duration: String,
    /// Exact length in `time_base` ticks; `duration` is only its rounding.
    #[serde(default)]
    pub duration_ts: i64,
    #[serde(default)]
    pub time_base: String,
    #[serde(default)]
    pub color_space: String,
    #[serde(default)]
    pub color_primaries: String,
    #[serde(default)]
    pub color_transfer: String,
}

#[derive(Deserialize)]
struct Probe {
    streams: Vec<Stream>,
}

/// What an export of `frames` frames at `fps` must look like.
#[derive(Debug, Clone, Copy)]
pub struct Expected {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub frames: u32,
}

pub const SHOW_ENTRIES: &str = "stream=codec_type,codec_name,pix_fmt,width,height,r_frame_rate,avg_frame_rate,nb_read_frames,duration,duration_ts,time_base,color_space,color_primaries,color_transfer";

pub fn parse(json: &str) -> Result<Vec<Stream>> {
    Ok(serde_json::from_str::<Probe>(json)?.streams)
}

/// duration_ts * num / den seconds equals frames / fps, in integers.
fn lasts_exactly(stream: &Stream, expected: Expected) -> bool {
    let Some((num, den)) = stream.time_base.split_once('/') else {
        return false;
    };
    // u32 bounds keep every product below in i128 and refuse 0/0 or negatives.
    let (Ok(num), Ok(den)) = (num.parse::<u32>(), den.parse::<u32>()) else {
        return false;
    };
    if num == 0 || den == 0 {
        return false;
    }
    let (num, den) = (i128::from(num), i128::from(den));
    i128::from(stream.duration_ts) * num * i128::from(expected.fps)
        == i128::from(expected.frames) * den
}

/// Exactly one stream, and it is the video: a silent file has no audio track.
pub fn verify(streams: &[Stream], expected: Expected) -> Result<Stream> {
    let [stream] = streams else {
        let kinds: Vec<_> = streams.iter().map(|s| s.codec_type.as_str()).collect();
        return Err(Error::coded(
            Code::VerifyFailed,
            format!("Expected one video stream, found {kinds:?}"),
        ));
    };
    let rate = format!("{}/1", expected.fps);
    let mut problems = Vec::new();
    let mut require = |ok: bool, what: String| {
        if !ok {
            problems.push(what);
        }
    };
    require(
        stream.codec_type == "video",
        format!("stream is {}", stream.codec_type),
    );
    require(
        stream.codec_name == "h264",
        format!("codec {}", stream.codec_name),
    );
    require(
        stream.pix_fmt == "yuv420p",
        format!("pixel format {}", stream.pix_fmt),
    );
    require(
        (stream.width, stream.height) == (expected.width, expected.height),
        format!("size {}x{}", stream.width, stream.height),
    );
    require(
        stream.r_frame_rate == rate,
        format!("frame rate {}", stream.r_frame_rate),
    );
    require(
        stream.avg_frame_rate == rate,
        format!("average frame rate {}", stream.avg_frame_rate),
    );
    require(
        stream.nb_read_frames == expected.frames.to_string(),
        format!("{} decoded frames", stream.nb_read_frames),
    );
    require(
        lasts_exactly(stream, expected),
        format!(
            "duration {} ({} ticks of {})",
            stream.duration, stream.duration_ts, stream.time_base
        ),
    );
    let only_structure_ok = problems.is_empty();
    let mut colour = Vec::new();
    for (label, value) in [
        ("color space", &stream.color_space),
        ("color primaries", &stream.color_primaries),
        ("color transfer", &stream.color_transfer),
    ] {
        if value != "bt709" {
            colour.push(format!(
                "{label} {}",
                if value.is_empty() { "missing" } else { value }
            ));
        }
    }
    problems.extend(colour.iter().cloned());
    if problems.is_empty() {
        return Ok(stream.clone());
    }
    let message = format!(
        "Exported file does not match the request: {}",
        problems.join(", ")
    );
    // Colour tags alone point at the FFmpeg build, not at the film or the
    // renderer, so they get their own code and next step.
    let code = if only_structure_ok {
        Code::FfmpegColourUntagged
    } else {
        Code::VerifyFailed
    };
    Err(Error::coded(code, message))
}

#[cfg(test)]
mod tests {
    use super::*;

    // ffprobe's JSON for the pinned Starter export, as printed.
    const STARTER_VIDEO: &str = r#"{"streams":[{"codec_name":"h264","codec_type":"video","width":1920,"height":1080,"pix_fmt":"yuv420p","color_space":"bt709","color_transfer":"bt709","color_primaries":"bt709","r_frame_rate":"24/1","avg_frame_rate":"24/1","duration":"4.000000","duration_ts":49152,"time_base":"1/12288","nb_read_frames":"96"}]}"#;
    const EXPECTED: Expected = Expected {
        width: 1920,
        height: 1080,
        fps: 24,
        frames: 96,
    };

    fn verify_with(edit: impl Fn(&str) -> String) -> Result<Stream> {
        verify(&parse(&edit(STARTER_VIDEO)).unwrap(), EXPECTED)
    }

    #[test]
    fn accepts_the_starter_export() {
        assert_eq!(verify_with(str::to_string).unwrap().nb_read_frames, "96");
    }

    #[test]
    fn rejects_each_mismatch_by_name() {
        let cases = [
            ("\"96\"", "\"95\"", "95 decoded frames"),
            (
                "49152",
                "49664",
                "duration 4.000000 (49664 ticks of 1/12288)",
            ),
            ("\"1/12288\"", "\"1/12000\"", "ticks of 1/12000"),
            ("\"1/12288\"", "\"12288\"", "ticks of 12288"),
            (
                "49152,\"time_base\":\"1/12288\"",
                "0,\"time_base\":\"0/0\"",
                "ticks of 0/0",
            ),
            ("\"1/12288\"", "\"-1/-12288\"", "ticks of -1/-12288"),
            (
                "\"1/12288\"",
                "\"1/99999999999999\"",
                "ticks of 1/99999999999999",
            ),
            ("\"yuv420p\"", "\"yuv444p\"", "pixel format yuv444p"),
            ("1080", "720", "size 1920x720"),
            ("\"24/1\",\"avg", "\"25/1\",\"avg", "frame rate 25/1"),
            (
                "\"color_space\":\"bt709\"",
                "\"color_space\":\"smpte170m\"",
                "color space smpte170m",
            ),
            ("\"h264\"", "\"hevc\"", "codec hevc"),
        ];
        for (from, to, message) in cases {
            let error = verify_with(|json| json.replacen(from, to, 1))
                .unwrap_err()
                .to_string();
            assert!(error.contains(message), "{from}: {error}");
        }
    }

    // Intent: missing colour tags alone name the FFmpeg build, as the 9.1
    // static build that omits primaries and transfer needs; any other
    // mismatch stays a plain verification failure.
    #[test]
    fn untagged_colour_is_its_own_error_unless_something_else_is_wrong_too() {
        let untagged = |json: &str| {
            json.replace(
                ",\"color_transfer\":\"bt709\",\"color_primaries\":\"bt709\"",
                "",
            )
        };
        let error = verify(&parse(&untagged(STARTER_VIDEO)).unwrap(), EXPECTED).unwrap_err();
        assert_eq!(error.code(), Code::FfmpegColourUntagged);
        assert!(
            error
                .to_string()
                .contains("color primaries missing, color transfer missing"),
            "{error}"
        );

        let also_wrong = untagged(STARTER_VIDEO).replace("1080", "720");
        let error = verify(&parse(&also_wrong).unwrap(), EXPECTED).unwrap_err();
        assert_eq!(error.code(), Code::VerifyFailed);
    }

    #[test]
    fn rejects_an_audio_track_and_an_empty_file() {
        let audio = r#"{"streams":[{"codec_type":"video"},{"codec_type":"audio"}]}"#;
        let error = verify(&parse(audio).unwrap(), EXPECTED)
            .unwrap_err()
            .to_string();
        assert!(error.contains("[\"video\", \"audio\"]"), "{error}");
        assert!(verify(&[], EXPECTED).is_err());
    }
}
