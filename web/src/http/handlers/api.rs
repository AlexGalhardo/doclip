use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use axum::extract::Query;
use laravel::axum::Json as AxumJson;
use laravel::http::{IntoResponse, Json, Response, StatusCode, UploadedFile};
use laravel::routing::Params;
use laravel::session::Session;
use laravel::validation::{Valid, Validate};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::auth;
use crate::config::paths::Paths;
use crate::domain::{
    AccentColor, CropRect, DownloadFormat, MediaAsset, MediaPlatform, TrimRange,
    normalize_auto_logout_mins, normalize_volume_pct, normalize_zoom_pct, parse_timestamp,
    sanitize_filename,
};
use crate::http::guard::signed_in;
use crate::http::inertia::current_tools_status;
use crate::media::{self, DownloadRequest, EditRequest, Split60Request};
use crate::store::{self, NewAssetRecord, VaultDeleteMode};
use crate::telemetry;

#[derive(Debug, Clone, Serialize)]
struct DownloadJobState {
    job_id: String,
    stage: String,
    percent: f32,
    asset: Option<MediaAsset>,
    error: Option<String>,
}

static DOWNLOAD_JOBS: LazyLock<Mutex<HashMap<String, DownloadJobState>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static NEXT_JOB_ID: AtomicU64 = AtomicU64::new(1);

struct CachedUpdateCheck {
    checked_at: Instant,
    latest: Option<crate::domain::RemoteReleaseInfo>,
}

static UPDATE_CHECK_CACHE: LazyLock<Mutex<Option<CachedUpdateCheck>>> =
    LazyLock::new(|| Mutex::new(None));

/// Keeps an upload under `uploads/`, off the async threads: it can have several GB.
async fn archive_uploaded_file(uploaded: &UploadedFile) -> PathBuf {
    let uploaded = uploaded.clone();
    let received = uploaded.path().to_path_buf();
    let uploads_dir = store::resolve_uploads_dir(&resolve_db_path());
    tokio::task::spawn_blocking(move || move_to_uploads(&uploaded, &uploads_dir))
        .await
        .unwrap_or(received)
}

