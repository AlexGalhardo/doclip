use serde::Serialize;

use laravel::http::Request;
use laravel::inertia::{self, Props, RootPage, props};
use laravel::view::Html;

use crate::auth;
use crate::domain::{AccentColor, AuthSession};
use crate::media;
use crate::store;

#[derive(Debug, Clone, Serialize)]
pub struct ToolsStatusDto {
    pub yt_dlp: Option<String>,
    pub ffmpeg: Option<String>,
    pub ffprobe: Option<String>,
}

/// Resolves current external media binary status from saved preferences and system PATH.
pub async fn current_tools_status() -> ToolsStatusDto {
    let prefs = store::load_prefs().await.unwrap_or_default();
    let tools = media::discover_tools_with_cookies(
        &prefs.yt_dlp_path,
        &prefs.ffmpeg_path,
        &prefs.ffprobe_path,
        &prefs.yt_dlp_cookies_browser,
        &prefs.yt_dlp_cookies_file,
    );
    ToolsStatusDto {
        yt_dlp: tools.yt_dlp.map(|p| p.display().to_string()),
        ffmpeg: tools.ffmpeg.map(|p| p.display().to_string()),
        ffprobe: tools.ffprobe.map(|p| p.display().to_string()),
    }
}

/// Inertia middleware rendering the embedded React + Tailwind v4 root shell and shared props.
#[derive(Debug, Clone, Copy)]
pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        let head = page.head();
        let body = page.body();
        let version = crate::VERSION;
        Ok(Html::raw(format!(
            r#"<!DOCTYPE html>
<html lang="en" class="dark">
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>DoClip {version}</title>
    <link rel="icon" type="image/png" href="/logo.png" />
    <link rel="apple-touch-icon" href="/logo.png" />
    <link rel="stylesheet" href="/assets/app.css" />
    {head}
</head>
<body class="bg-slate-950 text-slate-100 antialiased">
    {body}
    <script type="module" src="/assets/app.js"></script>
</body>
</html>"#
        )))
    }

    fn version(&self) -> Option<String> {
        Some(crate::BUILD_TAG.to_string())
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let session_user: Option<AuthSession> = if !auth::enabled() {
            Some(AuthSession::direct_access())
        } else {
            request
                .session()
                .ok()
                .and_then(|s| s.get::<AuthSession>("auth_user"))
        };

        let tools = current_tools_status().await;
        let prefs = store::load_prefs().await.unwrap_or_default();
        let total_size_bytes = store::load_snapshot()
            .await
            .map(|snap| snap.total_size_bytes)
            .unwrap_or(0);

        Ok(props! {
            auth => session_user,
            app_version => env!("CARGO_PKG_VERSION"),
            build_tag => crate::BUILD_TAG,
            build_display => crate::BUILD_DISPLAY,
            tools => tools,
            prefs => prefs,
            accent_swatches => AccentColor::ALL.map(AccentColor::swatch),
            total_size_bytes => total_size_bytes,
        })
    }
}
