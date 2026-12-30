//! Media conversion and compression pipelines powered by `ffmpeg`.
//!
//! Covers video transcoding (MP4/WebM/MKV/MOV), audio conversion (MP3/WAV/FLAC/Opus/AAC)
//! with optional EBU R128 loudness normalization (`-16 LUFS`, single-pass or two-pass),
//! two-pass palette-optimized Video-to-GIF conversion, and preset-based video compression.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::media::MediaTools;

#[cfg(windows)]
use std::os::windows::process::CommandExt as _;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Target integrated loudness in LUFS for EBU R128 audio normalization.
pub const LOUDNESS_TARGET_LUFS: f64 = -16.0;
/// Maximum allowed GIF duration in seconds.
pub const MAX_GIF_SECONDS: f64 = 15.0;
/// Minimum allowed GIF frame rate.
pub const MIN_GIF_FPS: u32 = 1;
/// Maximum allowed GIF frame rate.
pub const MAX_GIF_FPS: u32 = 30;
/// Minimum allowed GIF width in pixels.
pub const MIN_GIF_WIDTH: u32 = 64;
/// Maximum allowed GIF width in pixels.
pub const MAX_GIF_WIDTH: u32 = 1280;

/// Errors returned by media conversion operations.
#[derive(Debug, Error)]
pub enum ConvertError {
    #[error("ffmpeg binary not found; install FFmpeg or configure its path in Settings")]
    FfmpegMissing,
    #[error("input file does not exist: {0}")]
    InputMissing(String),
    #[error("invalid conversion option: {0}")]
    InvalidOption(String),
    #[error("ffmpeg exited with status {code}: {detail}")]
    FfmpegFailed { code: i32, detail: String },
    #[error("failed to invoke ffmpeg: {0}")]
    Io(#[from] std::io::Error),
}

/// Supported output containers for video conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoOutputFormat {
    #[default]
    Mp4,
    Webm,
    Mkv,
    Mov,
}

impl VideoOutputFormat {
    /// File extension without leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Webm => "webm",
            Self::Mkv => "mkv",
            Self::Mov => "mov",
        }
    }

    /// Parses a format string (case-insensitive).
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "mp4" => Some(Self::Mp4),
            "webm" => Some(Self::Webm),
            "mkv" => Some(Self::Mkv),
            "mov" => Some(Self::Mov),
            _ => None,
        }
    }
}

/// Supported video codecs for transcoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoCodec {
    #[default]
    H264,
    H265,
    Vp9,
    Av1,
    Copy,
}

impl VideoCodec {
    /// FFmpeg `-c:v` encoder name.
    #[must_use]
    pub const fn ffmpeg_encoder(self) -> &'static str {
        match self {
            Self::H264 => "libx264",
            Self::H265 => "libx265",
            Self::Vp9 => "libvpx-vp9",
            Self::Av1 => "libsvtav1",
            Self::Copy => "copy",
        }
    }

    /// Parses a codec string (case-insensitive).
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "h264" | "libx264" | "avc" => Some(Self::H264),
            "h265" | "hevc" | "libx265" => Some(Self::H265),
            "vp9" | "libvpx-vp9" => Some(Self::Vp9),
            "av1" | "libsvtav1" => Some(Self::Av1),
            "copy" => Some(Self::Copy),
            _ => None,
        }
    }
}

/// Supported audio codecs when transcoding video.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoAudioCodec {
    #[default]
    Aac,
    Opus,
    Mp3,
    Flac,
    Copy,
    Mute,
}

impl VideoAudioCodec {
    /// Parses an audio codec string (case-insensitive).
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "aac" => Some(Self::Aac),
            "opus" | "libopus" => Some(Self::Opus),
            "mp3" | "libmp3lame" => Some(Self::Mp3),
            "flac" => Some(Self::Flac),
            "copy" => Some(Self::Copy),
            "mute" | "none" => Some(Self::Mute),
            _ => None,
        }
    }
}

/// Request parameters for converting a video file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoConvertRequest {
    pub input: PathBuf,
    pub output: PathBuf,
    pub format: VideoOutputFormat,
    pub video_codec: VideoCodec,
    pub audio_codec: VideoAudioCodec,
    /// Constant Rate Factor (`14..=45`); `None` selects codec default (`23` for H.264, `28` for H.265/VP9/AV1).
    pub crf: Option<u8>,
    /// Optional maximum height in pixels (e.g. `480`, `720`, `1080`, `2160`); width scales proportionally.
    pub max_height: Option<u32>,
    /// Optional output frame rate (`1..=120`).
    pub fps: Option<u32>,
    /// Optional audio bitrate in kbps (`64..=320`).
    pub audio_bitrate_kbps: Option<u32>,
}