fn move_to_uploads(uploaded: &UploadedFile, uploads_dir: &Path) -> PathBuf {
    let _ = std::fs::create_dir_all(uploads_dir);
    let raw_name = uploaded.client_name();
    let ext = std::path::Path::new(raw_name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("mp4");
    let stem = std::path::Path::new(raw_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("upload");
    let safe_stem = sanitize_filename(stem, "upload");
    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let dest = uploads_dir.join(format!("{safe_stem}_{stamp}.{ext}"));
    // Moving avoids a second copy of the file; it only works on the same drive.
    if std::fs::rename(uploaded.path(), &dest).is_ok()
        || std::fs::copy(uploaded.path(), &dest).is_ok()
    {
        return dest;
    }
    // A copy cut short by a full disk would only waste more of it.
    let _ = std::fs::remove_file(&dest);
    uploaded.path().to_path_buf()
}

/// Long FFmpeg runs can outlive the browser's request timeout. Detaching lets the work finish and
/// record its assets even when the client disconnects.
async fn run_detached(work: impl Future<Output = Response> + Send + 'static) -> Response {
    laravel::task::spawn(work)
        .await
        .unwrap_or_else(|err| json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))
}

fn json_err(status: StatusCode, msg: impl Into<String>) -> Response {
    let msg = msg.into();
    if status == StatusCode::INTERNAL_SERVER_ERROR {
        telemetry::capture("server", &msg, |report| report);
    }
    Json(json!({ "error": msg }))
        .into_response()
        .with_status(status)
}

fn file_stem(path: &Path) -> &str {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
}

/// The database of the running application, whichever way it was chosen at startup.
pub(crate) fn resolve_db_path() -> PathBuf {
    laravel::config()
        .section::<Paths>()
        .database
        .as_ref()
        .map_or_else(store::resolve_default_db_path, PathBuf::from)
}

pub(crate) async fn resolve_tools() -> media::MediaTools {
    let prefs = store::load_prefs().await.unwrap_or_default();
    media::discover_tools_with_cookies(
        &prefs.yt_dlp_path,
        &prefs.ffmpeg_path,
        &prefs.ffprobe_path,
        &prefs.yt_dlp_cookies_browser,
        &prefs.yt_dlp_cookies_file,
    )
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

/// Returns activity history entries (newest first).
pub async fn list_history() -> Response {
    match store::list_history(200, None).await {
        Ok(entries) => Json(json!({ "entries": entries })).into_response(),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

/// Returns persisted user preferences.
pub async fn get_prefs() -> Response {
    match store::load_prefs().await {
        Ok(prefs) => Json(json!({ "prefs": prefs })).into_response(),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct UpdatePrefsPayload {
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub side_min: Option<bool>,
    #[serde(default)]
    pub zoom_pct: Option<u16>,
    #[serde(default)]
    pub fullscreen: Option<bool>,
    #[serde(default)]
    pub auto_upgrade: Option<bool>,
    #[serde(default)]
    pub auto_logout_mins: Option<u32>,
    #[serde(default)]
    pub volume_pct: Option<u8>,
    #[serde(default)]
    pub accent: Option<String>,
    #[serde(default)]
    pub error_reports: Option<bool>,
    #[serde(default)]
    pub yt_dlp_cookies_browser: Option<String>,
    #[serde(default)]
    pub yt_dlp_cookies_file: Option<String>,
}

/// Persists UI preferences (theme, lang, side_min, zoom, fullscreen, auto_upgrade, volume, accent, cookies).
pub async fn update_prefs(AxumJson(payload): AxumJson<UpdatePrefsPayload>) -> Response {
    let mut prefs = store::load_prefs().await.unwrap_or_default();
    if let Some(theme) = payload.theme {
        prefs.theme = if theme == "light" {
            "light".into()
        } else {
            "dark".into()
        };
    }
    if let Some(lang) = payload.lang {
        prefs.lang = crate::i18n::Lang::from_code(&lang).code().to_string();
    }
    if let Some(side_min) = payload.side_min {
        prefs.side_min = side_min;
    }
    if let Some(zoom) = payload.zoom_pct {
        prefs.zoom_pct = normalize_zoom_pct(zoom);
    }
    if let Some(fs) = payload.fullscreen {
        prefs.fullscreen = fs;
    }
    if let Some(au) = payload.auto_upgrade {
        prefs.auto_upgrade = au;
    }
    if let Some(mins) = payload.auto_logout_mins {
        prefs.auto_logout_mins = normalize_auto_logout_mins(mins);
    }
    if let Some(pct) = payload.volume_pct {
        prefs.volume_pct = normalize_volume_pct(pct);
    }
    if let Some(accent) = payload.accent {
        prefs.accent = AccentColor::parse(&accent).unwrap_or_default();
    }
    if let Some(error_reports) = payload.error_reports {
        prefs.error_reports = error_reports;
    }
    if let Some(browser) = payload.yt_dlp_cookies_browser {
        prefs.yt_dlp_cookies_browser = browser.trim().to_ascii_lowercase();
    }
    if let Some(file) = payload.yt_dlp_cookies_file {
        prefs.yt_dlp_cookies_file = file.trim().to_string();
    }
    match store::save_prefs(&prefs).await {
        Ok(()) => Json(json!({ "ok": true, "prefs": prefs })).into_response(),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct CategoryPayload {
    pub name: String,
}

/// Creates a new UPPERCASE alphanumeric category (max 20 total, no special chars, no duplicates).
pub async fn create_category(AxumJson(payload): AxumJson<CategoryPayload>) -> Response {
    match store::create_category(&payload.name).await {
        Ok(category) => Json(json!({ "category": category }))
            .into_response()
            .with_status(StatusCode::CREATED),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

/// Renames an existing UPPERCASE alphanumeric category.
pub async fn update_category(
    Params(id): Params<i64>,
    AxumJson(payload): AxumJson<CategoryPayload>,
) -> Response {
    match store::update_category(id, &payload.name).await {
        Ok(category) => Json(json!({ "ok": true, "category": category })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct MoveCategoryAssetsPayload {
    #[serde(default)]
    pub target_category_id: Option<i64>,
}

/// Moves every asset from one category to another category (or uncategorized).
pub async fn move_category_assets(
    Params(id): Params<i64>,
    AxumJson(payload): AxumJson<MoveCategoryAssetsPayload>,
) -> Response {
    match store::move_all_assets_between_categories(id, payload.target_category_id).await {
        Ok(moved) => Json(json!({ "ok": true, "moved": moved })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize, Default)]
pub struct DeleteCategoryQuery {
    #[serde(default)]
    pub target_category_id: Option<i64>,
}

/// Deletes a category, optionally moving all its assets to `target_category_id` first.
pub async fn delete_category(
    Params(id): Params<i64>,
    Query(query): Query<DeleteCategoryQuery>,
) -> Response {
    match store::delete_category(id, query.target_category_id).await {
        Ok(moved) => Json(json!({ "ok": true, "moved": moved })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize, Default)]
pub struct UpdateCheckQuery {
    #[serde(default)]
    pub force: Option<String>,
}

fn fetch_github_latest_blocking() -> Result<Option<crate::domain::RemoteReleaseInfo>, String> {
    let mut cmd = std::process::Command::new(crate::media::system_tool("curl.exe", "curl"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: DoClip-Web-Updater",
            crate::domain::GITHUB_LATEST_RELEASE_API_URL,
        ])
        .output()
        .map_err(|err| format!("Failed to invoke curl: {err}"))?;
    if !out.status.success() {
        return Err("Unable to reach GitHub Releases API.".into());
    }
    let body = String::from_utf8_lossy(&out.stdout);
    crate::domain::parse_github_latest_release(
        &body,
        env!("CARGO_PKG_VERSION"),
        &[".exe", ".dmg", ".AppImage", ".deb"],
    )
}

/// Checks GitHub Releases (`latest`) against the running Web version (`CARGO_PKG_VERSION`).
/// Cached for 5 minutes unless `?force=1` is passed.
pub async fn check_updates(Query(query): Query<UpdateCheckQuery>) -> Response {
    let force = query
        .force
        .as_deref()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    let prefs = store::load_prefs().await.unwrap_or_default();
    if !force && !prefs.auto_upgrade {
        return Json(json!({
            "auto_upgrade": false,
            "current_version": env!("CARGO_PKG_VERSION"),
            "update_available": false,
            "latest": serde_json::Value::Null,
        }))
        .into_response();
    }

    if !force
        && let Ok(guard) = UPDATE_CHECK_CACHE.lock()
        && let Some(cached) = guard.as_ref()
        && cached.checked_at.elapsed() < Duration::from_secs(300)
    {
        return Json(json!({
            "auto_upgrade": prefs.auto_upgrade,
            "current_version": env!("CARGO_PKG_VERSION"),
            "update_available": cached.latest.is_some(),
            "latest": cached.latest,
        }))
        .into_response();
    }

    let fetched =
        tokio::task::spawn_blocking(|| telemetry::watch("update", fetch_github_latest_blocking()))
            .await;
    match fetched {
        Ok(Ok(latest)) => {
            if let Ok(mut guard) = UPDATE_CHECK_CACHE.lock() {
                *guard = Some(CachedUpdateCheck {
                    checked_at: Instant::now(),
                    latest: latest.clone(),
                });
            }
            Json(json!({
                "auto_upgrade": prefs.auto_upgrade,
                "current_version": env!("CARGO_PKG_VERSION"),
                "update_available": latest.is_some(),
                "latest": latest,
            }))
            .into_response()
        }
        Ok(Err(err)) => Json(json!({
            "auto_upgrade": prefs.auto_upgrade,
            "current_version": env!("CARGO_PKG_VERSION"),
            "update_available": false,
            "latest": serde_json::Value::Null,
            "error": err,
        }))
        .into_response(),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

/// Downloads official `yt-dlp.exe` into `%LOCALAPPDATA%\DoClip\bin\yt-dlp.exe`.
pub async fn install_ytdlp() -> Response {
    let result =
        tokio::task::spawn_blocking(|| telemetry::watch("update", media::install_yt_dlp_windows()))
            .await;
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
    #[serde(default)]
    pub parent_vault_id: Option<i64>,
}

pub async fn create_vault(AxumJson(payload): AxumJson<VaultPayload>) -> Response {
    let db_path = resolve_db_path();
    let default_root = store::resolve_default_vault_root(&db_path);
    let result = if payload.parent_vault_id.is_some() {
        store::create_vault_in_parent(
            &payload.name,
            payload.parent_vault_id,
            &payload.description,
            &default_root,
        )
        .await
    } else {
        store::create_vault(
            &payload.name,
            Some(payload.folder_path.as_str()),
            &payload.description,
            &default_root,
        )
        .await
    };
    match result {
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

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct VaultCoverUploadForm {
    #[validate(required)]
    pub cover: UploadedFile,
}

/// Validates (PNG/JPEG/WebP, 256..=4096 px, <= 5 MB, ratio <= 1.5:1) and stores a playlist cover image.
pub async fn upload_vault_cover(
    Params(id): Params<i64>,
    Valid(form): Valid<VaultCoverUploadForm>,
) -> Response {
    match store::set_vault_cover_from_file(id, form.cover.path()).await {
        Ok((vault, info)) => Json(json!({
            "ok": true,
            "vault": vault,
            "width": info.width,
            "height": info.height,
            "format": info.format.extension(),
        }))
        .into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

/// Removes a playlist's custom cover artwork and reverts to the default monogram tile.
pub async fn delete_vault_cover(Params(id): Params<i64>) -> Response {
    match store::clear_vault_cover(id).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize, Default)]
pub struct DeleteVaultQuery {
    #[serde(default)]
    pub delete_disk: String,
    #[serde(default)]
    pub target_vault_id: Option<i64>,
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
    match store::delete_vault_with_transfer(id, query.target_vault_id, mode).await {
        Ok(moved) => Json(json!({ "ok": true, "moved": moved })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct MoveVaultAssetsPayload {
    pub target_vault_id: i64,
}

/// Moves every asset from one Vault folder (playlist) to another Vault folder.
pub async fn move_vault_assets(
    Params(id): Params<i64>,
    AxumJson(payload): AxumJson<MoveVaultAssetsPayload>,
) -> Response {
    match store::move_all_assets_between_vaults(id, payload.target_vault_id).await {
        Ok(moved) => Json(json!({ "ok": true, "moved": moved })).into_response(),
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
    pub file_stem: Option<String>,
    #[serde(default)]
    pub category_id: Option<i64>,
    #[serde(default)]
    pub vault_id: Option<i64>,
}

pub async fn update_asset(
    Params(id): Params<i64>,
    AxumJson(payload): AxumJson<UpdateAssetPayload>,
) -> Response {
    match store::edit_asset_full(
        id,
        &payload.title,
        payload.file_stem.as_deref(),
        payload.category_id,
        payload.vault_id,
    )
    .await
    {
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

/// Extracts `.mp3` audio from an existing video asset directly into `<vault>/audio/`.
/// Blocks extracting the same audio twice and enforces global name uniqueness.
pub async fn extract_asset_mp3(Params(id): Params<i64>) -> Response {
    let Ok(Some(asset)) = store::find_asset(id).await else {
        return json_err(StatusCode::NOT_FOUND, "Vídeo não encontrado.");
    };
    if asset.format.eq_ignore_ascii_case("mp3") {
        return json_err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Este asset já é um arquivo de áudio (.mp3).",
        );
    }
    let clean_audio_stem = match store::assert_audio_not_extracted_yet(&asset).await {
        Ok(s) => s,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    };
    let Ok(Some(vault)) = store::find_vault(asset.vault_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Pasta (Vault) não encontrada.");
    };
    let tools = resolve_tools().await;
    let video_path = PathBuf::from(&asset.file_path);
    let vault_dir = PathBuf::from(&vault.folder_path);

    let title = asset.title.clone();
    let processed = match tokio::task::spawn_blocking(move || {
        telemetry::watch_media(
            "mp3",
            &tools,
            &[&clean_audio_stem, &title],
            &[],
            media::extract_audio_mp3(&tools, &video_path, &vault_dir, &clean_audio_stem),
        )
    })
    .await
    {
        Ok(Ok(res)) => res,
        Ok(Err(err)) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };

    let record = NewAssetRecord {
        vault_id: vault.id,
        category_id: asset.category_id,
        title: processed.title,
        file_name: processed.file_name,
        file_path: processed.file_path.to_string_lossy().to_string(),
        format: "mp3".into(),
        platform: asset.platform,
        source_url: format!("extracted:{id}"),
        duration_secs: processed.duration_secs,
        width: 0,
        height: 0,
        size_bytes: processed.size_bytes,
        thumbnail_path: String::new(),
    };

    match store::create_asset_with_compressed(&record, processed.compressed).await {
        Ok(new_id) => {
            let created = store::find_asset(new_id).await.ok().flatten();
            Json(json!({ "asset": created }))
                .into_response()
                .with_status(StatusCode::CREATED)
        }
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct MediaUploadForm {
    #[validate(required)]
    pub media: UploadedFile,
    #[serde(default)]
    pub vault_id: Option<String>,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub custom_name: Option<String>,
}

/// Uploads a local video (`.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, ...) or audio
/// (`.mp3`, `.wav`, `.m4a`, `.ogg`, `.flac`, ...) into a pre-created playlist OR without a
/// playlist (defaults to `exports/outros/`), enforcing <= 2 h and auto-compressing via FFmpeg.
pub async fn upload_media_asset(Valid(form): Valid<MediaUploadForm>) -> Response {
    let requested_vault_id = form
        .vault_id
        .as_deref()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .filter(|&id| id > 0);
    let category_id = form
        .category_id
        .as_deref()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .filter(|&id| id > 0);
    let db_path = resolve_db_path();
    let default_vault_root = store::resolve_default_vault_root(&db_path);
    let vault =
        match store::resolve_upload_target_vault(requested_vault_id, &default_vault_root).await {
            Ok(v) => v,
            Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
        };

    let archived_path = archive_uploaded_file(&form.media).await;
    let custom_name = form
        .custom_name
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            std::path::Path::new(form.media.client_name())
                .file_stem()
                .and_then(|s| s.to_str())
                .map(ToString::to_string)
        });
    let tools = resolve_tools().await;
    let thumb_dir = store::resolve_thumb_dir(&db_path);
    let out_dir = PathBuf::from(&vault.folder_path);

    run_detached(async move {
        let processed = match tokio::task::spawn_blocking(move || {
            telemetry::watch_media(
                "upload",
                &tools,
                &[
                    custom_name.as_deref().unwrap_or_default(),
                    file_stem(&archived_path),
                ],
                &[],
                media::import_local_media_to_vault(
                    &tools,
                    &archived_path,
                    custom_name.as_deref(),
                    &out_dir,
                    &thumb_dir,
                ),
            )
        })
        .await
        {
            Ok(Ok(res)) => res,
            Ok(Err(err)) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
            Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
        };

        let record = NewAssetRecord {
            vault_id: vault.id,
            category_id,
            title: processed.title,
            file_name: processed.file_name,
            file_path: processed.file_path.to_string_lossy().to_string(),
            format: processed.format.extension().to_string(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: processed.duration_secs,
            width: processed.width,
            height: processed.height,
            size_bytes: processed.size_bytes,
            thumbnail_path: processed.thumbnail_path.to_string_lossy().to_string(),
        };
        match store::create_asset_with_compressed(&record, processed.compressed).await {
            Ok(id) => {
                let asset = store::find_asset(id).await.ok().flatten();
                Json(json!({ "ok": true, "asset": asset }))
                    .into_response()
                    .with_status(StatusCode::CREATED)
            }
            Err(err) => {
                let err = err.to_string();
                telemetry::capture("database", &err, |report| report);
                json_err(StatusCode::UNPROCESSABLE_ENTITY, err)
            }
        }
    })
    .await
}

#[derive(Deserialize, Default)]
pub struct CompressAssetsPayload {
    #[serde(default)]
    pub vault_id: Option<i64>,
    #[serde(default)]
    pub asset_id: Option<i64>,
}

/// Compresses all uncompressed `.mp4` and `.mp3` assets (filtered by optional `vault_id` or `asset_id`),
/// skipping every asset already marked `compressed == true`.
pub async fn compress_assets(AxumJson(payload): AxumJson<CompressAssetsPayload>) -> Response {
    let tools = resolve_tools().await;
    if tools.ffmpeg.is_none() {
        return json_err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "FFmpeg not found. Install FFmpeg to compress videos and audios.",
        );
    }
    let snap = match store::load_snapshot().await {
        Ok(s) => s,
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };
    let targets: Vec<_> = snap
        .assets
        .into_iter()
        .filter(|a| payload.asset_id.is_none_or(|aid| a.id == aid))
        .filter(|a| payload.vault_id.is_none_or(|vid| a.vault_id == vid))
        .collect();

    let mut summary = media::CompressionBatchSummary::default();
    for asset in targets {
        if asset.compressed {
            summary.skipped_already_compressed += 1;
            continue;
        }
        let fmt = if asset.format.eq_ignore_ascii_case("mp3") {
            DownloadFormat::Mp3
        } else {
            DownloadFormat::Mp4
        };
        let path = PathBuf::from(&asset.file_path);
        let t = tools.clone();
        let title = asset.title.clone();
        let res = tokio::task::spawn_blocking(move || {
            telemetry::watch_media(
                "compress",
                &t,
                &[&title],
                &[("format", fmt.extension())],
                media::compress_media_in_place(&t, &path, fmt),
            )
        })
        .await;
        match res {
            Ok(Ok(info)) => {
                let _ = store::mark_asset_compressed(
                    asset.id,
                    info.final_bytes,
                    info.width,
                    info.height,
                    info.saved_bytes,
                )
                .await;
                summary.compressed_count += 1;
                summary.saved_bytes = summary.saved_bytes.saturating_add(info.saved_bytes);
            }
            _ => {
                summary.failed_count += 1;
            }
        }
    }

    Json(json!({
        "ok": true,
        "compressed_count": summary.compressed_count,
        "skipped_already_compressed": summary.skipped_already_compressed,
        "failed_count": summary.failed_count,
        "saved_bytes": summary.saved_bytes,
    }))
    .into_response()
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
    let clean_name = match store::assert_unique_asset_name(&payload.custom_name, None).await {
        Ok(name) => name,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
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
        custom_name: clean_name,
        format,
        output_dir: PathBuf::from(&vault.folder_path),
        thumb_dir,
    };

    let processed = match tokio::task::spawn_blocking(move || {
        telemetry::watch_media(
            "download",
            &tools,
            &[&req.custom_name],
            &[
                ("platform", platform.as_str()),
                ("format", format.extension()),
            ],
            media::download_from_platform(&tools, &req),
        )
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

    match store::create_asset_with_compressed(&record, processed.compressed).await {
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
pub struct ProbePayload {
    pub platform: String,
    pub url: String,
}

/// Stage 1 of 2-stage download: fetches remote video metadata + preview thumbnail URL.
pub async fn probe_download(AxumJson(payload): AxumJson<ProbePayload>) -> Response {
    let platform = match payload.platform.parse::<MediaPlatform>() {
        Ok(p) => p,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };
    if let Err(err) = platform.validate_url(&payload.url) {
        return json_err(StatusCode::UNPROCESSABLE_ENTITY, err);
    }
    let tools = resolve_tools().await;
    let url = payload.url.clone();
    match tokio::task::spawn_blocking(move || {
        telemetry::watch_media(
            "probe",
            &tools,
            &[],
            &[("platform", platform.as_str())],
            media::probe_remote_url(&tools, &url),
        )
    })
    .await
    {
        Ok(Ok(probe)) => Json(json!({
            "title": probe.title,
            "duration_secs": probe.duration_secs,
            "width": probe.width,
            "height": probe.height,
            "thumbnail_url": probe.thumbnail_url,
            "uploader": probe.uploader,
        }))
        .into_response(),
        Ok(Err(err)) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

/// Stage 2 of 2-stage download: starts async download job streaming live 0..100% progress.
pub async fn start_download_job(AxumJson(payload): AxumJson<DownloadPayload>) -> Response {
    let platform = match payload.platform.parse::<MediaPlatform>() {
        Ok(p) => p,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };
    if let Err(err) = platform.validate_url(&payload.url) {
        return json_err(StatusCode::UNPROCESSABLE_ENTITY, err);
    }
    let clean_name = match store::assert_unique_asset_name(&payload.custom_name, None).await {
        Ok(name) => name,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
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

    let job_id = format!("dl-{}", NEXT_JOB_ID.fetch_add(1, Ordering::Relaxed));
    if let Ok(mut jobs) = DOWNLOAD_JOBS.lock() {
        jobs.insert(
            job_id.clone(),
            DownloadJobState {
                job_id: job_id.clone(),
                stage: "downloading".into(),
                percent: 0.0,
                asset: None,
                error: None,
            },
        );
    }

    let tools = resolve_tools().await;
    let db_path = resolve_db_path();
    let thumb_dir = store::resolve_thumb_dir(&db_path);
    let job_id_bg = job_id.clone();

    // Not `tokio::spawn`: that drops the application context the store needs to save the asset.
    laravel::task::spawn(async move {
        let req = DownloadRequest {
            platform,
            url: payload.url.clone(),
            custom_name: clean_name,
            format,
            output_dir: PathBuf::from(&vault.folder_path),
            thumb_dir,
        };
        let jid_progress = job_id_bg.clone();
        let res = tokio::task::spawn_blocking(move || {
            let result =
                media::download_from_platform_with_progress(&tools, &req, None, move |pct| {
                    if let Ok(mut jobs) = DOWNLOAD_JOBS.lock()
                        && let Some(job) = jobs.get_mut(&jid_progress)
                    {
                        job.percent = pct;
                    }
                });
            telemetry::watch_media(
                "download",
                &tools,
                &[&req.custom_name],
                &[
                    ("platform", platform.as_str()),
                    ("format", format.extension()),
                ],
                result,
            )
        })
        .await;

        match res {
            Ok(Ok(processed)) => {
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
                        if let Ok(mut jobs) = DOWNLOAD_JOBS.lock()
                            && let Some(job) = jobs.get_mut(&job_id_bg)
                        {
                            job.stage = "done".into();
                            job.percent = 100.0;
                            job.asset = asset;
                        }
                    }
                    Err(err) => {
                        let err = err.to_string();
                        telemetry::capture("database", &err, |report| report);
                        if let Ok(mut jobs) = DOWNLOAD_JOBS.lock()
                            && let Some(job) = jobs.get_mut(&job_id_bg)
                        {
                            job.stage = "error".into();
                            job.error = Some(err);
                        }
                    }
                }
            }
            Ok(Err(err)) => {
                if let Ok(mut jobs) = DOWNLOAD_JOBS.lock()
                    && let Some(job) = jobs.get_mut(&job_id_bg)
                {
                    job.stage = "error".into();
                    job.error = Some(err);
                }
            }
            Err(err) => {
                let err = err.to_string();
                telemetry::capture("server", &err, |report| report);
                if let Ok(mut jobs) = DOWNLOAD_JOBS.lock()
                    && let Some(job) = jobs.get_mut(&job_id_bg)
                {
                    job.stage = "error".into();
                    job.error = Some(err);
                }
            }
        }
    });

    Json(json!({ "job_id": job_id }))
        .into_response()
        .with_status(StatusCode::ACCEPTED)
}

/// Polls live progress (0..100%) for a background download job.
pub async fn download_job_status(Params(id): Params<String>) -> Response {
    let job = DOWNLOAD_JOBS
        .lock()
        .ok()
        .and_then(|jobs| jobs.get(&id).cloned());
    match job {
        Some(state) => Json(state).into_response(),
        None => json_err(StatusCode::NOT_FOUND, "Job de download não encontrado."),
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
        telemetry::watch_media(
            "probe",
            &probe_tools,
            &[file_stem(&probe_path)],
            &[],
            media::probe_local_media(&probe_tools, &probe_path),
        )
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

    let processed = match tokio::task::spawn_blocking(move || {
        telemetry::watch_media(
            "edit",
            &tools,
            &[&req.output_name, file_stem(&req.input_path)],
            &[],
            media::edit_video(&tools, &req),
        )
    })
    .await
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

    match store::create_asset_with_compressed(&record, processed.compressed).await {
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
    run_detached(execute_edit(EditParams {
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
    }))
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

    let archived_path = archive_uploaded_file(&form.video).await;
    run_detached(execute_edit(EditParams {
        input_path: archived_path,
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
    }))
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
    /// 1-based parts to generate; all of them when omitted.
    #[serde(default)]
    pub parts: Option<Vec<usize>>,
}

/// Parses the comma-separated `parts` field of the multipart split form.
fn parse_parts(raw: Option<&str>) -> Result<Option<Vec<usize>>, String> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    raw.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            part.parse::<usize>()
                .map_err(|_| format!("Parte inválida: '{part}'."))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

async fn execute_split60(
    input_path: PathBuf,
    base_name: String,
    vault_id: i64,
    category_id: Option<i64>,
    parts: Option<Vec<usize>>,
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
        parts,
    };

    let (segments, outputs) = match tokio::task::spawn_blocking(move || {
        telemetry::watch_media(
            "split",
            &tools,
            &[&req.base_name, file_stem(&req.input_path)],
            &[],
            media::split_video_60s(&tools, &req),
        )
    })
    .await
    {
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
        match store::create_asset(&record).await {
            Ok(id) => {
                if let Ok(Some(asset)) = store::find_asset(id).await {
                    created_assets.push(asset);
                }
            }
            Err(err) => telemetry::capture("database", &err.to_string(), |report| report),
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
    run_detached(execute_split60(
        PathBuf::from(&src.file_path),
        payload.base_name,
        payload.vault_id,
        payload.category_id,
        payload.parts,
    ))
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
    #[serde(default)]
    pub parts: Option<String>,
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
    let parts = match parse_parts(form.parts.as_deref()) {
        Ok(parts) => parts,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };

    let archived_path = archive_uploaded_file(&form.video).await;
    run_detached(execute_split60(
        archived_path,
        base_name,
        vault_id,
        category_id,
        parts,
    ))
    .await
}

const PENDING_TOTP: &str = "pending_totp";
const TOTP_ALREADY_ENABLED: &str = "2FA is already enabled. Disable it before setting it up again.";

/// The secret being enrolled. It stays in the session, so `enable` never takes one from the client.
#[derive(Serialize, Deserialize)]
struct PendingTotp {
    username: String,
    secret_base32: String,
}

/// Returns whether offline 2FA (TOTP) is currently enabled for the signed-in user.
pub async fn get_totp_status(session: Session) -> Response {
    let Some(user) = signed_in(&session) else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let enabled = store::is_totp_enabled(&user.username)
        .await
        .unwrap_or(false);
    Json(json!({ "enabled": enabled, "username": user.username })).into_response()
}

/// Generates a fresh offline TOTP secret + inline SVG QR code for Google Authenticator enrollment.
pub async fn start_totp_setup(session: Session) -> Response {
    let Some(user) = signed_in(&session) else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    match store::is_totp_enabled(&user.username).await {
        Ok(false) => {}
        Ok(true) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, TOTP_ALREADY_ENABLED),
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
    match auth::build_totp_setup(&user.username) {
        Ok(setup) => {
            session.put(
                PENDING_TOTP,
                &PendingTotp {
                    username: user.username,
                    secret_base32: setup.secret_base32.clone(),
                },
            );
            Json(json!({
                "secret_base32": setup.secret_base32,
                "formatted_secret": setup.formatted_secret,
                "otpauth_uri": setup.otpauth_uri,
                "qr_svg": setup.qr_svg,
            }))
            .into_response()
        }
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err),
    }
}

#[derive(Deserialize)]
pub struct EnableTotpPayload {
    pub password: String,
    pub code: String,
}

/// Verifies a live 6-digit Google Authenticator code and activates offline 2FA in SQLite.
pub async fn enable_totp(
    session: Session,
    AxumJson(payload): AxumJson<EnableTotpPayload>,
) -> Response {
    let Some(user) = signed_in(&session) else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let users = match store::list_users().await {
        Ok(users) => users,
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };
    if auth::authenticate_with_users(&user.username, &payload.password, &users).is_none() {
        return json_err(StatusCode::UNPROCESSABLE_ENTITY, "Wrong current password.");
    }
    let Some(pending) = session
        .get::<PendingTotp>(PENDING_TOTP)
        .filter(|pending| pending.username == user.username)
    else {
        return json_err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Start the 2FA setup again.",
        );
    };
    match store::enable_user_totp(&user.username, &pending.secret_base32, &payload.code).await {
        Ok(()) => {
            session.forget(PENDING_TOTP);
            Json(json!({ "ok": true, "enabled": true })).into_response()
        }
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[derive(Deserialize)]
pub struct DisableTotpPayload {
    pub credential: String,
}

/// Disables offline 2FA after confirming the user's current password or a live 6-digit TOTP code.
pub async fn disable_totp(
    session: Session,
    AxumJson(payload): AxumJson<DisableTotpPayload>,
) -> Response {
    let Some(user) = signed_in(&session) else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    match store::disable_user_totp(&user.username, &payload.credential).await {
        Ok(()) => Json(json!({ "ok": true, "enabled": false })).into_response(),
        Err(err) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_parts;

    #[test]
    fn upload_part_list_is_optional_and_strict() {
        assert_eq!(parse_parts(None), Ok(None));
        assert_eq!(parse_parts(Some("1, 3")), Ok(Some(vec![1, 3])));
        // An empty list is passed on, so the pipeline rejects it instead of generating all.
        assert_eq!(parse_parts(Some("")), Ok(Some(Vec::new())));
        assert!(parse_parts(Some("1,x")).is_err());
    }
}
