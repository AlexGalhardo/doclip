use laravel::prelude::*;

use crate::http::guard::{LocalOnly, RequireSession};
use crate::http::handlers::{error_reports, pages};

pub fn routes(route: &mut Router) {
    route.get("/assets/app.js", pages::asset_js);
    route.get("/assets/app.css", pages::asset_css);
    route.get("/logo.svg", pages::logo_svg);
    route.get("/logo.png", pages::logo_png);
    route.get("/favicon.ico", pages::logo_png);
    route.get("/fonts/{name}", pages::font);
    route.middleware(RequireSession).group(|files| {
        files.get("/media/{id}", pages::stream_media);
        files.get("/media/{id}/subtitles/{file}", pages::stream_subtitle);
        files.get("/thumb/{id}", pages::stream_thumb);
        files.get("/filmstrip/{id}/{index}", pages::stream_filmstrip_frame);
        files.get("/vault-cover/{id}", pages::stream_vault_cover);
        files.get("/learn/images/{name}", pages::learn_image);
    });

    route.get("/telemetry", error_reports::status);
    route.put("/telemetry/token", error_reports::save_token);
    route.delete("/telemetry/token", error_reports::remove_token);
    route.post("/telemetry/token/test", error_reports::test_token);
    route.post("/telemetry/prompt", error_reports::take_prompt);
    route.post("/telemetry/browser-error", error_reports::browser_error);

    route.get("/", pages::root);
    route.get("/login", pages::login_page);
    route.post("/login", pages::login_submit);
    route.post("/login/2fa", pages::login_2fa_submit);
    route
        .post("/register", pages::register_submit)
        .middleware(LocalOnly);
    route.post("/recover-password", pages::recover_password_submit);
    route.post("/logout", pages::logout);

    route.get("/vault", pages::vault_page);
    route.get("/biblioteca", pages::library_page);
    route.get("/download", pages::download_page);
    route.get("/download/{platform}", pages::download_platform_page);
    route.get("/edit-video", pages::edit_video_page);
    route.get("/split-60s", pages::split60_page);
    route.get("/convert", pages::convert_page);
    route.get("/transcribe", pages::transcribe_page);
    route.get("/historico", pages::history_page);
    route.get("/configuracoes", pages::settings_page);
    route.get("/changelog", pages::changelog_page);
    route.get("/learn", pages::learn_page);
    route.get("/licenses", pages::licenses_page);
    route.get("/report-bug", pages::report_bug_page);
}