/// Output summary of a completed video conversion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertOutput {
    pub output_path: PathBuf,
    pub input_bytes: u64,
    pub output_bytes: u64,
}

/// Validates and builds `ffmpeg` arguments for [`VideoConvertRequest`].
///
/// # Errors
/// Returns [`ConvertError::InvalidOption`] when codec/container combinations or numeric bounds are invalid.
pub fn build_video_convert_args(req: &VideoConvertRequest) -> Result<Vec<String>, ConvertError> {
    // WebM strictly supports VP9/AV1 video and Opus/Mute audio (or Copy).
    if req.format == VideoOutputFormat::Webm {
        if matches!(req.video_codec, VideoCodec::H264 | VideoCodec::H265) {
            return Err(ConvertError::InvalidOption(
                "WebM container requires VP9, AV1, or Copy video codec".to_owned(),
            ));
        }
        if matches!(
            req.audio_codec,
            VideoAudioCodec::Aac | VideoAudioCodec::Mp3 | VideoAudioCodec::Flac
        ) {
            return Err(ConvertError::InvalidOption(
                "WebM container requires Opus, Copy, or Mute audio".to_owned(),
            ));
        }
    }

    if let Some(crf) = req.crf
        && !(14..=51).contains(&crf)
    {
        return Err(ConvertError::InvalidOption(format!(
            "CRF must be between 14 and 51 (got {crf})"
        )));
    }
    if let Some(h) = req.max_height
        && !(144..=4320).contains(&h)
    {
        return Err(ConvertError::InvalidOption(format!(
            "max height must be between 144 and 4320 (got {h})"
        )));
    }
    if let Some(fps) = req.fps
        && !(1..=120).contains(&fps)
    {
        return Err(ConvertError::InvalidOption(format!(
            "FPS must be between 1 and 120 (got {fps})"
        )));
    }
    if req.video_codec == VideoCodec::Copy && (req.max_height.is_some() || req.fps.is_some()) {
        return Err(ConvertError::InvalidOption(
            "cannot scale resolution or change FPS when video codec is Copy".to_owned(),
        ));
    }

    let mut args = vec![
        "-y".to_owned(),
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-i".to_owned(),
        req.input.to_string_lossy().into_owned(),
        "-map".to_owned(),
        "0:v:0?".to_owned(),
        "-map".to_owned(),
        "0:a:0?".to_owned(),
    ];

    args.push("-c:v".to_owned());
    args.push(req.video_codec.ffmpeg_encoder().to_owned());

    let default_crf = match req.video_codec {
        VideoCodec::H264 => 23,
        VideoCodec::H265 => 28,
        VideoCodec::Vp9 => 32,
        VideoCodec::Av1 => 34,
        VideoCodec::Copy => 0,
    };
    let crf = req.crf.unwrap_or(default_crf);

    match req.video_codec {
        VideoCodec::H264 => {
            args.extend([
                "-preset".to_owned(),
                "medium".to_owned(),
                "-crf".to_owned(),
                crf.to_string(),
                "-pix_fmt".to_owned(),
                "yuv420p".to_owned(),
            ]);
        }
        VideoCodec::H265 => {
            args.extend([
                "-preset".to_owned(),
                "medium".to_owned(),
                "-crf".to_owned(),
                crf.to_string(),
                "-tag:v".to_owned(),
                "hvc1".to_owned(),
                "-pix_fmt".to_owned(),
                "yuv420p".to_owned(),
            ]);
        }
        VideoCodec::Vp9 => {
            args.extend([
                "-crf".to_owned(),
                crf.to_string(),
                "-b:v".to_owned(),
                "0".to_owned(),
                "-row-mt".to_owned(),
                "1".to_owned(),
            ]);
        }
        VideoCodec::Av1 => {
            args.extend([
                "-crf".to_owned(),
                crf.to_string(),
                "-preset".to_owned(),
                "6".to_owned(),
            ]);
        }
        VideoCodec::Copy => {}
    }

    if let Some(max_h) = req.max_height {
        // Scale down only (never upscale), keeping width divisible by 2.
        args.extend(["-vf".to_owned(), format!("scale=-2:'min({max_h},ih)'")]);
    }

    if let Some(fps) = req.fps {
        args.extend(["-r".to_owned(), fps.to_string()]);
    }

    let bitrate = req.audio_bitrate_kbps.unwrap_or(192).clamp(64, 320);
    match req.audio_codec {
        VideoAudioCodec::Aac => {
            args.extend([
                "-c:a".to_owned(),
                "aac".to_owned(),
                "-b:a".to_owned(),
                format!("{bitrate}k"),
            ]);
        }
        VideoAudioCodec::Opus => {
            args.extend([
                "-c:a".to_owned(),
                "libopus".to_owned(),
                "-b:a".to_owned(),
                format!("{}k", bitrate.clamp(64, 256)),
            ]);
        }
        VideoAudioCodec::Mp3 => {
            args.extend([
                "-c:a".to_owned(),
                "libmp3lame".to_owned(),
                "-b:a".to_owned(),
                format!("{bitrate}k"),
            ]);
        }
        VideoAudioCodec::Flac => {
            args.extend(["-c:a".to_owned(), "flac".to_owned()]);
        }
        VideoAudioCodec::Copy => {
            args.extend(["-c:a".to_owned(), "copy".to_owned()]);
        }
        VideoAudioCodec::Mute => {
            args.push("-an".to_owned());
        }
    }

    if matches!(req.format, VideoOutputFormat::Mp4 | VideoOutputFormat::Mov) {
        args.extend(["-movflags".to_owned(), "+faststart".to_owned()]);
    }

    args.push(req.output.to_string_lossy().into_owned());
    Ok(args)
}

