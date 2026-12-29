use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use axum::extract::Query;
use laravel::axum::Json as AxumJson;
use laravel::http::{IntoResponse, Json, Response, StatusCode, UploadedFile};
use laravel::routing::Params;
use laravel::session::Session;
use laravel::validation::{Valid, Validate};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::archive_export::{self, ArchiveFormat};
use crate::auth;
use crate::config::paths::Paths;
use crate::domain::{
    AccentColor, CropRect, DownloadFormat, MediaAsset, MediaPlatform, SubtitleFormat, TrimRange,
    VaultFolder, detect_upload_format, normalize_auto_logout_mins, normalize_volume_pct,
    normalize_zoom_pct, parse_timestamp, sanitize_filename, validate_asset_name,
    vault_media_subdir,
};
use crate::history_export::{self, HistoryExportFormat};
use crate::http::guard::current_session;
use crate::http::handlers::pages::sign_in;
use crate::http::inertia::current_tools_status;
use crate::http::jobs::{self, DownloadOutcome, Exclusive, PublicSubtitleFile};
use crate::media::{self, DownloadRequest, EditRequest, ProcessedMedia, Split60Request};
use crate::store::{self, NewAssetRecord, VaultDeleteMode};
use crate::telemetry;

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

/// Runs a job on an uploaded file. The browser still has the original, so the copy in `uploads/` is
/// only kept when the job used it.
async fn run_on_upload(
    upload: PathBuf,
    job: impl Future<Output = Response> + Send + 'static,
) -> Response {
    run_detached(async move {
        let response = job.await;
        if !response.status().is_success() {
            let _ = tokio::fs::remove_file(upload).await;
        }
        response
    })
    .await
}

/// `None` when the same work is already running in this library.
fn start_exclusive(work: &str) -> Option<Exclusive> {
    Exclusive::start(format!("{work} in {}", resolve_db_path().display()))
}

/// Adds a finished file to the library, or removes the file when that fails.
async fn save_output(
    output: ProcessedMedia,
    vault_id: i64,
    category_id: Option<i64>,
    platform: &str,
    source_url: String,
) -> Result<Option<MediaAsset>, String> {
    let record = NewAssetRecord {
        vault_id,
        category_id,
        title: output.title.clone(),
        file_name: output.file_name.clone(),
        file_path: output.file_path.to_string_lossy().into_owned(),
        format: output.format.extension().to_string(),
        platform: platform.to_string(),
        source_url,
        duration_secs: output.duration_secs,
        width: output.width,
        height: output.height,
        size_bytes: output.size_bytes,
        thumbnail_path: output.thumbnail_path.to_string_lossy().into_owned(),
    };
    match store::create_asset_with_compressed(&record, output.compressed).await {
        Ok(id) => Ok(store::find_asset(id).await.ok().flatten()),
        Err(err) => {
            // The desktop app can have registered the file in a folder scan: then it is not ours.
            if matches!(
                store::is_file_registered(&record.file_path).await,
                Ok(false)
            ) {
                media::discard_output(&output);
            }
            Err(err.to_string())
        }
    }
}

fn asset_response(saved: Result<Option<MediaAsset>, String>) -> Response {
    match saved {
        Ok(asset) => Json(json!({ "ok": true, "asset": asset }))
            .into_response()
            .with_status(StatusCode::CREATED),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err),
    }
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
    .with_lang(crate::i18n::Lang::from_code(&prefs.lang))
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

#[derive(Deserialize, Default)]
pub struct ExportHistoryQuery {
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub q: String,
}

