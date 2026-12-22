use axum::body::Body;
use http::header;
use laravel::axum::Json as AxumJson;
use laravel::http::{File, IntoResponse, Json, Redirect, Request, Response, StatusCode};
use laravel::inertia::{self, props};
use laravel::routing::Params;
use laravel::session::Session;
use serde::Deserialize;
use serde_json::json;

use crate::auth;
use crate::domain::{AuthSession, MediaPlatform};
use crate::http::handlers::api::{resolve_db_path, resolve_tools};
use crate::media;
use crate::store;

const APP_JS: &[u8] = include_bytes!("../../../public/build/assets/app.js");
const APP_CSS: &[u8] = include_bytes!("../../../public/build/assets/app.css");
const LOGO_SVG: &[u8] = include_bytes!("../../../public/logo.svg");
const LOGO_PNG: &[u8] = include_bytes!("../../../public/logo.png");

fn require_auth(request: &Request) -> Option<AuthSession> {
    if !auth::enabled() {
        return Some(AuthSession::direct_access());
    }
    request
        .session()
        .ok()
        .and_then(|s| s.get::<AuthSession>("auth_user"))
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

pub async fn root(request: Request) -> Response {
    if require_auth(&request).is_some() {
        Redirect::to("/vault").into_response()
    } else {
        Redirect::to("/login").into_response()
    }
}

pub async fn login_page(request: Request) -> Response {
    if require_auth(&request).is_some() {
        return Redirect::to("/vault").into_response();
    }
    let prefs = store::load_prefs().await.unwrap_or_default();
    let users = store::list_users().await.unwrap_or_default();
    let first_setup = !prefs.setup_completed && users.len() <= 1;
    let saved = if first_setup {
        None
    } else {
        store::load_saved_login(&resolve_db_path()).await
    };
    let remember_login = saved.is_some();
    let saved_username = saved
        .as_ref()
        .map(|s| s.username.clone())
        .unwrap_or_default();
    let saved_password = saved
        .as_ref()
        .map(|s| s.password.clone())
        .unwrap_or_default();
    inertia::render(
        "Login",
        props! {
            error => Option::<String>::None,
            first_setup => first_setup,
            saved_username => saved_username,
            saved_password => saved_password,
            remember_login => remember_login,
            two_factor_required => false,
            pending_username => String::new(),
        },
    )
    .into_response()
}

#[derive(Deserialize)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub remember: bool,
}

pub async fn login_submit(session: Session, AxumJson(payload): AxumJson<LoginPayload>) -> Response {
    let users = store::list_users().await.unwrap_or_default();
    if let Some(session_user) =
        auth::authenticate_with_users(&payload.username, &payload.password, &users)
    {
        let _ = store::mark_setup_completed().await;
        if payload.remember {
            let _ =
                store::save_saved_login(&resolve_db_path(), &payload.username, &payload.password)
                    .await;
        } else {
            let _ = store::clear_saved_login().await;
        }

        if store::is_totp_enabled(&session_user.username)
            .await
            .unwrap_or(false)
        {
            session.put("pending_2fa_user", &session_user);
            return inertia::render(
                "Login",
                props! {
                    error => Option::<String>::None,
                    first_setup => false,
                    saved_username => payload.username,
                    saved_password => String::new(),
                    remember_login => payload.remember,
                    two_factor_required => true,
                    pending_username => session_user.username,
                },
            )
            .into_response();
        }

        session.forget("pending_2fa_user");
        session.put("auth_user", &session_user);
        return Redirect::to("/vault").into_response();
    }

    inertia::render(
        "Login",
        props! {
            error => "Invalid username or password.",
            first_setup => false,
            saved_username => payload.username,
            saved_password => String::new(),
            remember_login => payload.remember,
            two_factor_required => false,
            pending_username => String::new(),
        },
    )
    .with_status(StatusCode::UNPROCESSABLE_ENTITY)
    .into_response()
}

#[derive(Deserialize)]
pub struct LoginTwoFactorPayload {
    pub code: String,
}

pub async fn login_2fa_submit(
    session: Session,
    AxumJson(payload): AxumJson<LoginTwoFactorPayload>,
) -> Response {
    let Some(pending) = session.get::<AuthSession>("pending_2fa_user") else {
        return Redirect::to("/login").into_response();
    };
    let ok = store::verify_user_totp_or_backup(&pending.username, &payload.code)
        .await
        .unwrap_or(false);
    if ok {
        session.forget("pending_2fa_user");
        session.put("auth_user", &pending);
        return Redirect::to("/vault").into_response();
    }

    inertia::render(
        "Login",
        props! {
            error => "Invalid 2FA code. Check your authenticator app and try again.",
            first_setup => false,
            saved_username => pending.username.clone(),
            saved_password => String::new(),
            remember_login => false,
            two_factor_required => true,
            pending_username => pending.username,
        },
    )
    .with_status(StatusCode::UNPROCESSABLE_ENTITY)
    .into_response()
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
            session.put("auth_user", &created.session);
            Json(json!({
                "ok": true,
                "session": created.session,
                "backup_codes": created.backup_codes,
            }))
            .into_response()
            .with_status(StatusCode::CREATED)
        }
        Err(err) => Json(json!({ "error": err.to_string() }))
            .into_response()
            .with_status(StatusCode::UNPROCESSABLE_ENTITY),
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
            session.put("auth_user", &auth_session);
            Json(json!({
                "ok": true,
                "session": auth_session,
            }))
            .into_response()
        }
        Err(err) => Json(json!({ "error": err.to_string() }))
            .into_response()
            .with_status(StatusCode::UNPROCESSABLE_ENTITY),
    }
}