/// Converts a video file using `ffmpeg`.
///
/// # Errors
/// Returns [`ConvertError`] if `ffmpeg` is unavailable, options are invalid, or encoding fails.
pub fn convert_video(
    tools: &MediaTools,
    req: &VideoConvertRequest,
) -> Result<ConvertOutput, ConvertError> {
    let ffmpeg = require_ffmpeg(tools)?;
    ensure_input(&req.input)?;
    ensure_parent_dir(&req.output)?;
    let args = build_video_convert_args(req)?;
    let input_bytes = fs::metadata(&req.input)?.len();
    run_ffmpeg(&ffmpeg, &args)?;
    let output_bytes = fs::metadata(&req.output)?.len();
    Ok(ConvertOutput {
        output_path: req.output.clone(),
        input_bytes,
        output_bytes,
    })
}

/// Supported output formats for audio conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioOutputFormat {
    #[default]
    Mp3,
    Wav,
    Flac,
    Opus,
    Aac,
}

impl AudioOutputFormat {
    /// File extension without leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::Wav => "wav",
            Self::Flac => "flac",
            Self::Opus => "opus",
            Self::Aac => "m4a",
        }
    }

    /// Parses an audio format string (case-insensitive).
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "mp3" => Some(Self::Mp3),
            "wav" => Some(Self::Wav),
            "flac" => Some(Self::Flac),
            "opus" | "ogg" => Some(Self::Opus),
            "aac" | "m4a" => Some(Self::Aac),
            _ => None,
        }
    }
}

/// Channel layout selection for audio conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioChannels {
    #[default]
    Original,
    Mono,
    Stereo,
}

/// EBU R128 loudness normalization mode (`-16 LUFS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoudnessMode {
    #[default]
    Off,
    SinglePass,
    TwoPass,
}

/// Request parameters for audio conversion or audio extraction from video.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConvertRequest {
    pub input: PathBuf,
    pub output: PathBuf,
    pub format: AudioOutputFormat,
    /// Bitrate in kbps for lossy codecs (`64..=320`).
    pub bitrate_kbps: Option<u32>,
    /// Optional sample rate in Hz (`8000`, `16000`, `22050`, `44100`, `48000`).
    pub sample_rate: Option<u32>,
    pub channels: AudioChannels,
    pub loudness: LoudnessMode,
}

/// Measured EBU R128 stats parsed from FFmpeg's `loudnorm` pass-1 JSON report.
#[derive(Debug, Clone, PartialEq)]
pub struct LoudnormStats {
    pub measured_i: String,
    pub measured_lra: String,
    pub measured_tp: String,
    pub measured_thresh: String,
    pub offset: String,
}

