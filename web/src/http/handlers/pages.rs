use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::extract::ConnectInfo;
use http::header;
use laravel::axum::Json as AxumJson;
use laravel::http::{File, IntoResponse, Json, Redirect, Request, Response, StatusCode};
use laravel::inertia::{self, props};
use laravel::routing::Params;
use laravel::session::Session;
use serde::Deserialize;
use serde_json::json;

use crate::auth;
use crate::domain::{AuthSession, DownloadFormat, MediaPlatform, VaultSnapshot};
use crate::http::guard::current_session;
use crate::http::handlers::api::{account_error, resolve_db_path, resolve_tools};
use crate::i18n::Lang;
use crate::learn;
use crate::media;
use crate::store;
use crate::telemetry;

const APP_JS: &[u8] = include_bytes!("../../../public/build/assets/app.js");
const APP_CSS: &[u8] = include_bytes!("../../../public/build/assets/app.css");
const LOGO_SVG: &[u8] = include_bytes!("../../../public/logo.svg");
const LOGO_PNG: &[u8] = include_bytes!("../../../public/logo.png");

/// Inter (SIL Open Font License), cut to Latin, with the licence that has to travel with it.
const FONTS: [(&str, &[u8]); 4] = [
    (
        "inter-400.woff2",
        include_bytes!("../../../public/fonts/inter-400.woff2"),
    ),
    (
        "inter-600.woff2",
        include_bytes!("../../../public/fonts/inter-600.woff2"),
    ),
    (
        "inter-700.woff2",
        include_bytes!("../../../public/fonts/inter-700.woff2"),
    ),
    (
        "Inter-OFL.txt",
        include_bytes!("../../../public/fonts/Inter-OFL.txt"),
    ),
];

/// The pictures of the Learn screen: three frames of a video, and one compressed again and again.
const LEARN_IMAGES: [(&str, &[u8]); 6] = [
    (
        "frame_1.jpg",
        include_bytes!("../../../../shared/assets/learn/frame_1.jpg"),
    ),
    (
        "frame_2.jpg",
        include_bytes!("../../../../shared/assets/learn/frame_2.jpg"),
    ),
    (
        "frame_3.jpg",
        include_bytes!("../../../../shared/assets/learn/frame_3.jpg"),
    ),
    (
        "copy_1.jpg",
        include_bytes!("../../../../shared/assets/learn/copy_1.jpg"),
    ),
    (
        "copy_3.jpg",
        include_bytes!("../../../../shared/assets/learn/copy_3.jpg"),
    ),
    (
        "copy_10.jpg",
        include_bytes!("../../../../shared/assets/learn/copy_10.jpg"),
    ),
];

async fn require_auth(request: &Request) -> laravel::Result<Option<AuthSession>> {
    match request.session() {
        Ok(session) => current_session(session).await,
        Err(_) => Ok(None),
    }
}

/// Signs `user` in under a new session ID, so an ID planted before the login is worthless.
pub(crate) fn sign_in(session: &Session, user: &AuthSession) -> laravel::Result<()> {
    session.regenerate()?;
    session.forget("pending_2fa_user");
    session.put("auth_user", user);
    Ok(())
}

fn session_failure(err: &laravel::Error) -> Response {
    Json(json!({ "error": err.to_string() }))
        .into_response()
        .with_status(StatusCode::INTERNAL_SERVER_ERROR)
}

fn static_bytes_response(bytes: &'static [u8], content_type: &'static str) -> Response {
    let http_resp = http::Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "public, max-age=300")
        .body(Body::from(bytes))
        .expect("static response builder must succeed");
    Response::from_http(http_resp)
}

pub async fn asset_js() -> Response {
    static_bytes_response(APP_JS, "application/javascript; charset=utf-8")
}

pub async fn asset_css() -> Response {
    static_bytes_response(APP_CSS, "text/css; charset=utf-8")
}

pub async fn logo_svg() -> Response {
    static_bytes_response(LOGO_SVG, "image/svg+xml; charset=utf-8")
}

pub async fn logo_png() -> Response {
    static_bytes_response(LOGO_PNG, "image/png")
}

