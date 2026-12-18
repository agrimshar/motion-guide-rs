//! Reading and judging ffprobe's description of an exported MP4.

use crate::error::{Error, Result};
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

pub const SHOW_ENTRIES: &str = "stream=codec_type,codec_name,pix_fmt,width,height,r_frame_rate,avg_frame_rate,nb_read_frames,duration,color_space,color_primaries,color_transfer";

pub fn parse(json: &str) -> Result<Vec<Stream>> {
    Ok(serde_json::from_str::<Probe>(json)?.streams)
}

/// Exactly one stream, and it is the video: a silent file has no audio track.
pub fn verify(streams: &[Stream], expected: Expected) -> Result<Stream> {
    let [stream] = streams else {
        let kinds: Vec<_> = streams.iter().map(|s| s.codec_type.as_str()).collect();
        return Err(Error::new(format!(
            "Expected one video stream, found {kinds:?}"
        )));
    };
    let rate = format!("{}/1", expected.fps);
    let duration: f64 = stream.duration.parse().unwrap_or(f64::NAN);
    let wanted = f64::from(expected.frames) / f64::from(expected.fps);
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
        (duration - wanted).abs() <= 1e-5,
        format!("duration {}", stream.duration),
    );
    for (label, value) in [
        ("color space", &stream.color_space),
        ("color primaries", &stream.color_primaries),
        ("color transfer", &stream.color_transfer),
    ] {
        require(value == "bt709", format!("{label} {value}"));
    }
    if problems.is_empty() {
        Ok(stream.clone())
    } else {
        Err(Error::new(format!(
            "Exported file does not match the request: {}",
            problems.join(", ")
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ffprobe's JSON for the pinned Starter export, as printed.
    const STARTER_VIDEO: &str = r#"{"streams":[{"codec_name":"h264","codec_type":"video","width":1920,"height":1080,"pix_fmt":"yuv420p","color_space":"bt709","color_transfer":"bt709","color_primaries":"bt709","r_frame_rate":"24/1","avg_frame_rate":"24/1","duration":"4.000000","nb_read_frames":"96"}]}"#;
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
            ("\"4.000000\"", "\"4.041667\"", "duration 4.041667"),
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