/// Parses FFmpeg's `loudnorm=print_format=json` stderr output.
#[must_use]
pub fn parse_loudnorm_stats(stderr: &str) -> Option<LoudnormStats> {
    let start = stderr.rfind('{')?;
    let end = stderr[start..].find('}')?;
    let slice = &stderr[start..=start + end];
    let val: serde_json::Value = serde_json::from_str(slice).ok()?;
    let field = |k: &str| val.get(k)?.as_str().map(ToOwned::to_owned);
    Some(LoudnormStats {
        measured_i: field("input_i")?,
        measured_lra: field("input_lra")?,
        measured_tp: field("input_tp")?,
        measured_thresh: field("input_thresh")?,
        offset: field("target_offset")?,
    })
}

/// Builds FFmpeg arguments for [`AudioConvertRequest`].
///
/// When `pass2_stats` is `Some`, emits a linear two-pass `loudnorm` filter.
///
/// # Errors
/// Returns [`ConvertError::InvalidOption`] if sample rate or bitrate is out of bounds.
pub fn build_audio_convert_args(
    req: &AudioConvertRequest,
    pass2_stats: Option<&LoudnormStats>,
) -> Result<Vec<String>, ConvertError> {
    if let Some(sr) = req.sample_rate
        && ![8_000, 16_000, 22_050, 44_100, 48_000].contains(&sr)
    {
        return Err(ConvertError::InvalidOption(format!(
            "unsupported sample rate {sr}; use 8000, 16000, 22050, 44100, or 48000"
        )));
    }
    if let Some(br) = req.bitrate_kbps
        && !(32..=320).contains(&br)
    {
        return Err(ConvertError::InvalidOption(format!(
            "bitrate must be between 32 and 320 kbps (got {br})"
        )));
    }

    let mut args = vec![
        "-y".to_owned(),
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-i".to_owned(),
        req.input.to_string_lossy().into_owned(),
        "-vn".to_owned(),
    ];

    if let Some(stats) = pass2_stats {
        let filter = format!(
            "loudnorm=I={LOUDNESS_TARGET_LUFS}:LRA=11:TP=-1.5:measured_I={}:measured_LRA={}:measured_TP={}:measured_thresh={}:offset={}:linear=true",
            stats.measured_i,
            stats.measured_lra,
            stats.measured_tp,
            stats.measured_thresh,
            stats.offset
        );
        args.extend(["-af".to_owned(), filter]);
    } else if req.loudness != LoudnessMode::Off {
        args.extend([
            "-af".to_owned(),
            format!("loudnorm=I={LOUDNESS_TARGET_LUFS}:LRA=11:TP=-1.5"),
        ]);
    }

    match req.channels {
        AudioChannels::Original => {}
        AudioChannels::Mono => args.extend(["-ac".to_owned(), "1".to_owned()]),
        AudioChannels::Stereo => args.extend(["-ac".to_owned(), "2".to_owned()]),
    }

    if let Some(sr) = req.sample_rate {
        args.extend(["-ar".to_owned(), sr.to_string()]);
    }

    let bitrate = req.bitrate_kbps.unwrap_or(192);
    match req.format {
        AudioOutputFormat::Mp3 => {
            args.extend([
                "-c:a".to_owned(),
                "libmp3lame".to_owned(),
                "-b:a".to_owned(),
                format!("{bitrate}k"),
            ]);
        }
        AudioOutputFormat::Wav => {
            args.extend(["-c:a".to_owned(), "pcm_s16le".to_owned()]);
        }
        AudioOutputFormat::Flac => {
            args.extend(["-c:a".to_owned(), "flac".to_owned()]);
        }
        AudioOutputFormat::Opus => {
            args.extend([
                "-c:a".to_owned(),
                "libopus".to_owned(),
                "-b:a".to_owned(),
                format!("{}k", bitrate.clamp(32, 256)),
            ]);
        }
        AudioOutputFormat::Aac => {
            args.extend([
                "-c:a".to_owned(),
                "aac".to_owned(),
                "-b:a".to_owned(),
                format!("{bitrate}k"),
            ]);
        }
    }

    args.push(req.output.to_string_lossy().into_owned());
    Ok(args)
}