pub async fn font(Params(name): Params<String>) -> Response {
    let Some((file, bytes)) = FONTS.iter().find(|(file, _)| *file == name) else {
        return Response::new("Not found.").with_status(StatusCode::NOT_FOUND);
    };
    let content_type = if file.ends_with(".woff2") {
        "font/woff2"
    } else {
        "text/plain; charset=utf-8"
    };
    static_bytes_response(bytes, content_type)
}

pub async fn root(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_some() {
        Ok(Redirect::to("/biblioteca").into_response())
    } else {
        Ok(Redirect::to("/login").into_response())
    }
}

/// A failed read is an error page. Going on with nothing would show an empty library, or the screen
/// of a first run.
fn or_error_page<T>(read: laravel::Result<T>) -> laravel::Result<T> {
    read.inspect_err(|err| telemetry::capture("database", &err.to_string(), |report| report))
}

pub async fn login_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_some() {
        return Ok(Redirect::to("/biblioteca").into_response());
    }
    // With no account yet, the screen creates the first one.
    let first_setup = or_error_page(store::list_users().await)?.is_empty();
    Ok(render_login(None, first_setup, false, String::new()))
}

fn render_login(
    error: Option<&str>,
    first_setup: bool,
    two_factor_required: bool,
    pending_username: String,
) -> Response {
    let status = if error.is_some() {
        StatusCode::UNPROCESSABLE_ENTITY
    } else {
        StatusCode::OK
    };
    inertia::render(
        "Login",
        props! {
            error => error,
            first_setup => first_setup,
            two_factor_required => two_factor_required,
            pending_username => pending_username,
        },
    )
    .with_status(status)
    .into_response()
}

#[derive(Deserialize)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
}

pub async fn login_submit(
    session: Session,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    AxumJson(payload): AxumJson<LoginPayload>,
) -> laravel::Result<Response> {
    let refuse = |message: &str| Ok(render_login(Some(message), false, false, String::new()));
    // A public password must not open the server to the network. It is refused before the check, so
    // that sending it cannot clear the failures counted for the account.
    if payload.password == auth::OLD_PUBLIC_PASSWORD && !peer.ip().to_canonical().is_loopback() {
        return refuse("This password is public, so it only works on the computer running DoClip.");
    }
    let session_user =
        match store::sign_in_with_password(&payload.username, &payload.password).await {
            Ok(Some(user)) => user,
            Ok(None) => return refuse("Invalid username or password."),
            Err(err) => match err.downcast_ref::<store::Refused>() {
                Some(refused) => return refuse(&refused.0),
                None => return or_error_page(Err(err)),
            },
        };

    let _ = store::mark_setup_completed().await;
    // Not knowing whether the account has a second factor must not skip it.
    if or_error_page(store::is_totp_enabled(&session_user.username).await)? {
        session.put("pending_2fa_user", &session_user);
        return Ok(render_login(None, false, true, session_user.username));
    }

    if let Err(err) = sign_in(&session, &session_user) {
        return Ok(session_failure(&err));
    }
    Ok(Redirect::to("/biblioteca").into_response())
}

#[derive(Deserialize)]
pub struct LoginTwoFactorPayload {
    pub code: String,
}

pub async fn login_2fa_submit(
    session: Session,
    AxumJson(payload): AxumJson<LoginTwoFactorPayload>,
) -> laravel::Result<Response> {
    let Some(pending) = session.get::<AuthSession>("pending_2fa_user") else {
        return Ok(Redirect::to("/login").into_response());
    };
    if !or_error_page(store::is_session_current(&pending).await)? {
        session.forget("pending_2fa_user");
        return Ok(Redirect::to("/login").into_response());
    }
    let refusal = match store::verify_user_totp_or_backup(&pending.username, &payload.code).await {
        Ok(true) => None,
        Ok(false) => Some(
            "Invalid or already used 2FA code. Check your authenticator app and try again."
                .to_string(),
        ),
        Err(err) => match err.downcast_ref::<store::Refused>() {
            Some(refused) => Some(refused.0.clone()),
            None => return or_error_page(Err(err)),
        },
    };
    if let Some(message) = refusal {
        return Ok(render_login(Some(&message), false, true, pending.username));
    }
    if let Err(err) = sign_in(&session, &pending) {
        return Ok(session_failure(&err));
    }
    Ok(Redirect::to("/biblioteca").into_response())
}

