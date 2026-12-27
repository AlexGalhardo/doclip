//! Verifies generated, imported, edited, split, and downloaded media files via `ffprobe`.

use std::os::windows::process::CommandExt as _;
use std::path::Path;
use std::process::Command;

use anyhow::{Context as _, Result, bail};
use serde_json::Value;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct MediaInfo {
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub has_video: bool,
    pub has_audio: bool,
    pub size_bytes: u64,
}

/// Probes `path` with `ffprobe` and returns its duration, video dimensions, stream presence, and file size.
pub fn probe(path: &Path) -> Result<MediaInfo> {
    let meta = std::fs::metadata(path)
        .with_context(|| format!("expected media file does not exist: {}", path.display()))?;
    if meta.len() == 0 {
        bail!("media file is empty: {}", path.display());
    }

    let ffprobe = std::env::var_os("DOCLIP_FFPROBE").unwrap_or_else(|| "ffprobe".into());
    let output = Command::new(&ffprobe)
        .args([
            "-v",
            "error",
            "-show_format",
            "-show_streams",
            "-of",
            "json",
        ])
        .arg(path)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .context("ffprobe is not available on PATH")?;

    if !output.status.success() {
        bail!(
            "ffprobe failed on {}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }

    parse_ffprobe_json(&String::from_utf8_lossy(&output.stdout), meta.len())
}

pub fn parse_ffprobe_json(raw: &str, size_bytes: u64) -> Result<MediaInfo> {
    let doc: Value = serde_json::from_str(raw).context("ffprobe did not return valid JSON")?;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut has_video = false;
    let mut has_audio = false;
    let mut stream_duration = 0.0f64;

    if let Some(streams) = doc.get("streams").and_then(Value::as_array) {
        for stream in streams {
            let kind = stream
                .get("codec_type")
                .and_then(Value::as_str)
                .unwrap_or("");
            if kind == "video" {
                has_video = true;
                width = stream.get("width").and_then(Value::as_u64).unwrap_or(0) as u32;
                height = stream.get("height").and_then(Value::as_u64).unwrap_or(0) as u32;
            } else if kind == "audio" {
                has_audio = true;
            }
            if let Some(d) = stream
                .get("duration")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<f64>().ok())
                && d > stream_duration
            {
                stream_duration = d;
            }
        }
    }

    let format_duration = doc
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    Ok(MediaInfo {
        duration_secs: if format_duration > 0.0 {
            format_duration
        } else {
            stream_duration
        },
        width,
        height,
        has_video,
        has_audio,
        size_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::parse_ffprobe_json;

    #[test]
    fn parses_video_and_audio_streams_from_ffprobe() {
        let json = r#"{
            "streams": [
                {"codec_type": "video", "width": 608, "height": 1080, "duration": "19.8"},
                {"codec_type": "audio", "duration": "20.0"}
            ],
            "format": {"duration": "20.05"}
        }"#;
        let info = parse_ffprobe_json(json, 1024).unwrap();
        assert!(info.has_video && info.has_audio);
        assert_eq!((info.width, info.height), (608, 1080));
        assert!((info.duration_secs - 20.05).abs() < 1e-6);
        assert_eq!(info.size_bytes, 1024);
    }
}