/// Converts audio (or extracts and converts audio from video) using `ffmpeg`.
///
/// # Errors
/// Returns [`ConvertError`] if `ffmpeg` is missing, options are invalid, or encoding fails.
pub fn convert_audio(
    tools: &MediaTools,
    req: &AudioConvertRequest,
) -> Result<ConvertOutput, ConvertError> {
    let ffmpeg = require_ffmpeg(tools)?;
    ensure_input(&req.input)?;
    ensure_parent_dir(&req.output)?;
    let input_bytes = fs::metadata(&req.input)?.len();

    let stats = if req.loudness == LoudnessMode::TwoPass {
        let pass1_args = vec![
            "-hide_banner".to_owned(),
            "-i".to_owned(),
            req.input.to_string_lossy().into_owned(),
            "-vn".to_owned(),
            "-af".to_owned(),
            format!("loudnorm=I={LOUDNESS_TARGET_LUFS}:LRA=11:TP=-1.5:print_format=json"),
            "-f".to_owned(),
            "null".to_owned(),
            "-".to_owned(),
        ];
        let stderr = run_ffmpeg_capture_stderr(&ffmpeg, &pass1_args)?;
        parse_loudnorm_stats(&stderr)
    } else {
        None
    };

    let args = build_audio_convert_args(req, stats.as_ref())?;
    run_ffmpeg(&ffmpeg, &args)?;
    let output_bytes = fs::metadata(&req.output)?.len();
    Ok(ConvertOutput {
        output_path: req.output.clone(),
        input_bytes,
        output_bytes,
    })
}

/// Dither algorithm for two-pass GIF palette rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GifDither {
    #[default]
    Sierra24a,
    Bayer,
    FloydSteinberg,
    None,
}

impl GifDither {
    /// FFmpeg `paletteuse` dither option value.
    #[must_use]
    pub const fn ffmpeg_value(self) -> &'static str {
        match self {
            Self::Sierra24a => "sierra2_4a",
            Self::Bayer => "bayer:bayer_scale=3",
            Self::FloydSteinberg => "floyd_steinberg",
            Self::None => "none",
        }
    }

    /// Parses a dither mode string.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "sierra2_4a" | "sierra24a" => Some(Self::Sierra24a),
            "bayer" => Some(Self::Bayer),
            "floyd_steinberg" | "floyd" => Some(Self::FloydSteinberg),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// Request parameters for two-pass palette-optimized Video-to-GIF conversion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoToGifRequest {
    pub input: PathBuf,
    pub output: PathBuf,
    pub start_secs: f64,
    pub duration_secs: f64,
    pub fps: u32,
    pub width: u32,
    pub dither: GifDither,
}

/// Validates [`VideoToGifRequest`] and builds pass-1 (palettegen) and pass-2 (paletteuse) args.
///
/// # Errors
/// Returns [`ConvertError::InvalidOption`] when timing, FPS, or width bounds are violated.
pub fn build_gif_two_pass_args(
    req: &VideoToGifRequest,
    palette_path: &Path,
) -> Result<(Vec<String>, Vec<String>), ConvertError> {
    if !req.start_secs.is_finite() || req.start_secs < 0.0 {
        return Err(ConvertError::InvalidOption(
            "start time must be >= 0".to_owned(),
        ));
    }
    if !req.duration_secs.is_finite()
        || req.duration_secs <= 0.1
        || req.duration_secs > MAX_GIF_SECONDS
    {
        return Err(ConvertError::InvalidOption(format!(
            "GIF duration must be between 0.2 and {MAX_GIF_SECONDS} seconds"
        )));
    }
    if !(MIN_GIF_FPS..=MAX_GIF_FPS).contains(&req.fps) {
        return Err(ConvertError::InvalidOption(format!(
            "GIF FPS must be between {MIN_GIF_FPS} and {MAX_GIF_FPS}"
        )));
    }
    if !(MIN_GIF_WIDTH..=MAX_GIF_WIDTH).contains(&req.width) {
        return Err(ConvertError::InvalidOption(format!(
            "GIF width must be between {MIN_GIF_WIDTH} and {MAX_GIF_WIDTH} px"
        )));
    }

    let base_vf = format!("fps={},scale={}:-1:flags=lanczos", req.fps, req.width);
    let start_s = format!("{:.3}", req.start_secs);
    let dur_s = format!("{:.3}", req.duration_secs);
    let input_s = req.input.to_string_lossy().into_owned();
    let palette_s = palette_path.to_string_lossy().into_owned();
    let output_s = req.output.to_string_lossy().into_owned();

    let pass1 = vec![
        "-y".to_owned(),
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-ss".to_owned(),
        start_s.clone(),
        "-t".to_owned(),
        dur_s.clone(),
        "-i".to_owned(),
        input_s.clone(),
        "-vf".to_owned(),
        format!("{base_vf},palettegen=stats_mode=diff"),
        palette_s.clone(),
    ];

    let pass2 = vec![
        "-y".to_owned(),
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-ss".to_owned(),
        start_s,
        "-t".to_owned(),
        dur_s,
        "-i".to_owned(),
        input_s,
        "-i".to_owned(),
        palette_s,
        "-lavfi".to_owned(),
        format!(
            "{base_vf} [x]; [x][1:v] paletteuse=dither={}",
            req.dither.ffmpeg_value()
        ),
        output_s,
    ];

    Ok((pass1, pass2))
}