/// Downloads the user's activity history as `.txt`, `.csv`, `.json`, `.xlsx`, or `.pdf`.
pub async fn export_history(Query(query): Query<ExportHistoryQuery>) -> Response {
    let raw_fmt = if query.format.trim().is_empty() {
        "csv"
    } else {
        query.format.trim()
    };
    let format = match raw_fmt.parse::<HistoryExportFormat>() {
        Ok(fmt) => fmt,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };
    let snap = match store::load_snapshot().await {
        Ok(s) => s,
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };
    let entries = match store::list_history(5_000, None).await {
        Ok(e) => e,
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };

    const MEDIA_ACTIONS: &[&str] = &[
        "download_completed",
        "video_edited",
        "video_split_60s",
        "audio_extracted_mp3",
        "upload_imported",
    ];
    let action_filter = query.action.trim();
    let needle = query.q.trim().to_ascii_lowercase();
    let filtered: Vec<_> = entries
        .into_iter()
        .filter(|entry| {
            let action_ok = match action_filter {
                "" | "all" => true,
                "organisation" => !MEDIA_ACTIONS.contains(&entry.action.as_str()),
                other => entry.action == other,
            };
            let search_ok = needle.is_empty()
                || [&entry.title, &entry.details, &entry.source_url]
                    .iter()
                    .any(|field| field.to_ascii_lowercase().contains(&needle));
            action_ok && search_ok
        })
        .collect();

    let rows = history_export::build_export_rows(&filtered, &snap.assets);
    let now = chrono::Local::now();
    let exported_at = now.format("%d/%m/%Y %H:%M").to_string();
    let stamp = now.format("%Y%m%d-%H%M%S").to_string();
    let filename = format.default_filename(&stamp);
    let body = history_export::export_history_bytes(&rows, format, &exported_at);

    match http::Response::builder()
        .status(StatusCode::OK)
        .header(http::header::CONTENT_TYPE, format.mime_type())
        .header(
            http::header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        )
        .header(http::header::CACHE_CONTROL, "no-store")
        .body(axum::body::Body::from(body))
    {
        Ok(resp) => Response::from_http(resp),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[derive(Deserialize, Default)]
pub struct ExportVaultArchiveQuery {
    #[serde(default)]
    pub format: String,
}

/// Packages a single playlist or artist/parent folder (with all child playlists) into `.zip` or `.rar`.
pub async fn export_vault_archive(
    Params(id): Params<i64>,
    Query(query): Query<ExportVaultArchiveQuery>,
) -> Response {
    let raw_fmt = if query.format.trim().is_empty() {
        "zip"
    } else {
        query.format.trim()
    };
    let format = match raw_fmt.parse::<ArchiveFormat>() {
        Ok(fmt) => fmt,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };
    let snap = match store::load_snapshot().await {
        Ok(s) => s,
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };
    let Some(vault) = snap.vaults.iter().find(|v| v.id == id) else {
        return json_err(StatusCode::NOT_FOUND, format!("Playlist #{id} not found."));
    };
    let filename = format.default_filename(&vault.name);
    let tmp_path = std::env::temp_dir().join(format!(
        "doclip_export_{}_{filename}",
        media::unique_token()
    ));
    let tmp_for_job = tmp_path.clone();
    let vaults = snap.vaults;
    let assets = snap.assets;
    let result = tokio::task::spawn_blocking(move || {
        archive_export::export_vault_archive(id, &vaults, &assets, format, &tmp_for_job)
    })
    .await;

    match result {
        Ok(Ok(_summary)) => match tokio::fs::read(&tmp_path).await {
            Ok(bytes) => {
                let _ = tokio::fs::remove_file(&tmp_path).await;
                match http::Response::builder()
                    .status(StatusCode::OK)
                    .header(http::header::CONTENT_TYPE, format.mime_type())
                    .header(
                        http::header::CONTENT_DISPOSITION,
                        format!("attachment; filename=\"{filename}\""),
                    )
                    .header(http::header::CACHE_CONTROL, "no-store")
                    .body(axum::body::Body::from(bytes))
                {
                    Ok(resp) => Response::from_http(resp),
                    Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
                }
            }
            Err(err) => {
                let _ = tokio::fs::remove_file(&tmp_path).await;
                json_err(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to read exported archive: {err}"),
                )
            }
        },
        Ok(Err(err)) => {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            json_err(StatusCode::UNPROCESSABLE_ENTITY, err)
        }
        Err(err) => {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Archive export worker failed: {err}"),
            )
        }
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
    pub repeat: Option<bool>,
    #[serde(default)]
    pub accent: Option<String>,
    #[serde(default)]
    pub error_reports: Option<bool>,
    #[serde(default)]
    pub yt_dlp_cookies_browser: Option<String>,
    #[serde(default)]
    pub yt_dlp_cookies_file: Option<String>,
}

/// Persists UI preferences (theme, lang, side_min, zoom, fullscreen, auto_upgrade, volume, repeat,
/// accent, cookies).
pub async fn update_prefs(AxumJson(payload): AxumJson<UpdatePrefsPayload>) -> Response {
    let saved = store::update_prefs(|prefs| {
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
        if let Some(repeat) = payload.repeat {
            prefs.repeat = repeat;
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
    })
    .await;
    match saved {
        Ok(prefs) => Json(json!({ "ok": true, "prefs": prefs })).into_response(),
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

/// Lists companion subtitle files for an existing clip without exposing local host paths.
pub async fn list_asset_subtitles(Params(id): Params<i64>) -> Response {
    let Ok(Some(asset)) = store::find_asset(id).await else {
        return json_err(StatusCode::NOT_FOUND, "Asset não encontrado.");
    };
    let asset_path = PathBuf::from(&asset.file_path);
    let subtitles = tokio::task::spawn_blocking(move || {
        media::list_clip_subtitles(&asset_path)
            .iter()
            .map(PublicSubtitleFile::from)
            .collect::<Vec<_>>()
    })
    .await
    .unwrap_or_default();
    Json(json!({ "subtitles": subtitles })).into_response()
}

/// Extracts `.mp3` audio from an existing video asset directly into `<vault>/audio/`.
/// Blocks extracting the same audio twice and enforces global name uniqueness.
pub async fn extract_asset_mp3(Params(id): Params<i64>) -> Response {
    run_detached(extract_mp3(id)).await
}

async fn extract_mp3(id: i64) -> Response {
    let Some(_running) = start_exclusive(&format!("mp3 of {id}")) else {
        return json_err(
            StatusCode::CONFLICT,
            "The audio of this video is already being extracted.",
        );
    };
    let Ok(Some(asset)) = store::find_asset(id).await else {
        return json_err(StatusCode::NOT_FOUND, "Vídeo não encontrado.");
    };
    if asset.is_audio() {
        return json_err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Este asset já é um arquivo de áudio.",
        );
    }
    let audio_stem = match store::assert_audio_not_extracted_yet(&asset).await {
        Ok(s) => s,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    };
    let Ok(Some(vault)) = store::find_vault(asset.vault_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Pasta (Vault) não encontrada.");
    };
    let vault_dir = PathBuf::from(&vault.folder_path);
    // A file the library does not know, left by an interrupted extraction for example, must not
    // block this one. It can also be the user's, so it is not overwritten.
    let audio_dir = vault_media_subdir(&vault_dir, "mp3");
    let audio_stem = match store::first_free_asset_name(&audio_stem, &audio_dir, "mp3").await {
        Ok(s) => s,
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };
    let tools = resolve_tools().await;
    let video_path = PathBuf::from(&asset.file_path);

    let title = asset.title;
    let processed = match tokio::task::spawn_blocking(move || {
        telemetry::watch_media(
            "mp3",
            &tools,
            &[&audio_stem, &title],
            &[],
            media::extract_audio_mp3(&tools, &video_path, &vault_dir, &audio_stem),
        )
    })
    .await
    {
        Ok(Ok(res)) => res,
        Ok(Err(err)) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };

    asset_response(
        save_output(
            processed,
            vault.id,
            asset.category_id,
            &asset.platform,
            format!("extracted:{id}"),
        )
        .await,
    )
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
    let default_vault_root = store::resolve_default_vault_root(&resolve_db_path());
    let vault =
        match store::resolve_upload_target_vault(requested_vault_id, &default_vault_root).await {
            Ok(v) => v,
            Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
        };

    let upload = archive_uploaded_file(&form.media).await;
    let typed_name = form.custom_name.filter(|s| !s.trim().is_empty());
    let source_name = file_stem(Path::new(form.media.client_name())).to_string();
    run_on_upload(
        upload.clone(),
        execute_import(upload, typed_name, source_name, vault, category_id),
    )
    .await
}

/// A name the user typed is refused when it is taken. One that comes from the file gets a number.
async fn import_name(
    typed_name: Option<&str>,
    source_name: &str,
    upload: &Path,
    target_dir: &Path,
    ext: &str,
) -> Result<String, String> {
    let wanted = media::import_stem(typed_name.or(Some(source_name)), upload);
    if typed_name.is_none() {
        return store::first_free_asset_name(&wanted, target_dir, ext)
            .await
            .map_err(|err| err.to_string());
    }
    let name = store::assert_unique_asset_name(&wanted, None)
        .await
        .map_err(|err| err.to_string())?;
    if target_dir.join(format!("{name}.{ext}")).exists() {
        return Err(format!(
            "File '{name}.{ext}' already exists. Choose a unique name."
        ));
    }
    Ok(name)
}

async fn execute_import(
    upload: PathBuf,
    typed_name: Option<String>,
    source_name: String,
    vault: VaultFolder,
    category_id: Option<i64>,
) -> Response {
    let ext = match detect_upload_format(&upload) {
        Ok(format) => format.extension(),
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };
    let out_dir = PathBuf::from(&vault.folder_path);
    let target_dir = vault_media_subdir(&out_dir, ext);
    let name = match import_name(
        typed_name.as_deref(),
        &source_name,
        &upload,
        &target_dir,
        ext,
    )
    .await
    {
        Ok(name) => name,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };

    let tools = resolve_tools().await;
    let thumb_dir = store::resolve_thumb_dir(&resolve_db_path());
    let processed = match tokio::task::spawn_blocking(move || {
        telemetry::watch_media(
            "upload",
            &tools,
            &[&name, &source_name, file_stem(&upload)],
            &[],
            media::import_local_media_to_vault(&tools, &upload, Some(&name), &out_dir, &thumb_dir),
        )
    })
    .await
    {
        Ok(Ok(res)) => res,
        Ok(Err(err)) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };

    asset_response(save_output(processed, vault.id, category_id, "local", String::new()).await)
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
    run_detached(execute_compress(payload)).await
}

async fn execute_compress(payload: CompressAssetsPayload) -> Response {
    // It goes on after the tab is closed, so a second click could reach the same files.
    let Some(_running) = start_exclusive("compress") else {
        return json_err(
            StatusCode::CONFLICT,
            "A compression is already running. Wait for it to finish.",
        );
    };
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
        let Some(fmt) = DownloadFormat::parse(&asset.format) else {
            summary.skipped_already_compressed += 1;
            continue;
        };
        if fmt.is_lossless() {
            summary.skipped_already_compressed += 1;
            continue;
        }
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
    /// Empty asks the server to tell the site from the link.
    #[serde(default)]
    pub platform: String,
    pub url: String,
    #[serde(default)]
    pub custom_name: String,
    #[serde(default = "default_mp4")]
    pub format: String,
    pub vault_id: i64,
    #[serde(default)]
    pub category_id: Option<i64>,
    #[serde(default)]
    pub max_height: Option<u32>,
    #[serde(default)]
    pub subtitle_lang: Option<String>,
    #[serde(default)]
    pub subtitle_format: Option<String>,
    #[serde(default)]
    pub subtitle_auto: Option<bool>,
    #[serde(default)]
    pub subtitles_only: Option<bool>,
}

fn default_mp4() -> String {
    "mp4".into()
}

struct PreparedDownload {
    request: DownloadRequest,
    vault_id: i64,
    category_id: Option<i64>,
    /// Keeps the name taken: the library only knows it when the download ends.
    name: Exclusive,
}

enum DownloadRunResult {
    Completed {
        asset: Option<Box<MediaAsset>>,
        subtitles: Vec<PublicSubtitleFile>,
    },
    Cancelled,
}

/// The site a link downloads from: the one the caller names, or else the one the link is from.
fn platform_of(named: &str, url: &str) -> Result<MediaPlatform, String> {
    if named.is_empty() {
        return MediaPlatform::detect_from_url(url).ok_or_else(|| {
            "Este link não é suportado ou aponta para um endereço privado/inválido.".to_string()
        });
    }
    let platform: MediaPlatform = named.parse()?;
    platform.validate_url(url)?;
    Ok(platform)
}

/// Checks everything that can be checked before the download starts.
async fn prepare_download(
    payload: DownloadPayload,
) -> Result<PreparedDownload, (StatusCode, String)> {
    let refuse = |err: String| (StatusCode::UNPROCESSABLE_ENTITY, err);
    let platform = platform_of(&payload.platform, &payload.url).map_err(refuse)?;
    let format: DownloadFormat = payload.format.parse().map_err(refuse)?;
    let clean_name = validate_asset_name(&payload.custom_name).map_err(refuse)?;
    let subtitle_lang = payload
        .subtitle_lang
        .map(|lang| lang.trim().to_string())
        .filter(|lang| !lang.is_empty());
    let subtitle_format = match payload
        .subtitle_format
        .as_deref()
        .map(str::trim)
        .filter(|fmt| !fmt.is_empty())
    {
        Some(raw) => Some(SubtitleFormat::parse(raw).ok_or_else(|| {
            refuse(format!(
                "Formato de legenda inválido '{raw}'. Use srt, vtt, ass ou ssa."
            ))
        })?),
        None => None,
    };
    let subtitle_auto = payload.subtitle_auto.unwrap_or(false);
    let subtitles_only = payload.subtitles_only.unwrap_or(false);
    if subtitles_only && subtitle_lang.is_none() {
        return Err(refuse(
            "Selecione um idioma de legenda antes de baixar só a legenda.".into(),
        ));
    }
    let lock_kind = if subtitles_only { "subs" } else { "media" };
    // Taken before asking the library, or a download that ends in between would go unnoticed.
    let name = start_exclusive(&format!(
        "download of {} ({lock_kind})",
        clean_name.to_lowercase()
    ))
    .ok_or_else(|| refuse(format!("'{clean_name}' is already being downloaded.")))?;
    let custom_name = if subtitles_only {
        clean_name
    } else {
        store::assert_unique_asset_name(&clean_name, None)
            .await
            .map_err(|err| refuse(err.to_string()))?
    };
    let Ok(Some(vault)) = store::find_vault(payload.vault_id).await else {
        return Err((
            StatusCode::NOT_FOUND,
            "Pasta (Vault) selecionada não encontrada.".into(),
        ));
    };
    let max_height = if format.is_video() {
        payload.max_height.filter(|&height| height > 0)
    } else {
        None
    };
    Ok(PreparedDownload {
        request: DownloadRequest {
            platform,
            url: payload.url,
            custom_name,
            format,
            output_dir: PathBuf::from(&vault.folder_path),
            thumb_dir: store::resolve_thumb_dir(&resolve_db_path()),
            max_height,
            subtitle_lang,
            subtitle_format,
            subtitle_auto,
            subtitles_only,
            extra: media::DownloadExtraOptions::default(),
        },
        vault_id: vault.id,
        category_id: payload.category_id,
        name,
    })
}

async fn run_download(
    download: PreparedDownload,
    cancel: Option<Arc<AtomicBool>>,
    on_progress: impl FnMut(f32) + Send + 'static,
) -> Result<DownloadRunResult, (StatusCode, String)> {
    let PreparedDownload {
        request,
        vault_id,
        category_id,
        name: _name,
    } = download;
    let platform = request.platform;
    let url = request.url.clone();
    let subtitles_only = request.subtitles_only;
    let tools = resolve_tools().await;
    let cancel_for_worker = cancel.clone();
    let raw_result = tokio::task::spawn_blocking(move || {
        let result = media::download_from_platform_cancellable(
            &tools,
            &request,
            None,
            cancel_for_worker.as_deref(),
            on_progress,
        );
        // Never report user-initiated cancellations to error telemetry.
        if result
            .as_ref()
            .is_err_and(|err| media::is_download_cancelled_error(err))
        {
            return result;
        }
        telemetry::watch_media(
            "download",
            &tools,
            &[&request.custom_name],
            &[
                ("platform", request.platform.as_str()),
                ("format", request.format.extension()),
            ],
            result,
        )
    })
    .await
    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

    let processed = match raw_result {
        Ok(processed) => processed,
        Err(err) if media::is_download_cancelled_error(&err) => {
            return Ok(DownloadRunResult::Cancelled);
        }
        Err(err) => return Err((StatusCode::UNPROCESSABLE_ENTITY, err)),
    };

    if cancel
        .as_deref()
        .is_some_and(|flag| flag.load(Ordering::Relaxed))
    {
        if !subtitles_only {
            media::discard_output(&processed);
        }
        return Ok(DownloadRunResult::Cancelled);
    }

    let subtitles: Vec<PublicSubtitleFile> = processed
        .subtitles
        .iter()
        .map(PublicSubtitleFile::from)
        .collect();

    if subtitles_only {
        return Ok(DownloadRunResult::Completed {
            asset: None,
            subtitles,
        });
    }

    let asset = save_output(processed, vault_id, category_id, platform.as_str(), url)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
        .map(Box::new);
    Ok(DownloadRunResult::Completed { asset, subtitles })
}

pub async fn download_media(AxumJson(payload): AxumJson<DownloadPayload>) -> Response {
    let result = match prepare_download(payload).await {
        Ok(download) => run_download(download, None, |_| {}).await,
        Err(refusal) => Err(refusal),
    };
    match result {
        Ok(DownloadRunResult::Completed { asset, subtitles }) => Json(json!({
            "ok": true,
            "asset": asset,
            "subtitles": subtitles,
        }))
        .into_response()
        .with_status(StatusCode::CREATED),
        Ok(DownloadRunResult::Cancelled) => Json(json!({
            "ok": false,
            "cancelled": true,
        }))
        .into_response(),
        Err((status, err)) => json_err(status, err),
    }
}

#[derive(Deserialize)]
pub struct ProbePayload {
    #[serde(default)]
    pub platform: String,
    pub url: String,
}

/// Stage 1 of 2-stage download: fetches remote video metadata + preview thumbnail URL.
pub async fn probe_download(AxumJson(payload): AxumJson<ProbePayload>) -> Response {
    let platform = match platform_of(&payload.platform, &payload.url) {
        Ok(platform) => platform,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
    };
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
            "available_qualities": probe.available_qualities,
            "subtitles": probe.subtitles,
        }))
        .into_response(),
        Ok(Err(err)) => json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        Err(err) => json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

/// Stage 2 of 2-stage download: starts async download job streaming live 0..100% progress.
pub async fn start_download_job(AxumJson(payload): AxumJson<DownloadPayload>) -> Response {
    let download = match prepare_download(payload).await {
        Ok(download) => download,
        Err((status, err)) => return json_err(status, err),
    };
    let (job_id, cancel_flag) = jobs::start_download();
    let job = job_id.clone();
    // Not `tokio::spawn`: that drops the application context the store needs to save the asset.
    laravel::task::spawn(async move {
        let progress_job = job.clone();
        let outcome = match run_download(download, Some(cancel_flag), move |percent| {
            jobs::set_download_progress(&progress_job, percent);
        })
        .await
        {
            Ok(DownloadRunResult::Completed { asset, subtitles }) => {
                DownloadOutcome::Completed { asset, subtitles }
            }
            Ok(DownloadRunResult::Cancelled) => DownloadOutcome::Cancelled,
            Err((status, err)) => {
                if status == StatusCode::INTERNAL_SERVER_ERROR {
                    telemetry::capture("server", &err, |report| report);
                }
                DownloadOutcome::Failed(err)
            }
        };
        jobs::finish_download(&job, outcome);
    });

    Json(json!({ "job_id": job_id }))
        .into_response()
        .with_status(StatusCode::ACCEPTED)
}

/// Requests cancellation of an active background download job.
pub async fn cancel_download_job(Params(job_id): Params<String>) -> Response {
    if jobs::cancel_job(&job_id) {
        Json(json!({ "ok": true, "job_id": job_id, "cancelled": true })).into_response()
    } else {
        json_err(StatusCode::NOT_FOUND, "Job de download não encontrado.")
    }
}

/// Polls live progress (0..100%) for a background download job.
pub async fn download_job_status(Params(id): Params<String>) -> Response {
    match jobs::find_download(&id) {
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
    let wanted_name = if params.output_name.trim().is_empty() {
        format!("{}_edit", file_stem(&params.input_path))
    } else {
        params.output_name
    };
    let output_name = match store::assert_unique_asset_name(&wanted_name, None).await {
        Ok(name) => name,
        Err(err) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string()),
    };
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
        output_name,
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

    asset_response(
        save_output(
            processed,
            vault.id,
            params.category_id,
            MediaPlatform::Edited.as_str(),
            String::new(),
        )
        .await,
    )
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

    let upload = archive_uploaded_file(&form.video).await;
    run_on_upload(
        upload.clone(),
        execute_edit(EditParams {
            input_path: upload,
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
        }),
    )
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

    let (tools, req, part_names) = match tokio::task::spawn_blocking(move || {
        let names = telemetry::watch_media(
            "split",
            &tools,
            &[&req.base_name, file_stem(&req.input_path)],
            &[],
            media::probe_local_media(&tools, &req.input_path).and_then(|probe| {
                media::planned_split_stems(
                    req.base_name_or_source(),
                    probe.duration_secs,
                    req.parts.as_deref(),
                )
            }),
        );
        names.map(|names| (tools, req, names))
    })
    .await
    {
        Ok(Ok(res)) => res,
        Ok(Err(err)) => return json_err(StatusCode::UNPROCESSABLE_ENTITY, err),
        Err(err) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    };
    if let Err(err) = store::assert_unique_asset_names(&part_names).await {
        return json_err(StatusCode::UNPROCESSABLE_ENTITY, err.to_string());
    }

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

    let mut assets = Vec::with_capacity(outputs.len());
    let mut errors = Vec::new();
    for output in outputs {
        let platform = MediaPlatform::Split60.as_str();
        match save_output(output, vault.id, category_id, platform, String::new()).await {
            Ok(asset) => assets.push(asset),
            Err(err) => errors.push(err),
        }
    }
    if let Some(err) = errors.first() {
        if assets.is_empty() {
            return json_err(StatusCode::INTERNAL_SERVER_ERROR, err);
        }
        telemetry::capture("database", err, |report| report);
    }

    Json(json!({
        "segments_count": segments.len(),
        "assets": assets.into_iter().flatten().collect::<Vec<_>>(),
        "failed": errors.len(),
    }))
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

    let upload = archive_uploaded_file(&form.video).await;
    run_on_upload(
        upload.clone(),
        execute_split60(upload, base_name, vault_id, category_id, parts),
    )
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
    let Ok(Some(user)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    let enabled = store::is_totp_enabled(&user.username)
        .await
        .unwrap_or(false);
    Json(json!({ "enabled": enabled, "username": user.username })).into_response()
}

/// Generates a fresh offline TOTP secret + inline SVG QR code for Google Authenticator enrollment.
pub async fn start_totp_setup(session: Session) -> Response {
    let Ok(Some(user)) = current_session(&session).await else {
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

/// A refusal is shown as it is. A failure gets fixed words: a query error carries the values of
/// the query, password hashes among them, which must reach neither the page nor an error report.
pub(crate) fn account_error(err: &laravel::Error) -> Response {
    match err.downcast_ref::<store::Refused>() {
        Some(refused) => json_err(StatusCode::UNPROCESSABLE_ENTITY, refused.0.as_str()),
        None => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "The account could not be updated. Try again.",
        ),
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
    let Ok(Some(user)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    if let Err(err) = store::confirm_password(&user.username, &payload.password).await {
        return account_error(&err);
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
        Err(err) => account_error(&err),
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
    let Ok(Some(user)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    match store::disable_user_totp(&user.username, &payload.credential).await {
        Ok(()) => Json(json!({ "ok": true, "enabled": false })).into_response(),
        Err(err) => account_error(&err),
    }
}

#[derive(Deserialize)]
pub struct ChangePasswordPayload {
    pub current_password: String,
    pub new_password: String,
}

/// Changes the signed-in user's password and ends every other session. This one goes on, under a new
/// session ID.
pub async fn change_password(
    session: Session,
    AxumJson(payload): AxumJson<ChangePasswordPayload>,
) -> Response {
    let Ok(Some(user)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    match store::change_password(
        &user.username,
        &payload.current_password,
        &payload.new_password,
    )
    .await
    {
        Ok(renewed) => match sign_in(&session, &renewed) {
            Ok(()) => Json(json!({ "ok": true })).into_response(),
            Err(err) => account_error(&err),
        },
        Err(err) => account_error(&err),
    }
}

#[derive(Deserialize)]
pub struct RegenerateBackupCodesPayload {
    pub password: String,
}

/// Replaces every backup code of the signed-in user and returns 5 new ones shown once.
pub async fn regenerate_backup_codes(
    session: Session,
    AxumJson(payload): AxumJson<RegenerateBackupCodesPayload>,
) -> Response {
    let Ok(Some(user)) = current_session(&session).await else {
        return json_err(StatusCode::UNAUTHORIZED, "Authentication required.");
    };
    match store::regenerate_backup_codes(&user.username, &payload.password).await {
        Ok(backup_codes) => {
            Json(json!({ "ok": true, "backup_codes": backup_codes })).into_response()
        }
        Err(err) => account_error(&err),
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
