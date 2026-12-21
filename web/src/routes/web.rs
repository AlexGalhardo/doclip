use laravel::prelude::*;

use crate::http::handlers::pages;

pub fn routes(route: &mut Router) {
    route.get("/assets/app.js", pages::asset_js);
    route.get("/assets/app.css", pages::asset_css);
    route.get("/logo.svg", pages::logo_svg);
    route.get("/logo.png", pages::logo_png);
    route.get("/favicon.ico", pages::logo_png);
    route.get("/media/{id}", pages::stream_media);
    route.get("/thumb/{id}", pages::stream_thumb);
    route.get("/vault-cover/{id}", pages::stream_vault_cover);

    route.get("/", pages::root);
    route.get("/login", pages::login_page);
    route.post("/login", pages::login_submit);
    route.post("/register", pages::register_submit);
    route.post("/recover-password", pages::recover_password_submit);
    route.post("/logout", pages::logout);

    route.get("/vault", pages::vault_page);
    route.get("/biblioteca", pages::library_page);
    route.get("/download/{platform}", pages::download_page);
    route.get("/edit-video", pages::edit_video_page);
    route.get("/split-60s", pages::split60_page);
    route.get("/historico", pages::history_page);
    route.get("/configuracoes", pages::settings_page);
}