#[derive(Deserialize)]
pub struct RegisterPayload {
    pub username: String,
    pub password: String,
}

/// Registers a new local user account with strong-password validation and returns 5 one-time backup codes.
pub async fn register_submit(
    session: Session,
    AxumJson(payload): AxumJson<RegisterPayload>,
) -> Response {
    match store::register_user_account(&payload.username, &payload.password).await {
        Ok(created) => {
            if let Err(err) = sign_in(&session, &created.session) {
                return session_failure(&err);
            }
            Json(json!({
                "ok": true,
                "session": created.session,
                "backup_codes": created.backup_codes,
            }))
            .into_response()
            .with_status(StatusCode::CREATED)
        }
        Err(err) => account_error(&err),
    }
}

#[derive(Deserialize)]
pub struct RecoverPasswordPayload {
    pub username: String,
    pub backup_code: String,
    pub new_password: String,
}

/// Resets a user's password using one of their 5 single-use backup codes and signs them in.
pub async fn recover_password_submit(
    session: Session,
    AxumJson(payload): AxumJson<RecoverPasswordPayload>,
) -> Response {
    match store::reset_password_with_backup_code(
        &payload.username,
        &payload.backup_code,
        &payload.new_password,
    )
    .await
    {
        Ok(auth_session) => {
            if let Err(err) = sign_in(&session, &auth_session) {
                return session_failure(&err);
            }
            Json(json!({
                "ok": true,
                "session": auth_session,
            }))
            .into_response()
        }
        Err(err) => account_error(&err),
    }
}

pub async fn logout(request: Request) -> Response {
    if let Ok(session) = request.session()
        && session.invalidate().is_err()
    {
        session.flush();
    }
    Redirect::to("/login").into_response()
}

async fn library() -> laravel::Result<VaultSnapshot> {
    or_error_page(store::load_snapshot().await)
}

/// The former Home screen, kept for saved links. The library opens what its query names.
pub async fn vault_page(request: Request) -> Response {
    let target = match request.uri().query() {
        Some(query) => format!("/biblioteca?{query}"),
        None => "/biblioteca".to_string(),
    };
    Redirect::to(&target).into_response()
}

pub async fn library_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let snap = library().await?;
    Ok(inertia::render(
        "Library",
        props! {
            vaults => snap.vaults,
            assets => snap.assets,
            categories => snap.categories,
        },
    )
    .into_response())
}

/// The former page of each site, kept for saved links: one page now tells the site from the link.
pub async fn download_platform_page(request: Request) -> Response {
    let target = match request.uri().query() {
        Some(query) => format!("/download?{query}"),
        None => "/download".to_string(),
    };
    Redirect::to(&target).into_response()
}

pub async fn download_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let snap = library().await?;
    let recent_assets: Vec<_> = snap
        .assets
        .into_iter()
        .filter(|asset| {
            asset
                .platform
                .parse::<MediaPlatform>()
                .is_ok_and(MediaPlatform::is_remote)
        })
        .take(25)
        .collect();

    Ok(inertia::render(
        "Download",
        props! {
            vaults => snap.vaults,
            categories => snap.categories,
            recent_assets => recent_assets,
        },
    )
    .into_response())
}

pub async fn edit_video_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let snap = library().await?;
    Ok(inertia::render(
        "EditVideo",
        props! {
            vaults => snap.vaults,
            assets => snap.assets,
            categories => snap.categories,
        },
    )
    .into_response())
}

pub async fn split60_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let snap = library().await?;
    Ok(inertia::render(
        "Split60",
        props! {
            vaults => snap.vaults,
            assets => snap.assets,
            categories => snap.categories,
        },
    )
    .into_response())
}

pub async fn history_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let entries = or_error_page(store::list_history(200, None).await)?;
    let snap = library().await?;
    Ok(inertia::render(
        "History",
        props! {
            entries => entries,
            assets => snap.assets,
            vaults => snap.vaults,
            categories => snap.categories,
        },
    )
    .into_response())
}

