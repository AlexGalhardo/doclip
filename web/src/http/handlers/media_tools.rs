//! HTTP API handlers for media conversion (Video/Audio/GIF/Compress), local `whisper.cpp`
//! transcription + model management, and open-source licenses.

use std::path::{Path, PathBuf};

use laravel::axum::Json as AxumJson;
use laravel::http::{IntoResponse, Json, Response, StatusCode};
use laravel::routing::Params;
use laravel::session::Session;
use serde::Deserialize;
use serde_json::json;

use crate::convert::{
    AudioChannels, AudioConvertRequest, AudioOutputFormat, GifDither, LoudnessMode,
    VideoAudioCodec, VideoCodec, VideoCompressPreset, VideoConvertRequest, VideoOutputFormat,
    VideoToGifRequest, compress_video_preset, convert_audio, convert_video,
    convert_video_to_gif_advanced,
};
use crate::http::guard::current_session;
use crate::http::handlers::api::{resolve_db_path, resolve_tools};
use crate::licenses::{COPYLEFT_NOTICE, ECOSYSTEM_LINKS, GITHUB_ISSUES_URL, all_licenses};
use crate::store;
use crate::transcribe::{
    ModelStore, TranscribeRequest, TranscriptFormat, can_auto_install_whisper_cli,
    discover_whisper_cli, install_whisper_cli, transcribe_media,
};

fn json_err(status: StatusCode, message: impl Into<String>) -> Response {
    Json(json!({ "error": message.into() }))
        .into_response()
        .with_status(status)
}