/// Converts a video segment into an optimized animated GIF using a two-pass palette.
///
/// # Errors
/// Returns [`ConvertError`] if `ffmpeg` is missing, options are invalid, or rendering fails.
pub fn convert_video_to_gif_advanced(
    tools: &MediaTools,
    req: &VideoToGifRequest,
) -> Result<ConvertOutput, ConvertError> {
    let ffmpeg = require_ffmpeg(tools)?;
    ensure_input(&req.input)?;
    ensure_parent_dir(&req.output)?;
    let input_bytes = fs::metadata(&req.input)?.len();

    let palette_path = req
        .output
        .with_extension(format!("palette-{}.png", std::process::id()));
    let (pass1, pass2) = build_gif_two_pass_args(req, &palette_path)?;

    let res = run_ffmpeg(&ffmpeg, &pass1).and_then(|()| run_ffmpeg(&ffmpeg, &pass2));
    let _ = fs::remove_file(&palette_path);
    res?;

    let output_bytes = fs::metadata(&req.output)?.len();
    Ok(ConvertOutput {
        output_path: req.output.clone(),
        input_bytes,
        output_bytes,
    })
}

/// Preset compression profiles for video files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VideoCompressPreset {
    #[default]
    Balanced,
    Compact,
    HighQuality,
}

impl VideoCompressPreset {
    /// Parses a preset name.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "balanced" => Some(Self::Balanced),
            "compact" | "small" => Some(Self::Compact),
            "high_quality" | "high" | "quality" => Some(Self::HighQuality),
            _ => None,
        }
    }

    /// Returns `(crf, max_height, audio_bitrate_kbps)` for this preset.
    #[must_use]
    pub const fn params(self) -> (u8, Option<u32>, u32) {
        match self {
            Self::Balanced => (26, Some(1080), 128),
            Self::Compact => (30, Some(720), 96),
            Self::HighQuality => (21, None, 192),
        }
    }
}

/// Compresses a video using one of the standard [`VideoCompressPreset`] profiles.
///
/// # Errors
/// Returns [`ConvertError`] if `ffmpeg` is missing or encoding fails.
pub fn compress_video_preset(
    tools: &MediaTools,
    input: &Path,
    output: &Path,
    preset: VideoCompressPreset,
) -> Result<ConvertOutput, ConvertError> {
    let (crf, max_height, audio_bitrate_kbps) = preset.params();
    let req = VideoConvertRequest {
        input: input.to_path_buf(),
        output: output.to_path_buf(),
        format: VideoOutputFormat::Mp4,
        video_codec: VideoCodec::H264,
        audio_codec: VideoAudioCodec::Aac,
        crf: Some(crf),
        max_height,
        fps: None,
        audio_bitrate_kbps: Some(audio_bitrate_kbps),
    };
    convert_video(tools, &req)
}

fn require_ffmpeg(tools: &MediaTools) -> Result<PathBuf, ConvertError> {
    tools.ffmpeg.clone().ok_or(ConvertError::FfmpegMissing)
}

fn ensure_input(path: &Path) -> Result<(), ConvertError> {
    if !path.is_file() {
        return Err(ConvertError::InputMissing(
            path.to_string_lossy().into_owned(),
        ));
    }
    Ok(())
}