pub async fn settings_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let db_path = resolve_db_path();
    let exports_dir = store::resolve_default_vault_root(&db_path);
    let uploads_dir = store::resolve_uploads_dir(&db_path);
    let abs_str = |p: &std::path::Path| {
        std::path::absolute(p)
            .unwrap_or_else(|_| p.to_path_buf())
            .display()
            .to_string()
    };
    let prefs = store::load_prefs().await.unwrap_or_default();
    Ok(inertia::render(
        "Settings",
        props! {
            exports_dir => abs_str(&exports_dir),
            uploads_dir => abs_str(&uploads_dir),
            db_path => abs_str(&db_path),
            prefs => prefs,
        },
    )
    .into_response())
}

/// Renders official GitHub Releases (falling back to embedded `CHANGELOG.md` when offline).
pub async fn changelog_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let (releases, from_github) =
        tokio::task::spawn_blocking(crate::changelog::all_releases_live_or_embedded)
            .await
            .unwrap_or_else(|_| (crate::changelog::all_releases(), false));
    Ok(inertia::render(
        "Changelog",
        props! {
            releases => releases,
            from_github => from_github,
        },
    )
    .into_response())
}

/// Explains video, audio and subtitle formats. Every text of the screen comes from
/// `shared/learn.rs`, in the saved language.
pub async fn learn_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let prefs = store::load_prefs().await.unwrap_or_default();
    Ok(inertia::render(
        "Learn",
        props! {
            content => learn::content(Lang::from_code(&prefs.lang)),
        },
    )
    .into_response())
}

pub async fn convert_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let snapshot = store::load_snapshot().await.unwrap_or_default();
    let tools = resolve_tools().await;
    Ok(inertia::render(
        "Convert",
        props! {
            assets => snapshot.assets,
            ffmpeg_available => tools.ffmpeg.is_some(),
        },
    )
    .into_response())
}

pub async fn transcribe_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let snapshot = store::load_snapshot().await.unwrap_or_default();
    let db = resolve_db_path();
    let data_dir = db
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let model_store = crate::transcribe::ModelStore::in_data_dir(&data_dir);
    let whisper_available = crate::transcribe::discover_whisper_cli(Some(&data_dir)).is_some();
    let can_auto_install = crate::transcribe::can_auto_install_whisper_cli();
    Ok(inertia::render(
        "Transcribe",
        props! {
            assets => snapshot.assets,
            models => model_store.list_models(),
            whisper_available => whisper_available,
            can_auto_install => can_auto_install,
        },
    )
    .into_response())
}

pub async fn licenses_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    Ok(inertia::render(
        "Licenses",
        props! {
            copyleft_notice => crate::licenses::COPYLEFT_NOTICE,
            licenses => crate::licenses::all_licenses(),
        },
    )
    .into_response())
}

pub async fn report_bug_page(request: Request) -> laravel::Result<Response> {
    if or_error_page(require_auth(&request).await)?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let prefs = store::load_prefs().await.unwrap_or_default();
    Ok(inertia::render(
        "ReportBug",
        props! {
            prefs => prefs,
            github_issues_url => crate::licenses::GITHUB_ISSUES_URL,
        },
    )
    .into_response())
}

pub async fn learn_image(Params(name): Params<String>) -> Response {
    let Some((_, bytes)) = LEARN_IMAGES.iter().find(|(file, _)| *file == name) else {
        return Response::new("Not found.").with_status(StatusCode::NOT_FOUND);
    };
    static_bytes_response(bytes, "image/jpeg")
}

/// Streams a Vault video/audio file with full HTTP 206 Partial Content byte-range support.
pub async fn stream_media(Params(asset_id): Params<i64>) -> Response {
    let Ok(Some(asset)) = store::find_asset(asset_id).await else {
        return Response::new("Asset não encontrado.").with_status(StatusCode::NOT_FOUND);
    };
    let path = std::path::PathBuf::from(&asset.file_path);
    if !path.is_file() {
        return Response::new("Arquivo de mídia não encontrado no disco.")
            .with_status(StatusCode::NOT_FOUND);
    }
    let mime = DownloadFormat::parse(&asset.format).map_or("video/mp4", DownloadFormat::mime_type);
    File::new(path).content_type(mime).into_response()
}