pub async fn logout(request: Request) -> Response {
    if let Ok(session) = request.session() {
        session.forget("auth_user");
    }
    Redirect::to("/login").into_response()
}

pub async fn vault_page(request: Request) -> Response {
    if require_auth(&request).is_none() {
        return Redirect::to("/login").into_response();
    }
    let snap = store::load_snapshot().await.unwrap_or_default();
    inertia::render(
        "Vault",
        props! {
            vaults => snap.vaults,
            assets => snap.assets,
            categories => snap.categories,
        },
    )
    .into_response()
}

pub async fn library_page(request: Request) -> Response {
    if require_auth(&request).is_none() {
        return Redirect::to("/login").into_response();
    }
    let snap = store::load_snapshot().await.unwrap_or_default();
    inertia::render(
        "Library",
        props! {
            vaults => snap.vaults,
            assets => snap.assets,
            categories => snap.categories,
        },
    )
    .into_response()
}

pub async fn download_page(Params(platform_raw): Params<String>, request: Request) -> Response {
    if require_auth(&request).is_none() {
        return Redirect::to("/login").into_response();
    }
    let platform = platform_raw
        .parse::<MediaPlatform>()
        .unwrap_or(MediaPlatform::YouTube);
    let snap = store::load_snapshot().await.unwrap_or_default();
    let slug = platform.as_str();
    let recent_assets: Vec<_> = snap
        .assets
        .into_iter()
        .filter(|a| a.platform.eq_ignore_ascii_case(slug))
        .take(25)
        .collect();

    inertia::render(
        "Download",
        props! {
            platform => slug,
            platform_label => platform.display_name(),
            placeholder => platform.url_placeholder(),
            vaults => snap.vaults,
            categories => snap.categories,
            recent_assets => recent_assets,
        },
    )
    .into_response()
}

pub async fn edit_video_page(request: Request) -> Response {
    if require_auth(&request).is_none() {
        return Redirect::to("/login").into_response();
    }
    let snap = store::load_snapshot().await.unwrap_or_default();
    inertia::render(
        "EditVideo",
        props! {
            vaults => snap.vaults,
            assets => snap.assets,
            categories => snap.categories,
        },
    )
    .into_response()
}

pub async fn split60_page(request: Request) -> Response {
    if require_auth(&request).is_none() {
        return Redirect::to("/login").into_response();
    }
    let snap = store::load_snapshot().await.unwrap_or_default();
    inertia::render(
        "Split60",
        props! {
            vaults => snap.vaults,
            assets => snap.assets,
            categories => snap.categories,
        },
    )
    .into_response()
}

pub async fn history_page(request: Request) -> Response {
    if require_auth(&request).is_none() {
        return Redirect::to("/login").into_response();
    }
    let entries = store::list_history(200, None).await.unwrap_or_default();
    let snap = store::load_snapshot().await.unwrap_or_default();
    inertia::render(
        "History",
        props! {
            entries => entries,
            assets => snap.assets,
        },
    )
    .into_response()
}

pub async fn settings_page(request: Request) -> Response {
    if require_auth(&request).is_none() {
        return Redirect::to("/login").into_response();
    }
    let db_path = std::env::var("DOCLIP_DB_PATH")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(store::resolve_default_db_path);
    let exports_dir = store::resolve_default_vault_root(&db_path);
    let uploads_dir = store::resolve_uploads_dir(&db_path);
    let abs_str = |p: &std::path::Path| {
        std::path::absolute(p)
            .unwrap_or_else(|_| p.to_path_buf())
            .display()
            .to_string()
    };
    let prefs = store::load_prefs().await.unwrap_or_default();
    inertia::render(
        "Settings",
        props! {
            exports_dir => abs_str(&exports_dir),
            uploads_dir => abs_str(&uploads_dir),
            db_path => abs_str(&db_path),
            prefs => prefs,
        },
    )
    .into_response()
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
    let mime = if asset.format.eq_ignore_ascii_case("mp3") {
        "audio/mpeg"
    } else {
        "video/mp4"
    };
    File::new(path).content_type(mime).into_response()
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
pub async fn stream_filmstrip_frame(
    Params((asset_id, index)): Params<(i64, usize)>,
    request: Request,
) -> Response {
    // Requires a session because a cache miss spawns FFmpeg.
    if require_auth(&request).is_none() {
        return Response::new("Não autorizado.").with_status(StatusCode::UNAUTHORIZED);
    }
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