fn ensure_parent_dir(path: &Path) -> Result<(), ConvertError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    Ok(())
}

fn run_ffmpeg(ffmpeg: &Path, args: &[String]) -> Result<(), ConvertError> {
    let _ = run_ffmpeg_capture_stderr(ffmpeg, args)?;
    Ok(())
}

fn run_ffmpeg_capture_stderr(ffmpeg: &Path, args: &[String]) -> Result<String, ConvertError> {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd.output()?;
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        return Err(ConvertError::FfmpegFailed {
            code: out.status.code().unwrap_or(-1),
            detail: stderr.trim().chars().take(400).collect(),
        });
    }
    Ok(stderr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_convert_builds_mp4_h264_args_with_scale_and_faststart() {
        let req = VideoConvertRequest {
            input: PathBuf::from("in.mkv"),
            output: PathBuf::from("out.mp4"),
            format: VideoOutputFormat::Mp4,
            video_codec: VideoCodec::H264,
            audio_codec: VideoAudioCodec::Aac,
            crf: Some(22),
            max_height: Some(720),
            fps: Some(30),
            audio_bitrate_kbps: Some(160),
        };
        let args = build_video_convert_args(&req).expect("valid mp4 request");
        assert!(args.contains(&"libx264".to_owned()));
        assert!(args.contains(&"22".to_owned()));
        assert!(args.contains(&"scale=-2:'min(720,ih)'".to_owned()));
        assert!(args.contains(&"+faststart".to_owned()));
        assert!(args.contains(&"160k".to_owned()));
    }

    #[test]
    fn video_convert_rejects_h264_inside_webm() {
        let req = VideoConvertRequest {
            input: PathBuf::from("in.mp4"),
            output: PathBuf::from("out.webm"),
            format: VideoOutputFormat::Webm,
            video_codec: VideoCodec::H264,
            audio_codec: VideoAudioCodec::Opus,
            crf: None,
            max_height: None,
            fps: None,
            audio_bitrate_kbps: None,
        };
        assert!(matches!(
            build_video_convert_args(&req),
            Err(ConvertError::InvalidOption(_))
        ));
    }

    #[test]
    fn audio_convert_builds_two_pass_loudnorm_filter() {
        let sample_stderr = r#"
[Parsed_loudnorm_0 @ 0x0] {
	"input_i" : "-21.45",
	"input_tp" : "-2.10",
	"input_lra" : "6.20",
	"input_thresh" : "-32.10",
	"target_offset" : "0.15"
}
"#;
        let stats = parse_loudnorm_stats(sample_stderr).expect("loudnorm json parsed");
        assert_eq!(stats.measured_i, "-21.45");
        assert_eq!(stats.offset, "0.15");

        let req = AudioConvertRequest {
            input: PathBuf::from("clip.mp4"),
            output: PathBuf::from("clip.flac"),
            format: AudioOutputFormat::Flac,
            bitrate_kbps: None,
            sample_rate: Some(48_000),
            channels: AudioChannels::Stereo,
            loudness: LoudnessMode::TwoPass,
        };
        let args = build_audio_convert_args(&req, Some(&stats)).expect("valid audio request");
        assert!(args.contains(&"-vn".to_owned()));
        assert!(args.contains(&"flac".to_owned()));
        assert!(
            args.iter()
                .any(|a| a.contains("measured_I=-21.45") && a.contains("linear=true"))
        );
    }

    #[test]
    fn gif_two_pass_validates_duration_and_builds_palette_args() {
        let req = VideoToGifRequest {
            input: PathBuf::from("clip.mp4"),
            output: PathBuf::from("clip.gif"),
            start_secs: 2.5,
            duration_secs: 6.0,
            fps: 15,
            width: 480,
            dither: GifDither::Bayer,
        };
        let (p1, p2) =
            build_gif_two_pass_args(&req, Path::new("palette.png")).expect("valid gif request");
        assert!(p1.iter().any(|a| a.contains("palettegen=stats_mode=diff")));
        assert!(
            p2.iter()
                .any(|a| a.contains("paletteuse=dither=bayer:bayer_scale=3"))
        );

        let too_long = VideoToGifRequest {
            duration_secs: 20.0,
            ..req
        };
        assert!(matches!(
            build_gif_two_pass_args(&too_long, Path::new("palette.png")),
            Err(ConvertError::InvalidOption(_))
        ));
    }
}