/// Serves a companion subtitle file belonging to `asset_id` after strict basename verification.
pub async fn stream_subtitle(Params((asset_id, file)): Params<(i64, String)>) -> Response {
    if file.is_empty()
        || file.contains('/')
        || file.contains('\\')
        || file.contains("..")
        || file.contains('\0')
        || Path::new(&file).file_name().and_then(|n| n.to_str()) != Some(file.as_str())
    {
        return Response::new("Legenda não encontrada.").with_status(StatusCode::NOT_FOUND);
    }
    let Ok(Some(asset)) = store::find_asset(asset_id).await else {
        return Response::new("Asset não encontrado.").with_status(StatusCode::NOT_FOUND);
    };
    let asset_path = PathBuf::from(&asset.file_path);
    let requested = file;
    let found = tokio::task::spawn_blocking(move || {
        media::list_clip_subtitles(&asset_path)
            .into_iter()
            .find(|sub| sub.file_name == requested)
    })
    .await
    .ok()
    .flatten();
    let Some(sub) = found else {
        return Response::new("Legenda não encontrada.").with_status(StatusCode::NOT_FOUND);
    };
    let sub_path = PathBuf::from(&sub.file_path);
    if !sub_path.is_file() {
        return Response::new("Legenda não encontrada.").with_status(StatusCode::NOT_FOUND);
    }
    let Ok(bytes) = tokio::fs::read(&sub_path).await else {
        return Response::new("Legenda não encontrada.").with_status(StatusCode::NOT_FOUND);
    };
    let disposition_name = sub.file_name.replace(['"', '\\', '\r', '\n'], "_");
    let disposition = format!("inline; filename=\"{disposition_name}\"");
    let http_resp = http::Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, sub.format.mime_type())
        .header(header::CONTENT_DISPOSITION, disposition)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(Body::from(bytes))
        .expect("subtitle response builder must succeed");
    Response::from_http(http_resp)
}

/// Serves an asset's generated JPEG poster thumbnail.
pub async fn stream_thumb(Params(asset_id): Params<i64>) -> Response {
    let Ok(Some(asset)) = store::find_asset(asset_id).await else {
        return Response::new("Miniatura não encontrada.").with_status(StatusCode::NOT_FOUND);
    };
    if asset.thumbnail_path.is_empty() {
        return Response::new("Sem miniatura.").with_status(StatusCode::NOT_FOUND);
    }
    let path = std::path::PathBuf::from(&asset.thumbnail_path);
    if !path.is_file() {
        return Response::new("Miniatura ausente no disco.").with_status(StatusCode::NOT_FOUND);
    }
    File::new(path).content_type("image/jpeg").into_response()
}

/// Serves one timeline thumbnail of a video, extracting and caching it on first use.
pub async fn stream_filmstrip_frame(Params((asset_id, index)): Params<(i64, usize)>) -> Response {
    let Ok(Some(asset)) = store::find_asset(asset_id).await else {
        return Response::new("Asset não encontrado.").with_status(StatusCode::NOT_FOUND);
    };
    let tools = resolve_tools().await;
    let cache = store::resolve_thumb_dir(&resolve_db_path());
    let frame = tokio::task::spawn_blocking(move || {
        media::filmstrip_frame(
            &tools,
            std::path::Path::new(&asset.file_path),
            &cache,
            asset.duration_secs,
            index,
        )
    })
    .await;
    match frame {
        Ok(Some(path)) => File::new(path).content_type("image/jpeg").into_response(),
        _ => Response::new("Miniatura indisponível.").with_status(StatusCode::NOT_FOUND),
    }
}

/// Serves a playlist's custom cover/logo artwork (PNG/JPEG/WebP).
pub async fn stream_vault_cover(Params(vault_id): Params<i64>) -> Response {
    let Ok(Some(vault)) = store::find_vault(vault_id).await else {
        return Response::new("Playlist não encontrada.").with_status(StatusCode::NOT_FOUND);
    };
    if vault.cover_image_path.is_empty() {
        return Response::new("Sem capa personalizada.").with_status(StatusCode::NOT_FOUND);
    }
    let path = std::path::PathBuf::from(&vault.cover_image_path);
    if !path.is_file() {
        return Response::new("Capa ausente no disco.").with_status(StatusCode::NOT_FOUND);
    }
    let mime = crate::domain::cover_mime_from_path(&path);
    File::new(path).content_type(mime).into_response()
}