fn data_dir_from_db() -> PathBuf {
    let db = resolve_db_path();
    db.parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn unique_output_beside(input: &Path, suffix: &str, ext: &str) -> PathBuf {
    let dir = input.parent().unwrap_or_else(|| Path::new("."));
    let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("clip");
    let base = dir.join(format!("{stem}_{suffix}.{ext}"));
    if !base.exists() {
        return base;
    }
    for n in 2..=999 {
        let candidate = dir.join(format!("{stem}_{suffix}_{n}.{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!(
        "{stem}_{suffix}_{}.{ext}",
        chrono::Utc::now().timestamp()
    ))
}

#[derive(Deserialize)]
pub struct ConvertVideoPayload {
    pub asset_id: i64,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub video_codec: Option<String>,
    #[serde(default)]
    pub audio_codec: Option<String>,
    #[serde(default)]
    pub crf: Option<u8>,
    #[serde(default)]
    pub max_height: Option<u32>,
    #[serde(default)]
    pub fps: Option<u32>,
    #[serde(default)]
    pub audio_bitrate_kbps: Option<u32>,
}

pub async fn convert_video_asset(
    session: Session,
    AxumJson(payload): AxumJson<ConvertVideoPayload>,
) -> Response {
    let Ok(Some(_)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let Ok(Some(asset)) = store::find_asset(payload.asset_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Clip not found.");
    };
    let format = payload
        .format
        .as_deref()
        .and_then(VideoOutputFormat::parse)
        .unwrap_or_default();
    let video_codec = payload
        .video_codec
        .as_deref()
        .and_then(VideoCodec::parse)
        .unwrap_or_default();
    let audio_codec = payload
        .audio_codec
        .as_deref()
        .and_then(VideoAudioCodec::parse)
        .unwrap_or_default();

    let input = PathBuf::from(&asset.file_path);
    let output = unique_output_beside(&input, "converted", format.extension());
    let req = VideoConvertRequest {
        input,
        output,
        format,
        video_codec,
        audio_codec,
        crf: payload.crf,
        max_height: payload.max_height,
        fps: payload.fps,
        audio_bitrate_kbps: payload.audio_bitrate_kbps,
    };
    let tools = resolve_tools().await;
    match tokio::task::spawn_blocking(move || convert_video(&tools, &req)).await {
        Ok(Ok(out)) => Json(json!({
            "ok": true,
            "output_path": out.output_path,
            "input_bytes": out.input_bytes,
            "output_bytes": out.output_bytes,
        }))
        .into_response(),
        Ok(Err(err)) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct ConvertAudioPayload {
    pub asset_id: i64,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub bitrate_kbps: Option<u32>,
    #[serde(default)]
    pub sample_rate: Option<u32>,
    #[serde(default)]
    pub channels: Option<String>,
    #[serde(default)]
    pub loudness: Option<String>,
}

pub async fn convert_audio_asset(
    session: Session,
    AxumJson(payload): AxumJson<ConvertAudioPayload>,
) -> Response {
    let Ok(Some(_)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let Ok(Some(asset)) = store::find_asset(payload.asset_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Clip not found.");
    };
    let format = payload
        .format
        .as_deref()
        .and_then(AudioOutputFormat::parse)
        .unwrap_or_default();
    let channels = match payload
        .channels
        .as_deref()
        .unwrap_or("original")
        .to_ascii_lowercase()
        .as_str()
    {
        "mono" | "1" => AudioChannels::Mono,
        "stereo" | "2" => AudioChannels::Stereo,
        _ => AudioChannels::Original,
    };
    let loudness = match payload
        .loudness
        .as_deref()
        .unwrap_or("off")
        .to_ascii_lowercase()
        .as_str()
    {
        "single" | "single_pass" | "1" => LoudnessMode::SinglePass,
        "two" | "two_pass" | "2" => LoudnessMode::TwoPass,
        _ => LoudnessMode::Off,
    };

    let input = PathBuf::from(&asset.file_path);
    let output = unique_output_beside(&input, "audio", format.extension());
    let req = AudioConvertRequest {
        input,
        output,
        format,
        bitrate_kbps: payload.bitrate_kbps,
        sample_rate: payload.sample_rate,
        channels,
        loudness,
    };
    let tools = resolve_tools().await;
    match tokio::task::spawn_blocking(move || convert_audio(&tools, &req)).await {
        Ok(Ok(out)) => Json(json!({
            "ok": true,
            "output_path": out.output_path,
            "input_bytes": out.input_bytes,
            "output_bytes": out.output_bytes,
        }))
        .into_response(),
        Ok(Err(err)) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct ConvertGifPayload {
    pub asset_id: i64,
    #[serde(default)]
    pub start_secs: f64,
    #[serde(default = "default_gif_duration")]
    pub duration_secs: f64,
    #[serde(default = "default_gif_fps")]
    pub fps: u32,
    #[serde(default = "default_gif_width")]
    pub width: u32,
    #[serde(default)]
    pub dither: Option<String>,
}

const fn default_gif_duration() -> f64 {
    5.0
}
const fn default_gif_fps() -> u32 {
    12
}
const fn default_gif_width() -> u32 {
    480
}

pub async fn convert_gif_asset(
    session: Session,
    AxumJson(payload): AxumJson<ConvertGifPayload>,
) -> Response {
    let Ok(Some(_)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let Ok(Some(asset)) = store::find_asset(payload.asset_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Clip not found.");
    };
    let dither = payload
        .dither
        .as_deref()
        .and_then(GifDither::parse)
        .unwrap_or_default();
    let input = PathBuf::from(&asset.file_path);
    let output = unique_output_beside(&input, "clip", "gif");
    let req = VideoToGifRequest {
        input,
        output,
        start_secs: payload.start_secs,
        duration_secs: payload.duration_secs,
        fps: payload.fps,
        width: payload.width,
        dither,
    };
    let tools = resolve_tools().await;
    match tokio::task::spawn_blocking(move || convert_video_to_gif_advanced(&tools, &req)).await {
        Ok(Ok(out)) => Json(json!({
            "ok": true,
            "output_path": out.output_path,
            "input_bytes": out.input_bytes,
            "output_bytes": out.output_bytes,
        }))
        .into_response(),
        Ok(Err(err)) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct CompressPresetPayload {
    pub asset_id: i64,
    #[serde(default)]
    pub preset: Option<String>,
}

pub async fn compress_video_asset(
    session: Session,
    AxumJson(payload): AxumJson<CompressPresetPayload>,
) -> Response {
    let Ok(Some(_)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let Ok(Some(asset)) = store::find_asset(payload.asset_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Clip not found.");
    };
    let preset = payload
        .preset
        .as_deref()
        .and_then(VideoCompressPreset::parse)
        .unwrap_or_default();
    let input = PathBuf::from(&asset.file_path);
    let output = unique_output_beside(&input, "compressed", "mp4");
    let tools = resolve_tools().await;
    match tokio::task::spawn_blocking(move || {
        compress_video_preset(&tools, &input, &output, preset)
    })
    .await
    {
        Ok(Ok(out)) => Json(json!({
            "ok": true,
            "output_path": out.output_path,
            "input_bytes": out.input_bytes,
            "output_bytes": out.output_bytes,
        }))
        .into_response(),
        Ok(Err(err)) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

pub async fn list_whisper_models(session: Session) -> Response {
    let Ok(Some(_)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let data_dir = data_dir_from_db();
    let store = ModelStore::in_data_dir(&data_dir);
    let models = store.list_models();
    let whisper_cli = discover_whisper_cli(Some(&data_dir));
    Json(json!({
        "whisper_available": whisper_cli.is_some(),
        "can_auto_install": can_auto_install_whisper_cli(),
        "models": models,
    }))
    .into_response()
}

pub async fn install_whisper_engine(session: Session) -> Response {
    let Ok(Some(_)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let data_dir = data_dir_from_db();
    match tokio::task::spawn_blocking(move || install_whisper_cli(&data_dir)).await {
        Ok(Ok(path)) => Json(json!({
            "ok": true,
            "whisper_available": true,
            "path": path,
        }))
        .into_response(),
        Ok(Err(err)) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

pub async fn download_whisper_model(session: Session, Params(id): Params<String>) -> Response {
    let Ok(Some(_)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let data_dir = data_dir_from_db();
    let store = ModelStore::in_data_dir(&data_dir);
    match tokio::task::spawn_blocking(move || store.download_model(&id)).await {
        Ok(Ok(path)) => Json(json!({ "ok": true, "path": path })).into_response(),
        Ok(Err(err)) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

pub async fn delete_whisper_model(session: Session, Params(id): Params<String>) -> Response {
    let Ok(Some(_)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let data_dir = data_dir_from_db();
    let store = ModelStore::in_data_dir(&data_dir);
    match store.delete_model(&id) {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct TranscribePayload {
    pub asset_id: i64,
    #[serde(default = "default_whisper_model")]
    pub model: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub attach_subtitle_format: Option<String>,
}

fn default_whisper_model() -> String {
    "small".to_owned()
}

pub async fn run_transcribe_asset(
    session: Session,
    AxumJson(payload): AxumJson<TranscribePayload>,
) -> Response {
    let Ok(Some(_)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let Ok(Some(asset)) = store::find_asset(payload.asset_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Clip not found.");
    };
    let attach = payload
        .attach_subtitle_format
        .as_deref()
        .and_then(TranscriptFormat::parse);
    let req = TranscribeRequest {
        input: PathBuf::from(&asset.file_path),
        model: payload.model,
        language: payload.language,
        attach_subtitle_format: attach,
    };
    let data_dir = data_dir_from_db();
    let store = ModelStore::in_data_dir(&data_dir);
    let tools = resolve_tools().await;
    match tokio::task::spawn_blocking(move || transcribe_media(&tools, &store, &req)).await {
        Ok(Ok(res)) => Json(json!({ "ok": true, "result": res })).into_response(),
        Ok(Err(err)) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

pub async fn list_licenses() -> Response {
    Json(json!({
        "copyleft_notice": COPYLEFT_NOTICE,
        "github_issues_url": GITHUB_ISSUES_URL,
        "ecosystem_links": ECOSYSTEM_LINKS,
        "licenses": all_licenses(),
    }))
    .into_response()
}
