use std::path::PathBuf;

use axum::extract::Query;
use laravel::axum::Json as AxumJson;
use laravel::http::{IntoResponse, Json, Response, StatusCode, UploadedFile};
use laravel::routing::Params;
use laravel::validation::{Valid, Validate};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::domain::{CropRect, DownloadFormat, MediaPlatform, TrimRange, parse_timestamp};
use crate::http::inertia::current_tools_status;
use crate::media::{self, DownloadRequest, EditRequest, Split60Request};
use crate::store::{self, NewAssetRecord, VaultDeleteMode};

fn json_err(status: StatusCode, msg: impl Into<String>) -> Response {
    Json(json!({ "error": msg.into() }))
        .into_response()
        .with_status(status)
}

fn resolve_db_path() -> PathBuf {
    std::env::var("MEMEVAULT_DB_PATH")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(store::resolve_default_db_path)
}

async fn resolve_tools() -> media::MediaTools {
    let prefs = store::load_prefs().await.unwrap_or_default();
    media::discover_tools(&prefs.yt_dlp_path, &prefs.ffmpeg_path, &prefs.ffprobe_path)
}

/// Returns the complete Vault snapshot plus tool availability for web and mobile LAN clients.
pub async fn state() -> Response {
    match store::load_snapshot().await {
        Ok(snap) => {
            let tools = current_tools_status().await;
            Json(json!({
                "build_tag": crate::BUILD_TAG,
                "build_display": crate::BUILD_DISPLAY,
                "tools": tools,
                "categories": snap.categories,
                "vaults": snap.vaults,
                "assets": snap.assets,
                "total_size_bytes": snap.total_size_bytes,
            }))
            .into_response()
        }
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

/// Downloads official `yt-dlp.exe` into `%LOCALAPPDATA%\MemeVault\bin\yt-dlp.exe`.
pub async fn install_ytdlp() -> Response {
    let result = tokio::task::spawn_blocking(media::install_yt_dlp_windows).await;
    match result {
        Ok(Ok(path)) => Json(json!({
            "ok": true,
            "path": path.display().to_string(),
        }))
        .into_response(),
        Ok(Err(err)) => json_err(StatusCode::BAD_REQUEST, err),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct VaultPayload {
    pub name: String,
    #[serde(default)]
    pub folder_path: String,
    #[serde(default)]
    pub description: String,
}

pub async fn create_vault(AxumJson(payload): AxumJson<VaultPayload>) -> Response {
    let db_path = resolve_db_path();
    let default_root = store::resolve_default_vault_root(&db_path);
    match store::create_vault(
        &payload.name,
        Some(payload.folder_path.as_str()),
        &payload.description,
        &default_root,
    )
    .await
    {
        Ok(vault) => Json(json!({ "vault": vault }))
            .into_response()
            .with_status(StatusCode::CREATED),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

pub async fn update_vault(
    Params(id): Params<i64>,
    AxumJson(payload): AxumJson<VaultPayload>,
) -> Response {
    match store::update_vault(
        id,
        &payload.name,
        Some(payload.folder_path.as_str()),
        &payload.description,
    )
    .await
    {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize, Default)]
pub struct DeleteVaultQuery {
    #[serde(default)]
    pub delete_disk: String,
}

pub async fn delete_vault(
    Params(id): Params<i64>,
    Query(query): Query<DeleteVaultQuery>,
) -> Response {
    let mode = if query.delete_disk == "1" || query.delete_disk.eq_ignore_ascii_case("true") {
        VaultDeleteMode::AlsoRemoveDiskFiles
    } else {
        VaultDeleteMode::DatabaseOnly
    };
    match store::delete_vault(id, mode).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct MoveAssetPayload {
    pub target_vault_id: i64,
}

pub async fn move_asset(
    Params(id): Params<i64>,
    AxumJson(payload): AxumJson<MoveAssetPayload>,
) -> Response {
    match store::move_asset(id, payload.target_vault_id).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct UpdateAssetPayload {
    pub title: String,
    #[serde(default)]
    pub category_id: Option<i64>,
}

pub async fn update_asset(
    Params(id): Params<i64>,
    AxumJson(payload): AxumJson<UpdateAssetPayload>,
) -> Response {
    match store::update_asset(id, &payload.title, payload.category_id).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

pub async fn delete_asset(Params(id): Params<i64>) -> Response {
    match store::delete_asset(id).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct DownloadPayload {
    pub platform: String,
    pub url: String,
    #[serde(default)]
    pub custom_name: String,
    #[serde(default = "default_mp4")]
    pub format: String,
    pub vault_id: i64,
    #[serde(default)]
    pub category_id: Option<i64>,
}

fn default_mp4() -> String {
    "mp4".into()
}

pub async fn download_media(AxumJson(payload): AxumJson<DownloadPayload>) -> Response {
    let platform = match payload.platform.parse::<MediaPlatform>() {
        Ok(p) => p,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };
    let format = match payload.format.parse::<DownloadFormat>() {
        Ok(f) => f,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };
    let Ok(Some(vault)) = store::find_vault(payload.vault_id).await else {
        return json_err(
            StatusCode::NOT_FOUND,
            "Pasta (Vault) selecionada não encontrada.",
        );
    };

    let tools = resolve_tools().await;
    let db_path = resolve_db_path();
    let thumb_dir = store::resolve_thumb_dir(&db_path);
    let req = DownloadRequest {
        platform,
        url: payload.url.clone(),
        custom_name: payload.custom_name.clone(),
        format,
        output_dir: PathBuf::from(&vault.folder_path),
        thumb_dir,
    };

    let processed = match tokio::task::spawn_blocking(move || {
        media::download_from_platform(&tools, &req)
    })
    .await
    {
        Ok(Ok(res)) => res,
        Ok(Err(err)) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };

    let record = NewAssetRecord {
        vault_id: vault.id,
        category_id: payload.category_id,
        title: processed.title,
        file_name: processed.file_name,
        file_path: processed.file_path.to_string_lossy().to_string(),
        format: processed.format.extension().to_string(),
        platform: platform.as_str().to_string(),
        source_url: payload.url,
        duration_secs: processed.duration_secs,
        width: processed.width,
        height: processed.height,
        size_bytes: processed.size_bytes,
        thumbnail_path: processed.thumbnail_path.to_string_lossy().to_string(),
    };

    match store::create_asset(&record).await {
        Ok(id) => {
            let asset = store::find_asset(id).await.ok().flatten();
            Json(json!({ "asset": asset }))
                .into_response()
                .with_status(StatusCode::CREATED)
        }
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct EditVaultPayload {
    pub asset_id: i64,
    #[serde(default)]
    pub start_time: String,
    #[serde(default)]
    pub end_time: String,
    #[serde(default)]
    pub enable_crop: bool,
    #[serde(default)]
    pub crop_x: u32,
    #[serde(default)]
    pub crop_y: u32,
    #[serde(default)]
    pub crop_w: u32,
    #[serde(default)]
    pub crop_h: u32,
    #[serde(default)]
    pub output_name: String,
    pub vault_id: i64,
    #[serde(default)]
    pub category_id: Option<i64>,
}

struct EditParams {
    input_path: PathBuf,
    start_time: String,
    end_time: String,
    enable_crop: bool,
    crop_x: u32,
    crop_y: u32,
    crop_w: u32,
    crop_h: u32,
    output_name: String,
    vault_id: i64,
    category_id: Option<i64>,
}

async fn execute_edit(params: EditParams) -> Response {
    let Ok(Some(vault)) = store::find_vault(params.vault_id).await else {
        return json_err(
            StatusCode::NOT_FOUND,
            "Pasta (Vault) de destino não encontrada.",
        );
    };

    let tools = resolve_tools().await;
    let probe_path = params.input_path.clone();
    let probe_tools = tools.clone();
    let probe = match tokio::task::spawn_blocking(move || {
        media::probe_local_media(&probe_tools, &probe_path)
    })
    .await
    {
        Ok(Ok(p)) => p,
        Ok(Err(err)) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };

    let trim = if !params.start_time.trim().is_empty() || !params.end_time.trim().is_empty() {
        let start = if params.start_time.trim().is_empty() {
            0.0
        } else {
            match parse_timestamp(&params.start_time) {
                Ok(v) => v,
                Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
            }
        };
        let end = if params.end_time.trim().is_empty() {
            probe.duration_secs
        } else {
            match parse_timestamp(&params.end_time) {
                Ok(v) => v,
                Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
            }
        };
        match TrimRange::try_new(start, end, probe.duration_secs) {
            Ok(t) => Some(t),
            Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        }
    } else {
        None
    };

    let crop = if params.enable_crop {
        match CropRect::try_new(
            params.crop_x,
            params.crop_y,
            params.crop_w,
            params.crop_h,
            (probe.width > 0).then_some(probe.width),
            (probe.height > 0).then_some(probe.height),
        ) {
            Ok(c) => Some(c),
            Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        }
    } else {
        None
    };

    let db_path = resolve_db_path();
    let thumb_dir = store::resolve_thumb_dir(&db_path);
    let req = EditRequest {
        input_path: params.input_path,
        output_name: params.output_name,
        output_dir: PathBuf::from(&vault.folder_path),
        thumb_dir,
        trim,
        crop,
    };

    let processed = match tokio::task::spawn_blocking(move || media::edit_video(&tools, &req)).await
    {
        Ok(Ok(res)) => res,
        Ok(Err(err)) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };

    let record = NewAssetRecord {
        vault_id: vault.id,
        category_id: params.category_id,
        title: processed.title,
        file_name: processed.file_name,
        file_path: processed.file_path.to_string_lossy().to_string(),
        format: processed.format.extension().to_string(),
        platform: MediaPlatform::Edited.as_str().to_string(),
        source_url: String::new(),
        duration_secs: processed.duration_secs,
        width: processed.width,
        height: processed.height,
        size_bytes: processed.size_bytes,
        thumbnail_path: processed.thumbnail_path.to_string_lossy().to_string(),
    };

    match store::create_asset(&record).await {
        Ok(id) => {
            let asset = store::find_asset(id).await.ok().flatten();
            Json(json!({ "asset": asset }))
                .into_response()
                .with_status(StatusCode::CREATED)
        }
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

pub async fn edit_video_from_vault(AxumJson(payload): AxumJson<EditVaultPayload>) -> Response {
    let Ok(Some(src)) = store::find_asset(payload.asset_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Vídeo de origem não encontrado.");
    };
    execute_edit(EditParams {
        input_path: PathBuf::from(&src.file_path),
        start_time: payload.start_time,
        end_time: payload.end_time,
        enable_crop: payload.enable_crop,
        crop_x: payload.crop_x,
        crop_y: payload.crop_y,
        crop_w: payload.crop_w,
        crop_h: payload.crop_h,
        output_name: payload.output_name,
        vault_id: payload.vault_id,
        category_id: payload.category_id,
    })
    .await
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct EditUploadForm {
    #[validate(required)]
    pub video: UploadedFile,
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub end_time: Option<String>,
    #[serde(default)]
    pub enable_crop: Option<String>,
    #[serde(default)]
    pub crop_x: Option<String>,
    #[serde(default)]
    pub crop_y: Option<String>,
    #[serde(default)]
    pub crop_w: Option<String>,
    #[serde(default)]
    pub crop_h: Option<String>,
    #[serde(default)]
    pub output_name: Option<String>,
    pub vault_id: String,
    #[serde(default)]
    pub category_id: Option<String>,
}

pub async fn edit_video_upload(Valid(form): Valid<EditUploadForm>) -> Response {
    let Ok(vault_id) = form.vault_id.trim().parse::<i64>() else {
        return json_err(StatusCode::UNPROCESSABLE_ENTITY, "Pasta (Vault) inválida.");
    };
    let category_id = form
        .category_id
        .as_deref()
        .and_then(|s| s.trim().parse::<i64>().ok());
    let enable_crop = form
        .enable_crop
        .as_deref()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    let crop_x = form
        .crop_x
        .as_deref()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let crop_y = form
        .crop_y
        .as_deref()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let crop_w = form
        .crop_w
        .as_deref()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let crop_h = form
        .crop_h
        .as_deref()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let output_name = form
        .output_name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| form.video.client_name().to_string());

    execute_edit(EditParams {
        input_path: form.video.path().to_path_buf(),
        start_time: form.start_time.unwrap_or_default(),
        end_time: form.end_time.unwrap_or_default(),
        enable_crop,
        crop_x,
        crop_y,
        crop_w,
        crop_h,
        output_name,
        vault_id,
        category_id,
    })
    .await
}

#[derive(Deserialize)]
pub struct Split60VaultPayload {
    pub asset_id: i64,
    #[serde(default)]
    pub base_name: String,
    pub vault_id: i64,
    #[serde(default)]
    pub category_id: Option<i64>,
}

async fn execute_split60(
    input_path: PathBuf,
    base_name: String,
    vault_id: i64,
    category_id: Option<i64>,
) -> Response {
    let Ok(Some(vault)) = store::find_vault(vault_id).await else {
        return json_err(
            StatusCode::NOT_FOUND,
            "Pasta (Vault) de destino não encontrada.",
        );
    };

    let tools = resolve_tools().await;
    let db_path = resolve_db_path();
    let thumb_dir = store::resolve_thumb_dir(&db_path);
    let req = Split60Request {
        input_path,
        base_name,
        output_dir: PathBuf::from(&vault.folder_path),
        thumb_dir,
    };

    let (segments, outputs) =
        match tokio::task::spawn_blocking(move || media::split_video_60s(&tools, &req)).await {
            Ok(Ok(res)) => res,
            Ok(Err(err)) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
            Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
        };

    let mut created_assets = Vec::with_capacity(outputs.len());
    for processed in outputs {
        let record = NewAssetRecord {
            vault_id: vault.id,
            category_id,
            title: processed.title,
            file_name: processed.file_name,
            file_path: processed.file_path.to_string_lossy().to_string(),
            format: processed.format.extension().to_string(),
            platform: MediaPlatform::Split60.as_str().to_string(),
            source_url: String::new(),
            duration_secs: processed.duration_secs,
            width: processed.width,
            height: processed.height,
            size_bytes: processed.size_bytes,
            thumbnail_path: processed.thumbnail_path.to_string_lossy().to_string(),
        };
        if let Ok(id) = store::create_asset(&record).await
            && let Ok(Some(asset)) = store::find_asset(id).await
        {
            created_assets.push(asset);
        }
    }

    #[derive(Serialize)]
    struct SplitResponse {
        segments_count: usize,
        assets: Vec<crate::domain::MediaAsset>,
    }

    Json(SplitResponse {
        segments_count: segments.len(),
        assets: created_assets,
    })
    .into_response()
    .with_status(StatusCode::CREATED)
}

pub async fn split60_from_vault(AxumJson(payload): AxumJson<Split60VaultPayload>) -> Response {
    let Ok(Some(src)) = store::find_asset(payload.asset_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Vídeo de origem não encontrado.");
    };
    execute_split60(
        PathBuf::from(&src.file_path),
        payload.base_name,
        payload.vault_id,
        payload.category_id,
    )
    .await
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct Split60UploadForm {
    #[validate(required)]
    pub video: UploadedFile,
    #[serde(default)]
    pub base_name: Option<String>,
    pub vault_id: String,
    #[serde(default)]
    pub category_id: Option<String>,
}

pub async fn split60_upload(Valid(form): Valid<Split60UploadForm>) -> Response {
    let Ok(vault_id) = form.vault_id.trim().parse::<i64>() else {
        return json_err(StatusCode::UNPROCESSABLE_ENTITY, "Pasta (Vault) inválida.");
    };
    let category_id = form
        .category_id
        .as_deref()
        .and_then(|s| s.trim().parse::<i64>().ok());
    let base_name = form
        .base_name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| form.video.client_name().to_string());

    execute_split60(
        form.video.path().to_path_buf(),
        base_name,
        vault_id,
        category_id,
    )
    .await
}
