use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;

use crate::http::handlers::{api, media_tools};

/// A 2 h 1080p video easily reaches several GB; multipart bodies are streamed to disk.
const MEDIA_UPLOAD_LIMIT_MB: usize = 8 * 1024;

pub fn routes(route: &mut Router) {
    route.prefix("/v1").group(|v1| {
        v1.get("/state", api::state);
        v1.get("/history", api::list_history);
        v1.get("/history/export", api::export_history);
        v1.get("/prefs", api::get_prefs);
        v1.put("/prefs", api::update_prefs);
        v1.get("/auth/2fa", api::get_totp_status);
        v1.post("/auth/2fa/setup", api::start_totp_setup);
        v1.post("/auth/2fa/enable", api::enable_totp);
        v1.post("/auth/2fa/disable", api::disable_totp);
        v1.post("/auth/password", api::change_password);
        v1.post(
            "/auth/backup-codes/regenerate",
            api::regenerate_backup_codes,
        );
        v1.get("/updates/check", api::check_updates);
        v1.post("/tools/install-ytdlp", api::install_ytdlp);

        v1.post("/vaults", api::create_vault);
        v1.put("/vaults/{id}", api::update_vault);
        v1.post("/vaults/{id}/cover", api::upload_vault_cover)
            .middleware(LimitUploads::megabytes(6));
        v1.delete("/vaults/{id}/cover", api::delete_vault_cover);
        v1.get("/vaults/{id}/export", api::export_vault_archive);
        v1.post("/vaults/{id}/move-all", api::move_vault_assets);
        v1.delete("/vaults/{id}", api::delete_vault);
        v1.post("/categories", api::create_category);
        v1.put("/categories/{id}", api::update_category);
        v1.post("/categories/{id}/move-all", api::move_category_assets);
        v1.delete("/categories/{id}", api::delete_category);

        v1.post("/assets/upload", api::upload_media_asset)
            .middleware(LimitUploads::megabytes(MEDIA_UPLOAD_LIMIT_MB));
        v1.post("/assets/compress", api::compress_assets);
        v1.get("/assets/{id}/subtitles", api::list_asset_subtitles);
        v1.post("/assets/{id}/move", api::move_asset);
        v1.post("/assets/{id}/extract-mp3", api::extract_asset_mp3);
        v1.put("/assets/{id}", api::update_asset);
        v1.delete("/assets/{id}", api::delete_asset);

        v1.post("/downloads", api::download_media);
        v1.post("/downloads/probe", api::probe_download);
        v1.post("/downloads/start", api::start_download_job);
        v1.post("/downloads/{job_id}/cancel", api::cancel_download_job);
        v1.get("/downloads/jobs/{id}", api::download_job_status);
        v1.post("/edit-video", api::edit_video_from_vault);
        v1.post("/edit-video/upload", api::edit_video_upload)
            .middleware(LimitUploads::megabytes(MEDIA_UPLOAD_LIMIT_MB));
        v1.post("/split-60s", api::split60_from_vault);
        v1.post("/split-60s/upload", api::split60_upload)
            .middleware(LimitUploads::megabytes(MEDIA_UPLOAD_LIMIT_MB));

        v1.post("/convert/video", media_tools::convert_video_asset);
        v1.post("/convert/audio", media_tools::convert_audio_asset);
        v1.post("/convert/gif", media_tools::convert_gif_asset);
        v1.post("/convert/compress", media_tools::compress_video_asset);

        v1.get("/transcribe/models", media_tools::list_whisper_models);
        v1.post(
            "/transcribe/install-engine",
            media_tools::install_whisper_engine,
        );
        v1.post(
            "/transcribe/models/{id}/download",
            media_tools::download_whisper_model,
        );
        v1.delete("/transcribe/models/{id}", media_tools::delete_whisper_model);
        v1.post("/transcribe/run", media_tools::run_transcribe_asset);
        v1.get("/licenses", media_tools::list_licenses);
    });
}
