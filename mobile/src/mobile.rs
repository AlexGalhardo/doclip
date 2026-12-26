use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use laravel::Application;
use laravel::testing::MakesConsoleRequests as _;
use slint::{ComponentHandle as _, ModelRc, SharedString, VecModel, Weak};

mod reports;
pub mod screens;
pub mod text;

use crate::auth;
#[cfg(target_os = "android")]
use crate::domain::validate_duration;
use crate::domain::{
    AccentColor, AppPrefs, CreatedAccount, DEFAULT_VOLUME_PCT, DownloadFormat, HistoryEntry,
    MediaPlatform, VaultSnapshot, format_bytes, format_duration, hex_color,
    normalize_auto_logout_mins, normalize_zoom_pct, plan_60s_splits, sanitize_filename,
    split_part_stem, validate_asset_name, vault_media_subdir,
};
use crate::i18n::{Lang, tr};
#[cfg(target_os = "android")]
use crate::media::unique_output_path;
use crate::media::{CompressionBatchSummary, MediaTools};
use crate::store::{self, NewAssetRecord, VaultDeleteMode};
use crate::telemetry;
use crate::{
    AccentOption, AssetItemData, CategoryItemData, DoClipWindow, HistoryItemData, SplitPartData,
    VaultItemData,
};

const SETTINGS_TAB: i32 = 8;

/// Platform bridge implemented by Android JNI (`android.rs`) and desktop preview stubs.
pub trait PlatformBridge {
    fn configure(&self, window: Weak<DoClipWindow>);
    fn play_video(&self, path_or_url: &str, title: &str, options: &str) -> Result<(), String>;
    fn pick_video(&self, purpose: &str) -> Result<(), String>;
    fn pick_image(&self, vault_id: i64) -> Result<(), String> {
        let _ = vault_id;
        Err("Seletor de imagem disponível apenas no Android.".into())
    }
    fn trim_video(
        &self,
        input_path: &str,
        output_path: &str,
        start_secs: f64,
        end_secs: f64,
    ) -> Result<(), String>;
    fn split_video_60(
        &self,
        input_path: &str,
        output_dir: &str,
        base_name: &str,
        total_duration_secs: f64,
        selected_parts: &str,
    ) -> Result<(), String>;
    /// Drives the native playback session: `toggle`, `seek`, `expand`, `stop`, `suppress`, `restore`.
    fn player_command(&self, _command: &str, _value: &str) -> Result<(), String> {
        Ok(())
    }
    /// Queues frames of a video; `kind` is `grid` for one poster or `strip` for the timeline.
    fn request_thumbnail(&self, _kind: &str, _video_path: &str) {}
    fn local_download(&self, request_json: &str, output_dir: &str) -> Result<(), String>;
    fn update_ytdlp(&self) -> Result<(), String>;
    fn check_pending_share(&self) {}
    fn query_safe_insets(&self) {}
    fn copy_to_clipboard(&self, _text: &str) -> Result<(), String> {
        Ok(())
    }
    fn check_github_release(&self) {}
    fn open_url(&self, _url: &str) -> Result<(), String> {
        Ok(())
    }
}

/// Host preview stub when running `cargo run` on Windows/Linux.
pub struct PreviewBridge;

impl PlatformBridge for PreviewBridge {
    fn configure(&self, _: Weak<DoClipWindow>) {}
    fn play_video(&self, path: &str, title: &str, options: &str) -> Result<(), String> {
        let _ = (path, title, options);
        Ok(())
    }
    fn pick_video(&self, _: &str) -> Result<(), String> {
        Err("Seletor nativo disponível apenas no Android.".into())
    }
    fn trim_video(&self, _: &str, _: &str, _: f64, _: f64) -> Result<(), String> {
        Err("Trim nativo via MediaMuxer disponível no Android.".into())
    }
    fn split_video_60(&self, _: &str, _: &str, _: &str, _: f64, _: &str) -> Result<(), String> {
        Err("Split 60s nativo via MediaMuxer disponível no Android.".into())
    }
    fn local_download(&self, _: &str, _: &str) -> Result<(), String> {
        Err("Motor yt-dlp embutido disponível no APK Android.".into())
    }
    fn update_ytdlp(&self) -> Result<(), String> {
        Err("Atualização do yt-dlp embutido disponível no APK Android.".into())
    }
}

/// In-process Laravel Rust + SQLite backend for Android.
#[derive(Clone)]
pub struct MobileBackend {
    app: Application,
    rt: Arc<tokio::runtime::Runtime>,
    db_path: PathBuf,
    vault_root: PathBuf,
}

impl MobileBackend {
    pub fn boot(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("Erro ao criar diretório local: {err}"))?;
        }
        let vault_root = db_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("exports");
        let _ = std::fs::create_dir_all(&vault_root);

        let db_url = store::sqlite_url_for_path(&db_path);
        let app = crate::app::configure_for_sqlite(&db_url, &db_path).create();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(2)
            .build()
            .map_err(|err| format!("Erro ao criar runtime Tokio: {err}"))?;

        let root_ref = &vault_root;
        rt.block_on(async {
            app.boot()
                .await
                .map_err(|err| format!("Falha ao iniciar Laravel Rust: {err}"))?;
            let migrate = app.command("migrate --force").await;
            if migrate.exit_code() != 0 {
                return Err(format!("Migrações falharam: {}", migrate.error_output()));
            }
            app.scope(async || {
                store::configure_sqlite_pragmas().await?;
                store::ensure_seeded(root_ref).await?;
                Ok::<(), laravel::Error>(())
            })
            .await
            .map_err(|err| format!("Seed inicial falhou: {err}"))?;
            Ok::<(), String>(())
        })?;

        Ok(Self {
            app,
            rt: Arc::new(rt),
            db_path,
            vault_root,
        })
    }

    /// Deletes the private copies of picked videos (`uploads/pick_*`) left by earlier runs.
    ///
    /// Library files stay, because an import whose move failed is kept where it was copied. So do
    /// recent ones: Android may have restarted the app just to deliver a pick.
    pub fn discard_picked_copies(&self) {
        const RECENT: Duration = Duration::from_secs(10 * 60);
        let uploads = self.db_path.with_file_name("uploads");
        let (Ok(snapshot), Ok(entries)) = (self.load_snapshot(), std::fs::read_dir(uploads)) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let is_old = entry
                .metadata()
                .and_then(|meta| meta.modified())
                .is_ok_and(|time| time.elapsed().is_ok_and(|age| age > RECENT));
            // By name: the same folder reaches Java and Rust under different paths.
            let in_library = snapshot
                .assets
                .iter()
                .any(|a| Path::new(&a.file_path).file_name() == Some(name.as_os_str()));
            if is_old && !in_library && name.to_string_lossy().starts_with("pick_") {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    pub fn load_snapshot(&self) -> Result<VaultSnapshot, String> {
        watch_db(self.rt.block_on(self.app.scope(store::load_snapshot)))
    }

    pub fn list_users(&self) -> Result<Vec<crate::domain::UserAccount>, String> {
        self.rt
            .block_on(self.app.scope(store::list_users))
            .map_err(|err| err.to_string())
    }

    pub fn mark_setup_completed(&self) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(store::mark_setup_completed))
            .map_err(|err| err.to_string())
    }

    pub fn register_user_account(
        &self,
        username: &str,
        password: &str,
    ) -> Result<CreatedAccount, String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::register_user_account(username, password).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn reset_password_with_backup_code(
        &self,
        username: &str,
        backup_code: &str,
        new_password: &str,
    ) -> Result<crate::domain::AuthSession, String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::reset_password_with_backup_code(username, backup_code, new_password).await
            }))
            .map_err(|err| err.to_string())
    }

    #[must_use]
    pub fn load_saved_login(&self) -> Option<auth::SavedLogin> {
        let db_path = self.db_path.clone();
        self.rt.block_on(
            self.app
                .scope(async || store::load_saved_login(&db_path).await),
        )
    }

    pub fn save_saved_login(&self, username: &str, password: &str) -> Result<(), String> {
        let db_path = self.db_path.clone();
        self.rt
            .block_on(
                self.app
                    .scope(async || store::save_saved_login(&db_path, username, password).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn clear_saved_login(&self) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(store::clear_saved_login))
            .map_err(|err| err.to_string())
    }

    pub fn is_totp_enabled(&self, username: &str) -> Result<bool, String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::is_totp_enabled(username).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn enable_user_totp(
        &self,
        username: &str,
        secret_base32: &str,
        code: &str,
    ) -> Result<(), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::enable_user_totp(username, secret_base32, code).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn disable_user_totp(&self, username: &str, credential: &str) -> Result<(), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::disable_user_totp(username, credential).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn verify_user_totp_or_backup(&self, username: &str, code: &str) -> Result<bool, String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::verify_user_totp_or_backup(username, code).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn load_prefs(&self) -> Result<AppPrefs, String> {
        self.rt
            .block_on(self.app.scope(store::load_prefs))
            .map_err(|err| err.to_string())
    }

    pub fn save_prefs(&self, prefs: &AppPrefs) -> Result<(), String> {
        watch_db(
            self.rt
                .block_on(self.app.scope(async || store::save_prefs(prefs).await)),
        )
    }

    /// Changes some preferences, keeping the others as they are saved.
    pub fn update_prefs(&self, change: impl FnOnce(&mut AppPrefs)) -> Result<AppPrefs, String> {
        watch_db(
            self.rt
                .block_on(self.app.scope(async || store::update_prefs(change).await)),
        )
    }

    /// Persists the volume chosen in the native player.
    pub fn save_volume(&self, volume_pct: i32) -> Result<(), String> {
        let mut prefs = self.load_prefs()?;
        prefs.volume_pct = u8::try_from(volume_pct.clamp(0, 100)).unwrap_or(DEFAULT_VOLUME_PCT);
        self.save_prefs(&prefs)
    }

    /// Saved volume and localized labels handed to the native player dialog.
    #[must_use]
    pub fn player_options(&self) -> String {
        let prefs = self.load_prefs().unwrap_or_default();
        let lang = Lang::from_code(&prefs.lang);
        // The player is black in both themes, so it always takes the dark tone.
        let tone = prefs.accent.tone(true);
        serde_json::json!({
            "accent": hex_color(tone.accent),
            "onAccent": hex_color(tone.foreground),
            "volume": prefs.volume_pct,
            "defaultVolume": DEFAULT_VOLUME_PCT,
            "play": tr(lang, "btn.play"),
            "pause": tr(lang, "btn.pause"),
            "replay": tr(lang, "player.replay"),
            "close": tr(lang, "btn.close"),
            "seek": tr(lang, "player.timeline_hint"),
            "volumeLabel": tr(lang, "player.volume"),
            "mute": tr(lang, "player.mute"),
            "unmute": tr(lang, "player.unmute"),
            "fullscreen": tr(lang, "player.fullscreen"),
            "exitFullscreen": tr(lang, "player.exit_fullscreen"),
            "minimize": tr(lang, "mobile.minimize"),
            "stop": tr(lang, "mobile.stop_playback"),
            "expand": tr(lang, "mobile.expand_player"),
        })
        .to_string()
    }

    pub fn create_vault(&self, name: &str) -> Result<(), String> {
        self.create_vault_in_parent(name, None)
    }

    pub fn create_vault_in_parent(
        &self,
        name: &str,
        parent_vault_id: Option<i64>,
    ) -> Result<(), String> {
        let root = self.vault_root.clone();
        self.rt
            .block_on(self.app.scope(async || {
                store::create_vault_in_parent(name, parent_vault_id, "", &root)
                    .await
                    .map(|_| ())
            }))
            .map_err(|err| err.to_string())
    }

    pub fn list_history(&self, limit: usize) -> Result<Vec<HistoryEntry>, String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::list_history(limit, None).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn create_category(&self, name: &str) -> Result<String, String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::create_category(name).await.map(|c| c.name)),
            )
            .map_err(|err| err.to_string())
    }

    pub fn update_category(&self, category_id: i64, new_name: &str) -> Result<String, String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::update_category(category_id, new_name)
                    .await
                    .map(|c| c.name)
            }))
            .map_err(|err| err.to_string())
    }

    pub fn move_all_assets_between_categories(
        &self,
        source_category_id: i64,
        target_category_id: Option<i64>,
    ) -> Result<usize, String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::move_all_assets_between_categories(source_category_id, target_category_id)
                    .await
            }))
            .map_err(|err| err.to_string())
    }

    pub fn delete_category(
        &self,
        category_id: i64,
        target_category_id: Option<i64>,
    ) -> Result<usize, String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::delete_category(category_id, target_category_id).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn update_vault(
        &self,
        vault_id: i64,
        new_name: &str,
        new_description: &str,
    ) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::update_vault(vault_id, new_name, None, new_description).await
            }))
            .map_err(|err| err.to_string())
    }

    pub fn set_vault_cover_from_file(
        &self,
        vault_id: i64,
        source_path: &Path,
    ) -> Result<(crate::domain::VaultFolder, crate::domain::PlaylistCoverInfo), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::set_vault_cover_from_file(vault_id, source_path).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn set_vault_cover_from_bytes(
        &self,
        vault_id: i64,
        bytes: &[u8],
    ) -> Result<(crate::domain::VaultFolder, crate::domain::PlaylistCoverInfo), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::set_vault_cover_from_bytes(vault_id, bytes).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn clear_vault_cover(&self, vault_id: i64) -> Result<(), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::clear_vault_cover(vault_id).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn move_all_assets_between_vaults(
        &self,
        source_vault_id: i64,
        target_vault_id: i64,
    ) -> Result<usize, String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::move_all_assets_between_vaults(source_vault_id, target_vault_id).await
            }))
            .map_err(|err| err.to_string())
    }

    pub fn delete_vault_with_transfer(
        &self,
        vault_id: i64,
        target_vault_id: Option<i64>,
    ) -> Result<usize, String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::delete_vault_with_transfer(
                    vault_id,
                    target_vault_id,
                    VaultDeleteMode::AlsoRemoveDiskFiles,
                )
                .await
            }))
            .map_err(|err| err.to_string())
    }

    pub fn delete_vault(&self, id: i64) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::delete_vault(id, VaultDeleteMode::AlsoRemoveDiskFiles).await
            }))
            .map_err(|err| err.to_string())
    }

    pub fn create_asset(&self, rec: &NewAssetRecord) -> Result<i64, String> {
        watch_db(
            self.rt
                .block_on(self.app.scope(async || store::create_asset(rec).await)),
        )
    }

    pub fn create_asset_with_compressed(
        &self,
        rec: &NewAssetRecord,
        compressed: bool,
    ) -> Result<i64, String> {
        watch_db(
            self.rt.block_on(
                self.app
                    .scope(async || store::create_asset_with_compressed(rec, compressed).await),
            ),
        )
    }

    pub fn resolve_upload_target_vault(
        &self,
        requested_vault_id: Option<i64>,
    ) -> Result<crate::domain::VaultFolder, String> {
        let vault_root = self.vault_root.clone();
        self.rt
            .block_on(self.app.scope(async || {
                store::resolve_upload_target_vault(requested_vault_id, &vault_root).await
            }))
            .map_err(|err| err.to_string())
    }

    pub fn mark_asset_compressed(
        &self,
        asset_id: i64,
        new_size_bytes: u64,
        width: u32,
        height: u32,
        saved_bytes: u64,
    ) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::mark_asset_compressed(asset_id, new_size_bytes, width, height, saved_bytes)
                    .await
            }))
            .map_err(|err| err.to_string())
    }

    /// Compresses all uncompressed `.mp4` and `.mp3` assets in `vault_id` (or entire library when `None`),
    /// skipping any already-compressed items (`compressed == true`).
    pub fn compress_uncompressed_assets(
        &self,
        vault_id: Option<i64>,
    ) -> Result<CompressionBatchSummary, String> {
        let prefs = self.load_prefs().unwrap_or_default();
        let tools = crate::media::discover_tools(
            &prefs.yt_dlp_path,
            &prefs.ffmpeg_path,
            &prefs.ffprobe_path,
        );
        self.compress_uncompressed_assets_with(vault_id, &tools)
    }

    /// Fails without changing anything when `tools` has no FFmpeg.
    pub fn compress_uncompressed_assets_with(
        &self,
        vault_id: Option<i64>,
        tools: &MediaTools,
    ) -> Result<CompressionBatchSummary, String> {
        if tools.ffmpeg.is_none() {
            return Err(
                "Compression needs FFmpeg, which was not found on this device. Nothing was changed."
                    .into(),
            );
        }
        let snap = self.load_snapshot()?;
        let mut summary = CompressionBatchSummary::default();
        for asset in snap
            .assets
            .into_iter()
            .filter(|a| vault_id.is_none_or(|vid| a.vault_id == vid))
        {
            if asset.compressed {
                summary.skipped_already_compressed += 1;
                continue;
            }
            let fmt = if asset.format.eq_ignore_ascii_case("mp3") {
                DownloadFormat::Mp3
            } else {
                DownloadFormat::Mp4
            };
            match telemetry::watch_media(
                "compress",
                tools,
                &[&asset.title],
                &[("format", fmt.extension())],
                crate::media::compress_media_in_place(tools, Path::new(&asset.file_path), fmt),
            ) {
                Ok(res) => {
                    let _ = self.mark_asset_compressed(
                        asset.id,
                        res.final_bytes,
                        res.width,
                        res.height,
                        res.saved_bytes,
                    );
                    summary.compressed_count += 1;
                    summary.saved_bytes = summary.saved_bytes.saturating_add(res.saved_bytes);
                }
                Err(_) => {
                    summary.failed_count += 1;
                }
            }
        }
        Ok(summary)
    }

    pub fn move_asset(&self, asset_id: i64, target_vault_id: i64) -> Result<(), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::move_asset(asset_id, target_vault_id).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn update_asset(
        &self,
        asset_id: i64,
        title: &str,
        category_id: Option<i64>,
    ) -> Result<(), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::update_asset(asset_id, title, category_id).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn edit_asset_full(
        &self,
        asset_id: i64,
        title: &str,
        file_stem: Option<&str>,
        category_id: Option<i64>,
        vault_id: Option<i64>,
    ) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::edit_asset_full(asset_id, title, file_stem, category_id, vault_id).await
            }))
            .map_err(|err| err.to_string())
    }

    pub fn delete_asset(&self, asset_id: i64) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(async || store::delete_asset(asset_id).await))
            .map_err(|err| err.to_string())
    }
}

struct PickedVideo {
    path: String,
    title: String,
    duration_secs: f64,
    size_bytes: u64,
    /// Folder of a library asset; `None` for a file just picked from the phone.
    vault_id: Option<i64>,
}

pub(crate) struct UiController {
    backend: MobileBackend,
    snapshot: VaultSnapshot,
    history: Vec<HistoryEntry>,
    selected_vault_id: i64,
    selected_category_id: i64,
    manage_src_vault_id: i64,
    manage_dst_vault_id: i64,
    manage_src_cat_id: i64,
    manage_dst_cat_id: i64,
    library_active_asset_id: Option<i64>,
    /// Category chosen for the running download, which may not be the selected one when it ends.
    download_category_id: Option<i64>,
    format_filter: String,
    history_filter: String,
    search: String,
    edit_source: Option<PickedVideo>,
    split_source: Option<PickedVideo>,
    media: screens::MediaState,
    bridge: Rc<dyn PlatformBridge>,
}

impl UiController {
    fn reload(&mut self) {
        if let Ok(snap) = self.backend.load_snapshot() {
            self.snapshot = snap;
            self.media.forget_missing_posters(&self.snapshot.assets);
        }
        if let Ok(hist) = self.backend.list_history(150) {
            self.history = hist;
        }
    }

    fn active_target_vault(&self) -> Option<(i64, String)> {
        if self.selected_vault_id > 0
            && let Some(v) = self
                .snapshot
                .vaults
                .iter()
                .find(|v| v.id == self.selected_vault_id)
        {
            return Some((v.id, v.folder_path.clone()));
        }
        self.snapshot
            .vaults
            .first()
            .map(|v| (v.id, v.folder_path.clone()))
    }

    fn active_target_category(&self) -> Option<i64> {
        if self.selected_category_id > 0 {
            Some(self.selected_category_id)
        } else {
            self.snapshot.categories.first().map(|c| c.id)
        }
    }

    /// Folder and category of a finished job, from where its file was written.
    fn job_destination(
        &self,
        kind: &str,
        payload: &serde_json::Value,
    ) -> Option<(i64, Option<i64>)> {
        let written = screens::job_output(payload)
            .and_then(|path| screens::output_destination(&self.snapshot, path));
        let (vault_id, linked) = match written {
            Some(destination) => destination,
            None => (self.active_target_vault()?.0, None),
        };
        let chosen = self.download_category_id.filter(|id| {
            kind == "download" && self.snapshot.categories.iter().any(|c| c.id == *id)
        });
        Some((
            vault_id,
            chosen.or(linked).or_else(|| self.active_target_category()),
        ))
    }

    fn update_download_dest_path(&self, ui: &DoClipWindow) {
        let raw_name = ui.app().get_download_name().to_string();
        let stem = if raw_name.trim().is_empty() {
            "<nome_do_arquivo>".to_string()
        } else {
            sanitize_filename(&raw_name, "meme")
        };
        let ext = if ui.app().get_download_is_mp3() {
            "mp3"
        } else {
            "mp4"
        };
        let full = if let Some((_, dir)) = self.active_target_vault() {
            vault_media_subdir(Path::new(&dir), ext)
                .join(format!("{stem}.{ext}"))
                .display()
                .to_string()
        } else {
            "Create a Vault folder first.".into()
        };
        ui.app().set_download_dest_path(full.into());
    }

    fn reset_media_preview_context(&mut self, ui: &DoClipWindow) {
        if !ui.app().get_edit_busy() {
            self.clear_edit_source(ui);
        }
        if !ui.app().get_split_busy() {
            self.clear_split_source(ui);
        }
        self.reset_picker(ui);
        ui.app().set_vault_open_dropdown("".into());
        if ui.app().get_download_stage() == 0 {
            ui.app().set_download_url("".into());
            ui.app().set_download_name("".into());
            ui.app().set_download_open_dropdown("".into());
            ui.app().set_download_progress(0);
            ui.app().set_download_progress_label("".into());
            self.update_download_dest_path(ui);
        }
    }

    fn sync_window(&self, ui: &DoClipWindow) {
        ui.app()
            .set_total_size_label(format_bytes(self.snapshot.total_size_bytes).into());
        self.update_download_dest_path(ui);

        let lang = Lang::from_code(ui.app().get_lang().as_str());
        let load_cover = |cover_path: &str| -> (bool, slint::Image) {
            if !cover_path.is_empty() {
                let p = Path::new(cover_path);
                if p.is_file()
                    && let Ok(img) = slint::Image::load_from_path(p)
                {
                    return (true, img);
                }
            }
            (false, slint::Image::default())
        };
        let mut vault_items = vec![VaultItemData {
            id: 0,
            name: tr(lang, "vault.all_folders").into(),
            path: String::new().into(),
            count_label: self.snapshot.assets.len().to_string().into(),
            size_label: format_bytes(self.snapshot.total_size_bytes).into(),
            selected: self.selected_vault_id == 0,
            has_cover: false,
            cover_image: slint::Image::default(),
        }];
        for v in &self.snapshot.vaults {
            let (has_cover, cover_image) = load_cover(&v.cover_image_path);
            vault_items.push(VaultItemData {
                id: i32::try_from(v.id).unwrap_or(0),
                name: v.name.clone().into(),
                path: v.folder_path.clone().into(),
                count_label: v.asset_count.to_string().into(),
                size_label: format_bytes(v.size_bytes).into(),
                selected: self.selected_vault_id == v.id,
                has_cover,
                cover_image,
            });
        }
        ui.app()
            .set_vaults(ModelRc::new(VecModel::from(vault_items)));

        let mut cat_items = vec![CategoryItemData {
            id: 0,
            name: "Todas Categorias".into(),
            selected: self.selected_category_id == 0,
        }];
        for c in &self.snapshot.categories {
            cat_items.push(CategoryItemData {
                id: i32::try_from(c.id).unwrap_or(0),
                name: c.name.clone().into(),
                selected: self.selected_category_id == c.id,
            });
        }
        ui.app()
            .set_categories(ModelRc::new(VecModel::from(cat_items)));

        let q = self.search.trim().to_lowercase();
        let asset_items: Vec<AssetItemData> = self
            .snapshot
            .assets
            .iter()
            .filter(|a| {
                if self.selected_vault_id > 0 && a.vault_id != self.selected_vault_id {
                    return false;
                }
                if self.selected_category_id > 0 && a.category_id != Some(self.selected_category_id)
                {
                    return false;
                }
                if self.format_filter != "all"
                    && !a.format.eq_ignore_ascii_case(&self.format_filter)
                {
                    return false;
                }
                if !q.is_empty() {
                    // Task 7a: Search strictly by asset name / description
                    let hay = format!("{} {}", a.title, a.file_name).to_lowercase();
                    if !hay.contains(&q) {
                        return false;
                    }
                }
                true
            })
            .map(|a| AssetItemData {
                id: i32::try_from(a.id).unwrap_or(0),
                title: a.title.clone().into(),
                subtitle: a.file_name.clone().into(),
                vault_name: a.vault_name.clone().into(),
                category_name: a.category_name.clone().into(),
                size_label: format_bytes(a.size_bytes).into(),
                duration_label: format_duration(a.duration_secs).into(),
                created_at: a.created_at.clone().into(),
                format: a.format.clone().into(),
                compressed: a.compressed,
                is_video: !a.format.eq_ignore_ascii_case("mp3"),
                has_thumb: false,
                thumb: slint::Image::default(),
            })
            .collect();
        ui.app()
            .set_assets(ModelRc::new(VecModel::from(asset_items)));

        ui.app()
            .set_selected_vault_id(i32::try_from(self.selected_vault_id).unwrap_or(0));
        ui.app()
            .set_selected_category_id(i32::try_from(self.selected_category_id).unwrap_or(0));
        let vault_filter_label = self
            .snapshot
            .vaults
            .iter()
            .find(|v| self.selected_vault_id > 0 && v.id == self.selected_vault_id)
            .map_or_else(|| tr(lang, "vault.all_folders"), |v| v.name.as_str());
        ui.app()
            .set_vault_folder_filter_label(vault_filter_label.into());
        let selected_vault = self
            .snapshot
            .vaults
            .iter()
            .find(|v| self.selected_vault_id > 0 && v.id == self.selected_vault_id);
        let scope_assets: Vec<_> = self
            .snapshot
            .assets
            .iter()
            .filter(|a| self.selected_vault_id == 0 || a.vault_id == self.selected_vault_id)
            .collect();
        let mp4_cnt = scope_assets
            .iter()
            .filter(|a| !a.format.eq_ignore_ascii_case("mp3"))
            .count();
        let mp3_cnt = scope_assets
            .iter()
            .filter(|a| a.format.eq_ignore_ascii_case("mp3"))
            .count();
        let scope_bytes = selected_vault.map_or(self.snapshot.total_size_bytes, |v| v.size_bytes);
        if let Some(v) = selected_vault {
            ui.app().set_library_hero_title(v.name.clone().into());
            ui.app()
                .set_library_hero_eyebrow(format!("PLAYLIST · exports/{}/", v.name).into());
            let (has_cover, cover_img) = load_cover(&v.cover_image_path);
            ui.app().set_library_hero_has_cover(has_cover);
            ui.app().set_library_hero_cover(cover_img);
        } else {
            ui.app()
                .set_library_hero_title(tr(lang, "lib.all_playlists").into());
            ui.app()
                .set_library_hero_eyebrow("LIBRARY · exports/".into());
            ui.app().set_library_hero_has_cover(false);
            ui.app().set_library_hero_cover(slint::Image::default());
        }
        ui.app().set_library_hero_stats(
            format!(
                "{} items ({mp4_cnt} .mp4 · {mp3_cnt} .mp3) · {}",
                scope_assets.len(),
                format_bytes(scope_bytes)
            )
            .into(),
        );
        let uncompressed_cnt = scope_assets.iter().filter(|a| !a.compressed).count();
        ui.app()
            .set_library_uncompressed_count(i32::try_from(uncompressed_cnt).unwrap_or(0));

        let active_lib_asset = self
            .library_active_asset_id
            .and_then(|aid| scope_assets.iter().copied().find(|a| a.id == aid))
            .or_else(|| {
                scope_assets
                    .iter()
                    .copied()
                    .find(|a| !a.format.eq_ignore_ascii_case("mp3"))
            })
            .or_else(|| scope_assets.first().copied());
        if let Some(a) = active_lib_asset {
            let is_mp4 = !a.format.eq_ignore_ascii_case("mp3");
            ui.app()
                .set_library_active_id(i32::try_from(a.id).unwrap_or(0));
            ui.app()
                .set_library_active_title(a.file_name.clone().into());
            ui.app().set_library_active_is_mp4(is_mp4);
            ui.app().set_library_active_meta(
                format!(
                    "exports/{}/{}/ · {} · {} · {}",
                    a.vault_name,
                    if is_mp4 { "video" } else { "audio" },
                    a.category_name,
                    format_duration(a.duration_secs),
                    format_bytes(a.size_bytes)
                )
                .into(),
            );
        } else {
            ui.app().set_library_active_id(0);
            ui.app().set_library_active_title("".into());
            ui.app().set_library_active_meta("".into());
            ui.app().set_library_active_is_mp4(true);
        }

        let src_v_label = self
            .snapshot
            .vaults
            .iter()
            .find(|v| v.id == self.manage_src_vault_id)
            .map(|v| format!("exports/{}/ ({})", v.name, v.asset_count))
            .unwrap_or_else(|| "Select".into());
        let dst_v_label = self
            .snapshot
            .vaults
            .iter()
            .find(|v| v.id == self.manage_dst_vault_id)
            .map(|v| format!("exports/{}/ ({})", v.name, v.asset_count))
            .unwrap_or_else(|| "Select".into());
        let src_c_label = self
            .snapshot
            .categories
            .iter()
            .find(|c| c.id == self.manage_src_cat_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Select".into());
        let dst_c_label = self
            .snapshot
            .categories
            .iter()
            .find(|c| c.id == self.manage_dst_cat_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Select".into());
        ui.app().set_manage_src_vault_label(src_v_label.into());
        let (manage_has_cover, manage_cover_img) = self
            .snapshot
            .vaults
            .iter()
            .find(|v| v.id == self.manage_src_vault_id)
            .map_or((false, slint::Image::default()), |v| {
                load_cover(&v.cover_image_path)
            });
        ui.app().set_manage_vault_has_cover(manage_has_cover);
        ui.app().set_manage_vault_cover(manage_cover_img);
        ui.app().set_manage_dst_vault_label(dst_v_label.into());
        ui.app().set_manage_src_cat_label(src_c_label.into());
        ui.app().set_manage_dst_cat_label(dst_c_label.into());
        let cat_filter_label = self
            .snapshot
            .categories
            .iter()
            .find(|c| self.selected_category_id > 0 && c.id == self.selected_category_id)
            .map_or_else(|| tr(lang, "vault.all_categories"), |c| c.name.as_str());
        ui.app()
            .set_vault_category_filter_label(cat_filter_label.into());

        let active_vault_label = self
            .active_target_vault()
            .and_then(|(vid, _)| self.snapshot.vaults.iter().find(|v| v.id == vid))
            .map(|v| format!("exports/{}/", v.name))
            .unwrap_or_else(|| "Select folder".into());
        ui.app().set_download_vault_label(active_vault_label.into());

        let active_cat_label = self
            .active_target_category()
            .and_then(|cid| self.snapshot.categories.iter().find(|c| c.id == cid))
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Select category".into());
        ui.app()
            .set_download_category_label(active_cat_label.into());

        let active_tab = ui.app().get_active_tab();
        let active_platform_slug = if (1..=5).contains(&active_tab) {
            Some(tab_to_platform(active_tab).as_str())
        } else {
            None
        };
        let recent_dl_items: Vec<AssetItemData> = active_platform_slug
            .map(|slug| {
                self.snapshot
                    .assets
                    .iter()
                    .filter(|a| a.platform.eq_ignore_ascii_case(slug))
                    .take(8)
                    .map(|a| AssetItemData {
                        id: i32::try_from(a.id).unwrap_or(0),
                        title: a.title.clone().into(),
                        subtitle: a.file_name.clone().into(),
                        vault_name: a.vault_name.clone().into(),
                        category_name: a.category_name.clone().into(),
                        size_label: format_bytes(a.size_bytes).into(),
                        duration_label: format_duration(a.duration_secs).into(),
                        created_at: a.created_at.clone().into(),
                        format: a.format.clone().into(),
                        compressed: a.compressed,
                        is_video: !a.format.eq_ignore_ascii_case("mp3"),
                        has_thumb: false,
                        thumb: slint::Image::default(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        ui.app()
            .set_download_recent_assets(ModelRc::new(VecModel::from(recent_dl_items)));

        let history_visible = ui.app().get_active_tab() == 9;
        let hist_items: Vec<HistoryItemData> = self
            .history
            .iter()
            .filter(|h| matches_history_filter(&h.action, &self.history_filter))
            .map(|h| self.history_card(h, history_visible))
            .collect();
        ui.app()
            .set_history_entries(ModelRc::new(VecModel::from(hist_items)));
        ui.app()
            .set_history_filter(self.history_filter.clone().into());
        ui.app()
            .set_format_filter(self.format_filter.clone().into());
        self.sync_media(ui);
    }
}

/// Saves a change of the preferences, or shows on screen why it was not saved.
fn save_prefs_or_show(
    ui: &DoClipWindow,
    backend: &MobileBackend,
    change: impl FnOnce(&mut AppPrefs),
) -> Option<AppPrefs> {
    backend
        .update_prefs(change)
        .inspect_err(|err| {
            ui.app().set_status_is_error(true);
            ui.app().set_status_message(err.into());
        })
        .ok()
}

/// A database write or read that must work: its failure is reported.
fn watch_db<T>(result: laravel::Result<T>) -> Result<T, String> {
    telemetry::watch("database", result.map_err(|err| err.to_string()))
}

/// Filters SQLite activity audit entries for the mobile History filter chips.
#[must_use]
pub fn matches_history_filter(action: &str, filter: &str) -> bool {
    match filter {
        "all" | "" => true,
        "download" => action.contains("download"),
        "edit" => action.contains("edit") || action.contains("renamed") || action.contains("moved"),
        "split60" => action.contains("split"),
        "vault" => action.contains("vault") || action.contains("category"),
        "delete" => action.contains("deleted"),
        other => action.eq_ignore_ascii_case(other),
    }
}

/// What the user reads after "Compress": nothing to do, what was saved and what failed.
#[must_use]
pub fn compression_message(summary: &CompressionBatchSummary) -> String {
    if summary.compressed_count == 0 && summary.failed_count == 0 {
        return "All videos & .mp3 audios here are already compressed.".into();
    }
    let done = format!(
        "Compressed {} item(s) · Saved {} (skipped {} already done).",
        summary.compressed_count,
        format_bytes(summary.saved_bytes),
        summary.skipped_already_compressed
    );
    if summary.failed_count == 0 {
        done
    } else {
        format!(
            "{} item(s) could not be compressed. {done}",
            summary.failed_count
        )
    }
}

/// Builds structured 60-second Reels split plan rows for the mobile 60 Seconds screen.
#[must_use]
pub fn build_split_part_rows(base_name: &str, duration_secs: f64) -> Vec<SplitPartData> {
    let Ok(parts) = plan_60s_splits(duration_secs) else {
        return Vec::new();
    };
    let stem = sanitize_filename(base_name, "reels");
    let total = parts.len();
    parts
        .into_iter()
        .map(|part| SplitPartData {
            index: i32::try_from(part.index).unwrap_or(0),
            selected: true,
            index_label: format!("{}/{total}", part.index).into(),
            file_name: format!("{}.mp4", split_part_stem(&stem, part.index, total)).into(),
            range_label: format!(
                "{} – {} · {:.0}s",
                format_duration(part.start_secs),
                format_duration(part.end_secs),
                part.duration_secs.max(0.0)
            )
            .into(),
        })
        .collect()
}

fn tab_to_platform(tab: i32) -> MediaPlatform {
    match tab {
        1 => MediaPlatform::YouTube,
        2 => MediaPlatform::X,
        3 => MediaPlatform::Reddit,
        4 => MediaPlatform::Instagram,
        5 => MediaPlatform::TikTok,
        _ => MediaPlatform::YouTube,
    }
}

#[cfg(target_os = "android")]
fn platform_to_tab(p: MediaPlatform) -> i32 {
    match p {
        MediaPlatform::YouTube => 1,
        MediaPlatform::X => 2,
        MediaPlatform::Reddit => 3,
        MediaPlatform::Instagram => 4,
        MediaPlatform::TikTok => 5,
        _ => 1,
    }
}

fn accent_option(accent: AccentColor, lang: Lang) -> AccentOption {
    let color = |rgb: u32| {
        let [_, r, g, b] = rgb.to_be_bytes();
        slint::Color::from_rgb_u8(r, g, b)
    };
    let dark = accent.tone(true);
    let light = accent.tone(false);
    AccentOption {
        code: accent.code().into(),
        name: tr(lang, accent.label_key()).into(),
        dark: color(dark.accent),
        dark_on: color(dark.foreground),
        dark_soft: color(dark.soft),
        dark_outline: color(dark.outline),
        light: color(light.accent),
        light_on: color(light.foreground),
        light_soft: color(light.soft),
        light_outline: color(light.outline),
    }
}

fn apply_lang_to_window(ui: &DoClipWindow, lang: Lang) {
    ui.app().set_lang(lang.code().into());
    let accents: Vec<_> = AccentColor::ALL
        .into_iter()
        .map(|accent| accent_option(accent, lang))
        .collect();
    ui.app()
        .set_accent_options(ModelRc::new(VecModel::from(accents)));
    ui.app()
        .set_lbl_accent_title(tr(lang, "cfg.accent_title").into());
    ui.app()
        .set_lbl_accent_desc(tr(lang, "cfg.accent_desc").into());
    ui.app().set_media_text(screens::media_text(lang));
    ui.app().set_text(text::ui_text(lang));
    ui.app().set_report_text(reports::text(lang));
    ui.app().set_lbl_home(tr(lang, "nav.home").into());
    ui.app().set_lbl_library(tr(lang, "nav.library").into());
    ui.app()
        .set_lbl_edit_video(tr(lang, "nav.edit_video").into());
    ui.app().set_lbl_split60(tr(lang, "nav.split60").into());
    ui.app().set_lbl_history(tr(lang, "nav.history").into());
    ui.app().set_lbl_settings(tr(lang, "nav.settings").into());
    ui.app().set_lbl_login_btn(tr(lang, "login.submit").into());
    ui.app().set_lbl_user(tr(lang, "login.username").into());
    ui.app().set_lbl_pass(tr(lang, "login.password").into());
    ui.app().set_lbl_logout(tr(lang, "auth.logout").into());
    ui.app().set_lbl_watch(tr(lang, "btn.watch").into());
    ui.app().set_lbl_rename(tr(lang, "btn.rename_edit").into());
    ui.app().set_lbl_delete(tr(lang, "btn.delete").into());
    ui.app()
        .set_lbl_update_title(tr(lang, "upd.available_title").into());
    ui.app()
        .set_lbl_update_body(tr(lang, "upd.available_body").into());
    ui.app().set_lbl_update_cta(tr(lang, "upd.cta_to").into());
    ui.app()
        .set_lbl_create_account(tr(lang, "auth.create_account").into());
    ui.app()
        .set_lbl_setup_title(tr(lang, "auth.setup_title").into());
    ui.app()
        .set_lbl_back_to_login(tr(lang, "auth.back_to_login").into());
    ui.app()
        .set_lbl_forgot_backup(tr(lang, "auth.forgot_backup").into());
    ui.app()
        .set_lbl_backup_title(tr(lang, "auth.backup_codes_title").into());
    ui.app()
        .set_lbl_backup_hint(tr(lang, "auth.backup_codes_hint").into());
    ui.app()
        .set_lbl_auto_logout_title(tr(lang, "cfg.auto_logout_title").into());
    ui.app()
        .set_lbl_auto_logout_desc(tr(lang, "cfg.auto_logout_desc").into());
    ui.app()
        .set_lbl_auto_logout_never(tr(lang, "cfg.auto_logout_never").into());
    ui.app()
        .set_lbl_auto_logout_5m(tr(lang, "cfg.auto_logout_5m").into());
    ui.app()
        .set_lbl_auto_logout_15m(tr(lang, "cfg.auto_logout_15m").into());
    ui.app()
        .set_lbl_auto_logout_30m(tr(lang, "cfg.auto_logout_30m").into());
    ui.app()
        .set_lbl_auto_logout_60m(tr(lang, "cfg.auto_logout_60m").into());
}

/// Runs the DoClip Slint mobile UI backed by SQLite and the platform bridge.
pub fn run(
    window: DoClipWindow,
    db_path: PathBuf,
    bridge: Rc<dyn PlatformBridge>,
) -> Result<(), Box<dyn std::error::Error>> {
    let backend = MobileBackend::boot(db_path).map_err(std::io::Error::other)?;
    #[cfg(target_os = "android")]
    backend.discard_picked_copies();
    let _wired = wire(&window, backend, &bridge);
    bridge.query_safe_insets();
    bridge.check_pending_share();
    window.run()?;
    Ok(())
}

/// Window handle given to user callbacks: using it restarts the inactivity countdown.
#[derive(Clone)]
struct ActiveWindow {
    window: Weak<DoClipWindow>,
    last_activity: Rc<Cell<Instant>>,
}

impl ActiveWindow {
    fn upgrade(&self) -> Option<DoClipWindow> {
        self.last_activity.set(Instant::now());
        self.window.upgrade()
    }
}

/// Playing or processing media is use of the app, even without touching it.
fn is_working(ui: &DoClipWindow) -> bool {
    ui.app().get_player_playing()
        || ui.app().get_download_stage() != 0
        || ui.app().get_edit_busy()
        || ui.app().get_split_busy()
}

/// Library behind a wired window. Its periodic jobs stop when this is dropped.
#[must_use]
pub struct WiredWindow {
    state: Rc<RefCell<UiController>>,
    _idle_logout: slint::Timer,
    _reports: slint::Timer,
}

impl WiredWindow {
    /// Saves the output of a native job, as `onMediaJobFinished` does on Android.
    pub fn finish_media_job(&self, ui: &DoClipWindow, kind: &str, json_payload: &str) {
        handle_media_job_finished(&self.state, ui, kind, json_payload);
    }
}

/// Fills the window from the library and connects its callbacks, without showing it.
pub fn wire(
    window: &DoClipWindow,
    backend: MobileBackend,
    bridge: &Rc<dyn PlatformBridge>,
) -> WiredWindow {
    let snapshot = backend.load_snapshot().unwrap_or_default();
    let history = backend.list_history(150).unwrap_or_default();
    let prefs = backend.load_prefs().unwrap_or_default();

    bridge.configure(window.as_weak());
    window.app().set_build_display(crate::BUILD_DISPLAY.into());
    window
        .app()
        .set_app_version(env!("CARGO_PKG_VERSION").into());
    window.app().set_dark_mode(prefs.theme != "light");
    apply_lang_to_window(window, Lang::from_code(&prefs.lang));
    window
        .app()
        .set_accent(accent_option(prefs.accent, Lang::from_code(&prefs.lang)));
    window
        .app()
        .set_zoom_pct(i32::from(normalize_zoom_pct(prefs.zoom_pct)));
    window.app().set_auto_upgrade(prefs.auto_upgrade);
    let initial_auto_logout = normalize_auto_logout_mins(prefs.auto_logout_mins);
    window
        .app()
        .set_auto_logout_mins(i32::try_from(initial_auto_logout).unwrap_or(30));
    window.app().set_session_delete_enabled(false);

    let initial_users = backend.list_users().unwrap_or_default();
    let is_first_setup = !prefs.setup_completed && initial_users.len() <= 1;
    window.app().set_first_setup(is_first_setup);
    if is_first_setup {
        window.app().set_auth_mode("register".into());
        window.app().set_login_username("".into());
        window.app().set_login_password("".into());
        window.app().set_login_remember(false);
    } else {
        window.app().set_auth_mode("login".into());
        if let Some(saved) = backend.load_saved_login() {
            window.app().set_login_username(saved.username.into());
            window.app().set_login_password(saved.password.into());
            window.app().set_login_remember(true);
        } else {
            window.app().set_login_username("".into());
            window.app().set_login_password("".into());
            window.app().set_login_remember(false);
        }
    }

    if !auth::enabled() {
        window.app().set_logged_in(true);
        window.app().set_current_user("alex".into());
        window
            .app()
            .set_totp_enabled(backend.is_totp_enabled("alex").unwrap_or(false));
    }

    let last_activity = Rc::new(Cell::new(Instant::now()));
    let user = ActiveWindow {
        window: window.as_weak(),
        last_activity: Rc::clone(&last_activity),
    };
    let pending_backup_codes: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let pending_created_user: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let pending_totp_session: Rc<RefCell<Option<crate::domain::AuthSession>>> =
        Rc::new(RefCell::new(None));
    let pending_totp_secret: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));

    let state = Rc::new(RefCell::new(UiController {
        backend,
        snapshot,
        history,
        selected_vault_id: 0,
        selected_category_id: 0,
        manage_src_vault_id: 0,
        manage_dst_vault_id: 0,
        manage_src_cat_id: 0,
        manage_dst_cat_id: 0,
        library_active_asset_id: None,
        download_category_id: None,
        format_filter: "all".into(),
        history_filter: "all".into(),
        search: String::new(),
        edit_source: None,
        split_source: None,
        media: screens::MediaState::default(),
        bridge: Rc::clone(bridge),
    }));
    state.borrow().sync_window(window);

    // Register global JNI event hooks via Slint callbacks or shared Rc
    #[cfg(target_os = "android")]
    crate::android::register_controller(Rc::clone(&state));

    // Auto-upgrade check against public GitHub Releases (`latest`) at session start + every 1 hour
    if prefs.auto_upgrade {
        bridge.check_github_release();
    }
    {
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_open_update_url(move || {
            let Some(ui) = weak.upgrade() else { return };
            let url = ui.app().get_remote_update_url().to_string();
            let target = if url.trim().is_empty() {
                crate::domain::GITHUB_LATEST_RELEASE_PAGE_URL.to_string()
            } else {
                url
            };
            if let Err(err) = br.open_url(&target) {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
            }
        });
    }

    // Auth: live lowercase username sanitization & strong password checklist
    {
        let weak = user.clone();
        window.app().on_auth_inputs_changed(move || {
            let Some(ui) = weak.upgrade() else { return };
            let raw_user = ui.app().get_login_username().to_string();
            let clean_user = auth::sanitize_username_input(&raw_user);
            if clean_user != raw_user {
                ui.app().set_login_username(clean_user.into());
            }
            let pw = ui.app().get_login_password().to_string();
            let checks = auth::evaluate_password_strength(&pw);
            ui.app().set_pw_has_len(checks.min_len);
            ui.app().set_pw_has_upper(checks.has_upper);
            ui.app().set_pw_has_lower(checks.has_lower);
            ui.app().set_pw_has_digit(checks.has_digit);
            ui.app().set_pw_has_special(checks.has_special);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_switch_auth_mode(move |mode| {
            let Some(ui) = weak.upgrade() else { return };
            ui.app().set_auth_mode(mode.clone());
            ui.app().set_login_error("".into());
            ui.app().set_login_totp_code("".into());
            ui.app().set_recover_backup_code("".into());
            ui.app().set_pw_has_len(false);
            ui.app().set_pw_has_upper(false);
            ui.app().set_pw_has_lower(false);
            ui.app().set_pw_has_digit(false);
            ui.app().set_pw_has_special(false);
            if mode.as_str() == "login" {
                if let Some(saved) = st.borrow().backend.load_saved_login() {
                    ui.app().set_login_username(saved.username.into());
                    ui.app().set_login_password(saved.password.into());
                    ui.app().set_login_remember(true);
                } else {
                    ui.app().set_login_username("".into());
                    ui.app().set_login_password("".into());
                    ui.app().set_login_remember(false);
                }
            } else {
                ui.app().set_login_password("".into());
                if mode.as_str() == "register" {
                    ui.app().set_login_username("".into());
                }
            }
        });
    }

    // Login
    {
        let st = Rc::clone(&state);
        let pending_2fa = Rc::clone(&pending_totp_session);
        let weak = user.clone();
        window.app().on_login_submit(move || {
            let Some(ui) = weak.upgrade() else { return };
            let user = auth::sanitize_username_input(&ui.app().get_login_username());
            let pass = ui.app().get_login_password().to_string();
            let remember = ui.app().get_login_remember();
            let users = st.borrow().backend.list_users().unwrap_or_default();
            if let Some(session) = auth::authenticate_with_users(&user, &pass, &users) {
                let _ = st.borrow().backend.mark_setup_completed();
                if remember {
                    let _ = st.borrow().backend.save_saved_login(&user, &pass);
                } else {
                    let _ = st.borrow().backend.clear_saved_login();
                }
                let totp_on = st
                    .borrow()
                    .backend
                    .is_totp_enabled(&session.username)
                    .unwrap_or(false);
                if totp_on {
                    *pending_2fa.borrow_mut() = Some(session);
                    ui.app().set_login_error("".into());
                    ui.app().set_login_totp_code("".into());
                    ui.app().set_auth_mode("totp".into());
                } else {
                    ui.app().set_first_setup(false);
                    ui.app().set_logged_in(true);
                    ui.app().set_current_user(session.username.into());
                    ui.app().set_totp_enabled(false);
                    ui.app().set_login_error("".into());
                    ui.app().set_login_password("".into());
                    st.borrow().sync_window(&ui);
                }
            } else {
                ui.app()
                    .set_login_error("Invalid username or password.".into());
                ui.app().set_login_password("".into());
            }
        });
    }

    // Offline 2FA verification during login
    {
        let st = Rc::clone(&state);
        let pending_2fa = Rc::clone(&pending_totp_session);
        let weak = user.clone();
        window.app().on_totp_login_submit(move || {
            let Some(ui) = weak.upgrade() else { return };
            let Some(session) = pending_2fa.borrow().clone() else {
                ui.app().set_auth_mode("login".into());
                return;
            };
            let code = ui.app().get_login_totp_code().to_string();
            let ok = st
                .borrow()
                .backend
                .verify_user_totp_or_backup(&session.username, &code)
                .unwrap_or(false);
            if ok {
                *pending_2fa.borrow_mut() = None;
                ui.app().set_first_setup(false);
                ui.app().set_logged_in(true);
                ui.app().set_current_user(session.username.into());
                ui.app().set_totp_enabled(true);
                ui.app().set_login_error("".into());
                ui.app().set_login_totp_code("".into());
                ui.app().set_login_password("".into());
                ui.app().set_auth_mode("login".into());
                st.borrow().sync_window(&ui);
            } else {
                ui.app()
                    .set_login_error("Invalid 2FA code. Check your authenticator app.".into());
                ui.app().set_login_totp_code("".into());
            }
        });
    }

    // Offline 2FA setup & management in Settings
    {
        let secret_rc = Rc::clone(&pending_totp_secret);
        let weak = user.clone();
        window.app().on_totp_start_setup(move || {
            let Some(ui) = weak.upgrade() else { return };
            let uname = ui.app().get_current_user().to_string();
            if !ui.app().get_logged_in() || uname.trim().is_empty() {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(
                    "Sign in with an existing account before configuring 2FA.".into(),
                );
                return;
            }
            match auth::build_totp_setup(&uname) {
                Ok(setup) => {
                    *secret_rc.borrow_mut() = setup.secret_base32.clone();
                    ui.app().set_totp_manual_key(setup.formatted_secret.into());
                    ui.app().set_totp_verify_code("".into());
                    if let Some(img) = build_slint_qr_image(setup.qr_width, &setup.qr_modules) {
                        ui.app().set_totp_qr_image(img);
                    }
                    ui.app().set_totp_setup_open(true);
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let secret_rc = Rc::clone(&pending_totp_secret);
        let weak = user.clone();
        window.app().on_totp_cancel_setup(move || {
            let Some(ui) = weak.upgrade() else { return };
            secret_rc.borrow_mut().clear();
            ui.app().set_totp_setup_open(false);
            ui.app().set_totp_verify_code("".into());
        });
    }
    {
        let br = Rc::clone(bridge);
        let secret_rc = Rc::clone(&pending_totp_secret);
        let weak = user.clone();
        window.app().on_totp_copy_key(move || {
            let Some(ui) = weak.upgrade() else { return };
            let key = secret_rc.borrow().clone();
            if !key.is_empty() {
                let _ = br.copy_to_clipboard(&key);
                ui.app().set_status_is_error(false);
                ui.app().set_status_message("2FA setup key copied.".into());
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let secret_rc = Rc::clone(&pending_totp_secret);
        let weak = user.clone();
        window.app().on_totp_confirm_setup(move || {
            let Some(ui) = weak.upgrade() else { return };
            let uname = ui.app().get_current_user().to_string();
            let secret = secret_rc.borrow().clone();
            let code = ui.app().get_totp_verify_code().to_string();
            let result = st.borrow().backend.enable_user_totp(&uname, &secret, &code);
            match result {
                Ok(()) => {
                    secret_rc.borrow_mut().clear();
                    ui.app().set_totp_enabled(true);
                    ui.app().set_totp_setup_open(false);
                    ui.app().set_totp_verify_code("".into());
                    ui.app().set_status_is_error(false);
                    ui.app()
                        .set_status_message("2FA (Google Authenticator) enabled.".into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_totp_disable(move || {
            let Some(ui) = weak.upgrade() else { return };
            let uname = ui.app().get_current_user().to_string();
            let cred = ui.app().get_totp_disable_input().to_string();
            let result = st.borrow().backend.disable_user_totp(&uname, &cred);
            match result {
                Ok(()) => {
                    ui.app().set_totp_enabled(false);
                    ui.app().set_totp_disable_input("".into());
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_message("2FA disabled.".into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }

    // Logout
    {
        let st = Rc::clone(&state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_logout(move || {
            if let Some(ui) = weak.upgrade() {
                if let Err(err) = br.player_command("stop", "") {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
                ui.app().set_logged_in(false);
                ui.app().set_current_user("".into());
                ui.app().set_session_delete_enabled(false);
                ui.app().set_totp_enabled(false);
                ui.app().set_totp_setup_open(false);
                ui.app().set_auth_mode("login".into());
                if let Some(saved) = st.borrow().backend.load_saved_login() {
                    ui.app().set_login_username(saved.username.into());
                    ui.app().set_login_password(saved.password.into());
                    ui.app().set_login_remember(true);
                } else {
                    ui.app().set_login_username("".into());
                    ui.app().set_login_password("".into());
                    ui.app().set_login_remember(false);
                }
            }
        });
    }

    // Language (i18n) selector
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_set_language(move |code| {
            let Some(ui) = weak.upgrade() else { return };
            let lang = Lang::from_code(code.as_str());
            apply_lang_to_window(&ui, lang);
            let saved = save_prefs_or_show(&ui, &st.borrow().backend, |prefs| {
                prefs.lang = lang.code().to_string();
            });
            if saved.is_none() {
                return;
            }
            st.borrow().sync_window(&ui);
            ui.app().set_status_is_error(false);
            ui.app().set_status_is_warning(false);
            ui.app()
                .set_status_message(format!("Language: {}", lang.label()).into());
        });
    }
    // Theme toggle, accent color, Session Delete guard, Auto-upgrade & Zoom
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_set_accent(move |code| {
            let Some(ui) = weak.upgrade() else { return };
            let accent = AccentColor::parse(&code).unwrap_or_default();
            let saved = save_prefs_or_show(&ui, &st.borrow().backend, |prefs| {
                prefs.accent = accent;
            });
            let Some(prefs) = saved else { return };
            ui.app()
                .set_accent(accent_option(accent, Lang::from_code(&prefs.lang)));
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_toggle_theme(move || {
            let Some(ui) = weak.upgrade() else { return };
            let next = !ui.app().get_dark_mode();
            ui.app().set_dark_mode(next);
            save_prefs_or_show(&ui, &st.borrow().backend, |prefs| {
                prefs.theme = if next { "dark" } else { "light" }.into();
            });
        });
    }
    {
        let weak = user.clone();
        window.app().on_toggle_session_delete(move || {
            let Some(ui) = weak.upgrade() else { return };
            let next = !ui.app().get_session_delete_enabled();
            ui.app().set_session_delete_enabled(next);
            ui.app().set_status_is_error(false);
            ui.app().set_status_message(
                if next {
                    "Exclusão ATIVADA apenas para esta sessão."
                } else {
                    "Exclusão DESATIVADA nesta sessão (protegido)."
                }
                .into(),
            );
        });
    }
    {
        let st = Rc::clone(&state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_toggle_auto_upgrade(move || {
            let Some(ui) = weak.upgrade() else { return };
            let next = !ui.app().get_auto_upgrade();
            ui.app().set_auto_upgrade(next);
            let saved = save_prefs_or_show(&ui, &st.borrow().backend, |prefs| {
                prefs.auto_upgrade = next;
            });
            if saved.is_none() {
                return;
            }
            if next {
                br.check_github_release();
            } else {
                ui.app().set_remote_update_available(false);
            }
            ui.app().set_status_is_error(false);
            ui.app().set_status_message(
                if next {
                    "Auto-upgrade ativado (verifica GitHub Releases ao iniciar e a cada 1 hora)."
                } else {
                    "Auto-upgrade desativado."
                }
                .into(),
            );
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_set_zoom_pct(move |pct| {
            let Some(ui) = weak.upgrade() else { return };
            let normalized = normalize_zoom_pct(u16::try_from(pct.max(80)).unwrap_or(100));
            ui.app().set_zoom_pct(i32::from(normalized));
            let saved = save_prefs_or_show(&ui, &st.borrow().backend, |prefs| {
                prefs.zoom_pct = normalized;
            });
            if saved.is_none() {
                return;
            }
            ui.app().set_status_is_error(false);
            ui.app()
                .set_status_message(format!("Zoom salvo: {normalized}%.").into());
        });
    }

    // Register new account (strong password + 5 backup recovery codes)
    {
        let st = Rc::clone(&state);
        let codes_rc = Rc::clone(&pending_backup_codes);
        let user_rc = Rc::clone(&pending_created_user);
        let weak = user.clone();
        window.app().on_register_submit(move || {
            let Some(ui) = weak.upgrade() else { return };
            let user = auth::sanitize_username_input(&ui.app().get_login_username());
            ui.app().set_login_username(user.clone().into());
            let pass = ui.app().get_login_password().to_string();
            let result = st.borrow().backend.register_user_account(&user, &pass);
            match result {
                Ok(created) => {
                    *codes_rc.borrow_mut() = created.backup_codes.clone();
                    *user_rc.borrow_mut() = created.session.username;
                    let model_codes: Vec<SharedString> =
                        created.backup_codes.into_iter().map(Into::into).collect();
                    ui.app()
                        .set_generated_backup_codes(ModelRc::new(VecModel::from(model_codes)));
                    ui.app().set_first_setup(false);
                    ui.app().set_login_error("".into());
                    ui.app().set_login_password("".into());
                    ui.app().set_auth_mode("backup-codes".into());
                }
                Err(err) => {
                    ui.app().set_login_error(err.into());
                }
            }
        });
    }
    {
        let br = Rc::clone(bridge);
        let codes_rc = Rc::clone(&pending_backup_codes);
        let user_rc = Rc::clone(&pending_created_user);
        let weak = user.clone();
        window.app().on_copy_backup_codes(move || {
            let Some(ui) = weak.upgrade() else { return };
            let codes = codes_rc.borrow();
            let uname = user_rc.borrow();
            let text = format!("DoClip Backup Codes (@{}):\n{}", *uname, codes.join("\n"));
            let _ = br.copy_to_clipboard(&text);
            ui.app().set_status_is_error(false);
            ui.app().set_status_message("5 backup codes copied.".into());
        });
    }
    {
        let st = Rc::clone(&state);
        let user_rc = Rc::clone(&pending_created_user);
        let codes_rc = Rc::clone(&pending_backup_codes);
        let weak = user.clone();
        window.app().on_finish_backup_codes(move || {
            let Some(ui) = weak.upgrade() else { return };
            let uname = user_rc.borrow().clone();
            codes_rc.borrow_mut().clear();
            ui.app()
                .set_generated_backup_codes(ModelRc::new(VecModel::<SharedString>::default()));
            ui.app().set_current_user(uname.into());
            ui.app().set_totp_enabled(false);
            ui.app().set_totp_setup_open(false);
            ui.app().set_auth_mode("login".into());
            ui.app().set_logged_in(true);
            st.borrow().sync_window(&ui);
        });
    }
    // Recover password with one of the 5 backup codes
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_recover_submit(move || {
            let Some(ui) = weak.upgrade() else { return };
            let user = auth::sanitize_username_input(&ui.app().get_login_username());
            let code = ui.app().get_recover_backup_code().to_string();
            let new_pw = ui.app().get_login_password().to_string();
            let result = st
                .borrow()
                .backend
                .reset_password_with_backup_code(&user, &code, &new_pw);
            match result {
                Ok(session) => {
                    ui.app().set_current_user(session.username.into());
                    ui.app().set_totp_enabled(false);
                    ui.app().set_totp_setup_open(false);
                    ui.app().set_login_error("".into());
                    ui.app().set_login_password("".into());
                    ui.app().set_recover_backup_code("".into());
                    ui.app().set_auth_mode("login".into());
                    ui.app().set_logged_in(true);
                    st.borrow().sync_window(&ui);
                }
                Err(err) => {
                    ui.app().set_login_error(err.into());
                }
            }
        });
    }
    // Auto-logout setting dropdown
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_set_auto_logout_mins(move |mins| {
            let Some(ui) = weak.upgrade() else { return };
            let normalized = normalize_auto_logout_mins(u32::try_from(mins).unwrap_or(30));
            ui.app()
                .set_auto_logout_mins(i32::try_from(normalized).unwrap_or(30));
            ui.app().set_auto_logout_dropdown_open(false);
            let saved = save_prefs_or_show(&ui, &st.borrow().backend, |prefs| {
                prefs.auto_logout_mins = normalized;
            });
            let Some(prefs) = saved else { return };
            let lang = Lang::from_code(&prefs.lang);
            let label = match normalized {
                0 => tr(lang, "cfg.auto_logout_never"),
                5 => tr(lang, "cfg.auto_logout_5m"),
                15 => tr(lang, "cfg.auto_logout_15m"),
                30 => tr(lang, "cfg.auto_logout_30m"),
                _ => tr(lang, "cfg.auto_logout_60m"),
            };
            ui.app().set_status_is_error(false);
            ui.app().set_status_message(
                format!("{}: {label}", tr(lang, "cfg.auto_logout_title")).into(),
            );
        });
    }

    // Tabs
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_tab(move |tab| {
            if let Some(ui) = weak.upgrade() {
                let prev_tab = ui.app().get_active_tab();
                if prev_tab != tab {
                    st.borrow_mut().reset_media_preview_context(&ui);
                }
                if tab == SETTINGS_TAB && prev_tab != SETTINGS_TAB {
                    ui.app().set_return_tab(prev_tab);
                }
                ui.app().set_active_tab(tab);
                ui.app().set_status_message("".into());
                if tab == 9 {
                    st.borrow_mut().reload();
                }
                st.borrow().sync_window(&ui);
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_refresh_history(move || {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().reload();
            st.borrow().sync_window(&ui);
        });
    }
    {
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_copy_history_link(move |url| {
            let Some(ui) = weak.upgrade() else { return };
            match br.copy_to_clipboard(url.as_str()) {
                Ok(()) => {
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_message("Download link copied.".into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window
            .app()
            .on_view_history_asset_in_folder(move |vid, _aid| {
                let Some(ui) = weak.upgrade() else { return };
                let mut ctrl = st.borrow_mut();
                ctrl.reload();
                ctrl.selected_vault_id = i64::from(vid);
                ctrl.selected_category_id = 0;
                ctrl.format_filter = "all".into();
                ctrl.search.clear();
                ui.app().set_search_query("".into());
                ui.app().set_active_tab(0);
                ctrl.sync_window(&ui);
                let folder_name = ctrl
                    .snapshot
                    .vaults
                    .iter()
                    .find(|v| v.id == i64::from(vid))
                    .map(|v| v.name.clone())
                    .unwrap_or_else(|| "Vault".into());
                ui.app().set_status_is_error(false);
                ui.app()
                    .set_status_message(format!("Showing folder: exports/{folder_name}/").into());
            });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_format_filter(move |fmt| {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().format_filter = fmt.to_string();
            st.borrow().sync_window(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_history_filter(move |flt| {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().history_filter = flt.to_string();
            st.borrow().sync_window(&ui);
        });
    }

    // Vault selection & search
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_vault(move |vid| {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().selected_vault_id = i64::from(vid);
            st.borrow().sync_window(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_category(move |cid| {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().selected_category_id = i64::from(cid);
            st.borrow().sync_window(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_search_changed(move |q| {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().search = q.to_string();
            st.borrow().sync_window(&ui);
        });
    }

    // Create & Delete Vault (supports Level-2 subfolders!)
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_create_vault(move |name| {
            let Some(ui) = weak.upgrade() else { return };
            let res = st.borrow().backend.create_vault(name.as_str());
            match res {
                Ok(()) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app()
                        .set_status_message(format!("Pasta '{name}' criada!").into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window
            .app()
            .on_create_vault_in_parent(move |name, as_subfolder| {
                let Some(ui) = weak.upgrade() else { return };
                let parent_id = if as_subfolder {
                    let sel = st.borrow().selected_vault_id;
                    if sel > 0 { Some(sel) } else { None }
                } else {
                    None
                };
                let res = st
                    .borrow()
                    .backend
                    .create_vault_in_parent(name.as_str(), parent_id);
                match res {
                    Ok(()) => {
                        st.borrow_mut().reload();
                        st.borrow().sync_window(&ui);
                        ui.app().set_status_is_error(false);
                        ui.app()
                            .set_status_message(format!("Pasta '{name}' criada!").into());
                    }
                    Err(err) => {
                        ui.app().set_status_is_error(true);
                        ui.app().set_status_message(err.into());
                    }
                }
            });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_create_category(move |name| {
            let Some(ui) = weak.upgrade() else { return };
            let result = st.borrow().backend.create_category(name.as_str());
            match result {
                Ok(upper) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app()
                        .set_status_message(format!("Category '{upper}' created!").into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_request_delete_vault(move |vid| {
            let Some(ui) = weak.upgrade() else { return };
            if !ui.app().get_session_delete_enabled() {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(
                    "Exclusão desativada nesta sessão. Ative em Configurações: 'Deletar itens nessa sessão?'."
                        .into(),
                );
                return;
            }
            let name = st
                .borrow()
                .snapshot
                .vaults
                .iter()
                .find(|v| v.id == i64::from(vid))
                .map(|v| v.name.clone())
                .unwrap_or_else(|| "Pasta".into());
            ui.app().set_modal_target_id(vid);
            ui.app().set_modal_target_label(name.into());
            ui.app().set_modal_kind("confirm-delete-vault".into());
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_confirm_delete_vault(move |vid| {
            let Some(ui) = weak.upgrade() else { return };
            let res = st.borrow().backend.delete_vault(i64::from(vid));
            match res {
                Ok(()) => {
                    let mut ctrl = st.borrow_mut();
                    if ctrl.selected_vault_id == i64::from(vid) {
                        ctrl.selected_vault_id = 0;
                    }
                    ctrl.reload();
                    ctrl.sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_message("Pasta removida.".into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }

    // Import video from gallery
    {
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_import_local_video(move |purpose| {
            let Some(ui) = weak.upgrade() else { return };
            if let Err(err) = br.pick_video(purpose.as_str()) {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
            }
        });
    }

    // Play asset in the native Android player dialog
    {
        let st = Rc::clone(&state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_play_asset(move |aid| {
            let asset = {
                let mut ctrl = st.borrow_mut();
                ctrl.library_active_asset_id = Some(i64::from(aid));
                if let Some(ui) = weak.upgrade() {
                    ctrl.sync_window(&ui);
                }
                ctrl.snapshot
                    .assets
                    .iter()
                    .find(|a| a.id == i64::from(aid))
                    .cloned()
            };
            let options = st.borrow().backend.player_options();
            if let Some(a) = asset
                && let Err(err) = br.play_video(&a.file_path, &a.title, &options)
                && let Some(ui) = weak.upgrade()
            {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
            }
        });
    }

    // Move asset to next vault
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_move_asset_next(move |aid| {
            let Some(ui) = weak.upgrade() else { return };
            let (target_opt, target_name) = {
                let ctrl = st.borrow();
                let asset = ctrl.snapshot.assets.iter().find(|a| a.id == i64::from(aid));
                let Some(a) = asset else { return };
                if ctrl.snapshot.vaults.len() < 2 {
                    ui.app().set_status_is_error(true);
                    ui.app()
                        .set_status_message("Crie outra pasta (Vault) para mover vídeos.".into());
                    return;
                }
                let pos = ctrl
                    .snapshot
                    .vaults
                    .iter()
                    .position(|v| v.id == a.vault_id)
                    .unwrap_or(0);
                let next = &ctrl.snapshot.vaults[(pos + 1) % ctrl.snapshot.vaults.len()];
                (Some(next.id), next.name.clone())
            };
            if let Some(tid) = target_opt {
                let result = st.borrow().backend.move_asset(i64::from(aid), tid);
                match result {
                    Ok(()) => {
                        st.borrow_mut().reload();
                        st.borrow().sync_window(&ui);
                        ui.app().set_status_is_error(false);
                        ui.app()
                            .set_status_message(format!("Movido para '{target_name}'.").into());
                    }
                    Err(err) => {
                        ui.app().set_status_is_error(true);
                        ui.app().set_status_message(err.into());
                    }
                }
            }
        });
    }

    // Cycle asset category
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_cycle_asset_category(move |aid| {
            let Some(ui) = weak.upgrade() else { return };
            let (title, next_cat) = {
                let ctrl = st.borrow();
                let Some(a) = ctrl.snapshot.assets.iter().find(|a| a.id == i64::from(aid)) else {
                    return;
                };
                if ctrl.snapshot.categories.is_empty() {
                    return;
                }
                let idx = a
                    .category_id
                    .and_then(|cid| ctrl.snapshot.categories.iter().position(|c| c.id == cid))
                    .map_or(0, |p| (p + 1) % ctrl.snapshot.categories.len());
                (a.title.clone(), ctrl.snapshot.categories[idx].clone())
            };
            let result =
                st.borrow()
                    .backend
                    .update_asset(i64::from(aid), &title, Some(next_cat.id));
            match result {
                Ok(()) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app()
                        .set_status_message(format!("Categoria: {}", next_cat.name).into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }

    // Open & Save Edit/Rename Asset modal
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_open_edit_asset(move |aid| {
            let Some(ui) = weak.upgrade() else { return };
            let found = st
                .borrow()
                .snapshot
                .assets
                .iter()
                .find(|a| a.id == i64::from(aid))
                .cloned();
            if let Some(a) = found {
                let stem = Path::new(&a.file_name)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&a.title)
                    .to_string();
                ui.app().set_modal_target_id(aid);
                ui.app().set_edit_asset_title(a.title.into());
                ui.app().set_edit_asset_stem(stem.into());
                ui.app().set_modal_kind("edit-asset".into());
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_save_edit_asset(move |aid, title, stem| {
            let Some(ui) = weak.upgrade() else { return };
            let (cat_id, vault_id) = st
                .borrow()
                .snapshot
                .assets
                .iter()
                .find(|a| a.id == i64::from(aid))
                .map(|a| (a.category_id, Some(a.vault_id)))
                .unwrap_or((None, None));
            let result = st.borrow().backend.edit_asset_full(
                i64::from(aid),
                title.as_str(),
                Some(stem.as_str()),
                cat_id,
                vault_id,
            );
            match result {
                Ok(()) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app()
                        .set_status_message("Asset renomeado / atualizado!".into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }

    // Request & Confirm Delete asset (guarded by session_delete_enabled)
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_request_delete_asset(move |aid| {
            let Some(ui) = weak.upgrade() else { return };
            if !ui.app().get_session_delete_enabled() {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(
                    "Exclusão desativada nesta sessão. Ative em Configurações: 'Deletar itens nessa sessão?'."
                        .into(),
                );
                return;
            }
            let title = st
                .borrow()
                .snapshot
                .assets
                .iter()
                .find(|a| a.id == i64::from(aid))
                .map(|a| a.title.clone())
                .unwrap_or_else(|| "Asset".into());
            ui.app().set_modal_target_id(aid);
            ui.app().set_modal_target_label(title.into());
            ui.app().set_modal_kind("confirm-delete-asset".into());
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_confirm_delete_asset(move |aid| {
            let Some(ui) = weak.upgrade() else { return };
            let result = st.borrow().backend.delete_asset(i64::from(aid));
            match result {
                Ok(()) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_message("Vídeo excluído.".into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }

    // Live update download destination path
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_download_inputs_changed(move || {
            if let Some(ui) = weak.upgrade() {
                st.borrow().update_download_dest_path(&ui);
            }
        });
    }

    // Start download with the on-device yt-dlp
    {
        let st = Rc::clone(&state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_start_download(move || {
            let Some(ui) = weak.upgrade() else { return };
            if ui.app().get_download_stage() != 0 {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(
                    "A download is already running. Wait for it to finish.".into(),
                );
                return;
            }
            let platform = tab_to_platform(ui.app().get_active_tab());
            let url = ui.app().get_download_url().to_string();
            if let Err(err) = platform.validate_url(&url) {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
                return;
            }
            let custom_name = match validate_asset_name(&ui.app().get_download_name()) {
                Ok(name) => name,
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                    return;
                }
            };
            if screens::name_taken(&st.borrow().snapshot.assets, &custom_name) {
                // The download would overwrite that file, or fail to be saved in the library.
                let lang = Lang::from_code(ui.app().get_lang().as_str());
                ui.app().set_status_is_error(true);
                ui.app()
                    .set_status_message(tr(lang, "mobile.name_taken").into());
                return;
            }
            let Some((vault_id, folder_path)) = st.borrow().active_target_vault() else {
                ui.app().set_status_is_error(true);
                ui.app()
                    .set_status_message("Crie uma pasta (Vault) antes de baixar.".into());
                return;
            };
            let format = if ui.app().get_download_is_mp3() {
                DownloadFormat::Mp3
            } else {
                DownloadFormat::Mp4
            };
            let category_id = st.borrow().active_target_category();
            st.borrow_mut().download_category_id = category_id;
            let payload = serde_json::json!({
                "platform": platform.as_str(),
                "url": url,
                "custom_name": custom_name,
                "format": format.extension(),
                "vault_id": vault_id,
                "category_id": category_id,
            })
            .to_string();

            ui.app().set_download_stage(1);
            ui.app().set_download_progress(15);
            ui.app().set_download_progress_label(
                "Stage 1/2: Inspecting URL on device (built-in yt-dlp)...".into(),
            );
            ui.app().set_status_is_error(false);
            ui.app().set_status_message(
                "Starting standalone on-device download (yt-dlp + Python + FFmpeg)...".into(),
            );
            let target_dir = vault_media_subdir(Path::new(&folder_path), format.extension());
            let _ = std::fs::create_dir_all(&target_dir);
            let target_dir_str = target_dir.to_string_lossy().to_string();
            if let Err(err) = br.local_download(&payload, &target_dir_str) {
                ui.app().set_download_stage(0);
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
            }
        });
    }

    // Update built-in on-device yt-dlp zipapp from GitHub Releases
    {
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_update_ytdlp(move || {
            let Some(ui) = weak.upgrade() else { return };
            ui.app().set_status_is_error(false);
            ui.app()
                .set_status_message("Updating built-in yt-dlp from GitHub Releases...".into());
            if let Err(err) = br.update_ytdlp() {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
            }
        });
    }

    screens::wire(window, &user, &state, bridge);

    // Back key
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_back(move || {
            if let Some(ui) = weak.upgrade() {
                if !ui.app().get_modal_kind().is_empty() {
                    ui.app().set_modal_kind("".into());
                } else if ui.app().get_target_open() {
                    ui.app().set_target_open(false);
                } else if ui.app().get_active_tab() == SETTINGS_TAB {
                    ui.app().invoke_select_tab(ui.app().get_return_tab());
                } else if !st.borrow_mut().leave_source(&ui) {
                    if ui.app().get_active_tab() != 0 {
                        st.borrow_mut().reset_media_preview_context(&ui);
                        ui.app().set_active_tab(0);
                    } else {
                        let _ = ui.hide();
                    }
                }
            }
        });
    }

    // Manage Playlists (Folders) & Categories Modal Callbacks
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_open_manage_modal(move |tab| {
            let Some(ui) = weak.upgrade() else { return };
            let mut ctrl = st.borrow_mut();
            let src_vid = if ctrl.selected_vault_id > 0 {
                ctrl.selected_vault_id
            } else {
                ctrl.snapshot.vaults.first().map_or(0, |v| v.id)
            };
            let dst_vid = ctrl
                .snapshot
                .vaults
                .iter()
                .find(|v| v.id != src_vid)
                .map_or(0, |v| v.id);
            let src_cid = if ctrl.selected_category_id > 0 {
                ctrl.selected_category_id
            } else {
                ctrl.snapshot.categories.first().map_or(0, |c| c.id)
            };
            let dst_cid = ctrl
                .snapshot
                .categories
                .iter()
                .find(|c| c.id != src_cid)
                .map_or(0, |c| c.id);
            ctrl.manage_src_vault_id = src_vid;
            ctrl.manage_dst_vault_id = dst_vid;
            ctrl.manage_src_cat_id = src_cid;
            ctrl.manage_dst_cat_id = dst_cid;
            if let Some(v) = ctrl.snapshot.vaults.iter().find(|v| v.id == src_vid) {
                let leaf = v.name.rsplit('/').next().unwrap_or(&v.name);
                ui.app().set_manage_vault_name(leaf.into());
            }
            if let Some(c) = ctrl.snapshot.categories.iter().find(|c| c.id == src_cid) {
                ui.app().set_manage_cat_name(c.name.clone().into());
            }
            ui.app().set_manage_tab(tab);
            ui.app().set_modal_kind("manage-library".into());
            ctrl.sync_window(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_cycle_src_vault(move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut ctrl = st.borrow_mut();
            if ctrl.snapshot.vaults.is_empty() {
                return;
            }
            let pos = ctrl
                .snapshot
                .vaults
                .iter()
                .position(|v| v.id == ctrl.manage_src_vault_id)
                .unwrap_or(0);
            let next = &ctrl.snapshot.vaults[(pos + 1) % ctrl.snapshot.vaults.len()];
            let next_id = next.id;
            let leaf = next
                .name
                .rsplit('/')
                .next()
                .unwrap_or(&next.name)
                .to_string();
            ctrl.manage_src_vault_id = next_id;
            if ctrl.manage_dst_vault_id == next_id {
                ctrl.manage_dst_vault_id = ctrl
                    .snapshot
                    .vaults
                    .iter()
                    .find(|v| v.id != next_id)
                    .map_or(0, |v| v.id);
            }
            ui.app().set_manage_vault_name(leaf.into());
            ctrl.sync_window(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_cycle_dst_vault(move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut ctrl = st.borrow_mut();
            let others: Vec<i64> = ctrl
                .snapshot
                .vaults
                .iter()
                .filter(|v| v.id != ctrl.manage_src_vault_id)
                .map(|v| v.id)
                .collect();
            if others.is_empty() {
                return;
            }
            let pos = others
                .iter()
                .position(|&id| id == ctrl.manage_dst_vault_id)
                .unwrap_or(0);
            ctrl.manage_dst_vault_id = others[(pos + 1) % others.len()];
            ctrl.sync_window(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_rename_vault(move |new_name| {
            let Some(ui) = weak.upgrade() else { return };
            let (vid, desc) = {
                let ctrl = st.borrow();
                let d = ctrl
                    .snapshot
                    .vaults
                    .iter()
                    .find(|v| v.id == ctrl.manage_src_vault_id)
                    .map(|v| v.description.clone())
                    .unwrap_or_default();
                (ctrl.manage_src_vault_id, d)
            };
            let result = st
                .borrow()
                .backend
                .update_vault(vid, new_name.as_str(), &desc);
            match result {
                Ok(()) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app()
                        .set_status_message("Playlist renamed cleanly.".into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_move_vault_items(move || {
            let Some(ui) = weak.upgrade() else { return };
            let (src, dst) = {
                let ctrl = st.borrow();
                (ctrl.manage_src_vault_id, ctrl.manage_dst_vault_id)
            };
            let result = st.borrow().backend.move_all_assets_between_vaults(src, dst);
            match result {
                Ok(n) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_message(
                        format!("Moved {n} item(s) to destination playlist.").into(),
                    );
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_delete_vault(move |transfer_first| {
            let Some(ui) = weak.upgrade() else { return };
            if !ui.app().get_session_delete_enabled() {
                return;
            }
            let (src, dst) = {
                let ctrl = st.borrow();
                (
                    ctrl.manage_src_vault_id,
                    if transfer_first && ctrl.manage_dst_vault_id > 0 {
                        Some(ctrl.manage_dst_vault_id)
                    } else {
                        None
                    },
                )
            };
            let result = st.borrow().backend.delete_vault_with_transfer(src, dst);
            match result {
                Ok(moved) => {
                    let mut ctrl = st.borrow_mut();
                    if ctrl.selected_vault_id == src {
                        ctrl.selected_vault_id = dst.unwrap_or(0);
                    }
                    ctrl.reload();
                    ctrl.sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_message(
                        if moved > 0 {
                            format!("Moved {moved} item(s) and deleted playlist.")
                        } else {
                            "Playlist deleted.".into()
                        }
                        .into(),
                    );
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_pick_playlist_cover(move |vid| {
            let Some(ui) = weak.upgrade() else { return };
            let target_id = if vid > 0 {
                i64::from(vid)
            } else {
                st.borrow().manage_src_vault_id
            };
            if target_id <= 0 {
                return;
            }
            if let Err(err) = br.pick_image(target_id) {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_compress_library_media(move || {
            let Some(ui) = weak.upgrade() else { return };
            let target_vid = {
                let id = st.borrow().selected_vault_id;
                (id > 0).then_some(id)
            };
            let result = st.borrow().backend.compress_uncompressed_assets(target_vid);
            match result {
                Ok(s) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(s.failed_count > 0);
                    ui.app().set_status_message(compression_message(&s).into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_clear_playlist_cover(move |vid| {
            let Some(ui) = weak.upgrade() else { return };
            let target_id = if vid > 0 {
                i64::from(vid)
            } else {
                st.borrow().manage_src_vault_id
            };
            if target_id <= 0 {
                return;
            }
            let result = st.borrow().backend.clear_vault_cover(target_id);
            match result {
                Ok(()) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app()
                        .set_status_message("Playlist cover reverted to default.".into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_cycle_src_cat(move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut ctrl = st.borrow_mut();
            if ctrl.snapshot.categories.is_empty() {
                return;
            }
            let pos = ctrl
                .snapshot
                .categories
                .iter()
                .position(|c| c.id == ctrl.manage_src_cat_id)
                .unwrap_or(0);
            let next = &ctrl.snapshot.categories[(pos + 1) % ctrl.snapshot.categories.len()];
            let next_id = next.id;
            let next_name = next.name.clone();
            ctrl.manage_src_cat_id = next_id;
            if ctrl.manage_dst_cat_id == next_id {
                ctrl.manage_dst_cat_id = ctrl
                    .snapshot
                    .categories
                    .iter()
                    .find(|c| c.id != next_id)
                    .map_or(0, |c| c.id);
            }
            ui.app().set_manage_cat_name(next_name.into());
            ctrl.sync_window(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_cycle_dst_cat(move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut ctrl = st.borrow_mut();
            let others: Vec<i64> = ctrl
                .snapshot
                .categories
                .iter()
                .filter(|c| c.id != ctrl.manage_src_cat_id)
                .map(|c| c.id)
                .collect();
            if others.is_empty() {
                return;
            }
            let pos = others
                .iter()
                .position(|&id| id == ctrl.manage_dst_cat_id)
                .unwrap_or(0);
            ctrl.manage_dst_cat_id = others[(pos + 1) % others.len()];
            ctrl.sync_window(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_rename_cat(move |new_name| {
            let Some(ui) = weak.upgrade() else { return };
            let cid = st.borrow().manage_src_cat_id;
            let result = st.borrow().backend.update_category(cid, new_name.as_str());
            match result {
                Ok(saved) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app()
                        .set_status_message(format!("Category renamed to '{saved}'.").into());
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_move_cat_items(move || {
            let Some(ui) = weak.upgrade() else { return };
            let (src, dst) = {
                let ctrl = st.borrow();
                (
                    ctrl.manage_src_cat_id,
                    if ctrl.manage_dst_cat_id > 0 {
                        Some(ctrl.manage_dst_cat_id)
                    } else {
                        None
                    },
                )
            };
            let result = st
                .borrow()
                .backend
                .move_all_assets_between_categories(src, dst);
            match result {
                Ok(n) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_message(
                        format!("Moved {n} item(s) to destination category.").into(),
                    );
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_manage_delete_cat(move |transfer_first| {
            let Some(ui) = weak.upgrade() else { return };
            if !ui.app().get_session_delete_enabled() {
                return;
            }
            let (src, dst) = {
                let ctrl = st.borrow();
                (
                    ctrl.manage_src_cat_id,
                    if transfer_first && ctrl.manage_dst_cat_id > 0 {
                        Some(ctrl.manage_dst_cat_id)
                    } else {
                        None
                    },
                )
            };
            let result = st.borrow().backend.delete_category(src, dst);
            match result {
                Ok(moved) => {
                    let mut ctrl = st.borrow_mut();
                    if ctrl.selected_category_id == src {
                        ctrl.selected_category_id = dst.unwrap_or(0);
                    }
                    ctrl.reload();
                    ctrl.sync_window(&ui);
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_message(
                        if moved > 0 {
                            format!("Moved {moved} item(s) and deleted category.")
                        } else {
                            "Category deleted.".into()
                        }
                        .into(),
                    );
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }

    // Inactivity auto-logout watchdog timer (checks every 15s)
    let idle_logout = slint::Timer::default();
    {
        let br = Rc::clone(bridge);
        let weak = window.as_weak();
        idle_logout.start(
            slint::TimerMode::Repeated,
            Duration::from_secs(15),
            move || {
                let Some(ui) = weak.upgrade() else { return };
                if !auth::enabled() || !ui.app().get_logged_in() {
                    return;
                }
                let mins = u64::try_from(ui.app().get_auto_logout_mins().max(0)).unwrap_or(0);
                if mins == 0 {
                    return;
                }
                if is_working(&ui) {
                    last_activity.set(Instant::now());
                    return;
                }
                if last_activity.get().elapsed() >= Duration::from_secs(mins * 60) {
                    ui.app().set_logged_in(false);
                    ui.app().set_auth_mode("login".into());
                    ui.app().set_current_user("".into());
                    ui.app().set_session_delete_enabled(false);
                    ui.app().set_modal_kind("".into());
                    if let Err(err) = br.player_command("stop", "") {
                        ui.app().set_login_error(err.into());
                    }
                }
            },
        );
    }

    let reports = reports::wire(window, &state.borrow().backend, bridge);
    WiredWindow {
        state,
        _idle_logout: idle_logout,
        _reports: reports,
    }
}

/// Private copy to delete once another source replaces `previous`. Library files are never copies,
/// and a running job still reads its input.
#[cfg(any(test, target_os = "android"))]
fn replaced_copy(previous: Option<&PickedVideo>, busy: bool) -> Option<PathBuf> {
    previous
        .filter(|source| source.vault_id.is_none() && !busy)
        .map(|source| PathBuf::from(&source.path))
}

/// Private copy of a file chosen in the system picker, as Java probed it.
#[cfg(target_os = "android")]
pub(crate) struct PickedFile {
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) duration_secs: f64,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) size_bytes: u64,
}

/// Called by Android JNI when user selects a local video from the phone's gallery.
#[cfg(target_os = "android")]
pub(crate) fn handle_video_picked(
    ctrl_rc: &Rc<RefCell<UiController>>,
    ui: &DoClipWindow,
    purpose: &str,
    file: PickedFile,
) {
    let PickedFile {
        path,
        name,
        duration_secs,
        width,
        height,
        size_bytes,
    } = file;
    if duration_secs > 0.0
        && let Err(err) = validate_duration(duration_secs)
    {
        let _ = std::fs::remove_file(&path);
        ui.app().set_status_is_error(true);
        ui.app().set_status_message(err.into());
        return;
    }

    match purpose {
        "edit" | "split60" => {
            let title = Path::new(&name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("video")
                .to_string();
            let copy = PathBuf::from(&path);
            let source = PickedVideo {
                path,
                title,
                duration_secs,
                size_bytes,
                vault_id: None,
            };
            let tab = if purpose == "edit" { 6 } else { 7 };
            let mut ctrl = ctrl_rc.borrow_mut();
            let replaced = if purpose == "edit" {
                replaced_copy(ctrl.edit_source.as_ref(), ui.app().get_edit_busy())
            } else {
                replaced_copy(ctrl.split_source.as_ref(), ui.app().get_split_busy())
            };
            let unused = match ctrl.load_source(ui, tab, source) {
                Ok(()) => replaced,
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                    Some(copy)
                }
            };
            if let Some(file) = unused {
                let _ = std::fs::remove_file(file);
            }
            ctrl.sync_window(ui);
        }
        _ => {
            // Import directly into active Vault
            let (vault_id, folder_path, category_id) = {
                let ctrl = ctrl_rc.borrow();
                let Some((vid, dir)) = ctrl.active_target_vault() else {
                    let _ = std::fs::remove_file(&path);
                    return;
                };
                (vid, dir, ctrl.active_target_category())
            };
            let ext = if name.to_ascii_lowercase().ends_with(".mp3") {
                "mp3"
            } else {
                "mp4"
            };
            let media_dir = vault_media_subdir(Path::new(&folder_path), ext);
            let _ = std::fs::create_dir_all(&media_dir);
            let dest = unique_output_path(&media_dir, &sanitize_filename(&name, "video"), ext);
            let stem = dest
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("video")
                .to_string();
            // A rename, not a copy: this runs on the event loop and a 2 h file would freeze it.
            let final_path = if std::fs::rename(&path, &dest).is_ok() {
                dest
            } else {
                PathBuf::from(&path)
            };
            let rec = NewAssetRecord {
                vault_id,
                category_id,
                title: stem.clone(),
                file_name: format!("{stem}.{ext}"),
                file_path: final_path.to_string_lossy().to_string(),
                format: ext.into(),
                platform: MediaPlatform::Local.as_str().into(),
                source_url: String::new(),
                duration_secs,
                width,
                height,
                size_bytes,
                thumbnail_path: String::new(),
            };
            let created = ctrl_rc.borrow().backend.create_asset(&rec);
            if let Err(err) = created {
                let _ = std::fs::remove_file(&final_path);
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
                return;
            }
            ctrl_rc.borrow_mut().reload();
            ctrl_rc.borrow().sync_window(ui);
            ui.app().set_status_is_error(false);
            ui.app()
                .set_status_message(format!("Vídeo '{name}' importado para o Vault!").into());
        }
    }
}

/// Called by Android JNI when a trim, a split or a download completes.
pub(crate) fn handle_media_job_finished(
    ctrl_rc: &Rc<RefCell<UiController>>,
    ui: &DoClipWindow,
    kind: &str,
    json_payload: &str,
) {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(json_payload) else {
        return;
    };
    match kind {
        "edit" | "edit_failed" => ui.app().set_edit_busy(false),
        "split60" | "split60_failed" => ui.app().set_split_busy(false),
        _ => {}
    }
    let destination = ctrl_rc.borrow().job_destination(kind, &val);
    let Some((vault_id, category_id)) = destination else {
        return;
    };

    match kind {
        "edit" => {
            let file_path = val["file_path"].as_str().unwrap_or("").to_string();
            let file_name = val["file_name"]
                .as_str()
                .unwrap_or("editado.mp4")
                .to_string();
            let duration_secs = val["duration_secs"].as_f64().unwrap_or(0.0);
            let size_bytes = val["size_bytes"].as_u64().unwrap_or(0);
            let output = file_path.clone();
            let rec = NewAssetRecord {
                vault_id,
                category_id,
                title: file_name.trim_end_matches(".mp4").to_string(),
                file_name,
                file_path,
                format: "mp4".into(),
                platform: MediaPlatform::Edited.as_str().into(),
                source_url: String::new(),
                duration_secs,
                width: 0,
                height: 0,
                size_bytes,
                thumbnail_path: String::new(),
            };
            let created = ctrl_rc.borrow().backend.create_asset(&rec);
            if let Err(err) = created {
                let _ = std::fs::remove_file(&output);
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
                return;
            }
            ctrl_rc.borrow_mut().reload();
            let ctrl = ctrl_rc.borrow();
            if let Some(source) = &ctrl.edit_source {
                ui.app().set_edit_output_name(
                    screens::free_asset_name(&ctrl.snapshot.assets, &source.title).into(),
                );
            }
            ctrl.sync_window(ui);
            ui.app().set_status_is_error(false);
            ui.app()
                .set_status_message("Corte salvo no Vault! Toque em Assistir na aba Vault.".into());
        }
        "split60" => {
            let clips = val["clips"].as_array().cloned().unwrap_or_default();
            let mut count = 0_usize;
            let mut failure = None;
            for clip in clips {
                let rec = NewAssetRecord {
                    vault_id,
                    category_id,
                    title: clip["title"].as_str().unwrap_or("parte").to_string(),
                    file_name: clip["file_name"]
                        .as_str()
                        .unwrap_or("parte.mp4")
                        .to_string(),
                    file_path: clip["file_path"].as_str().unwrap_or("").to_string(),
                    format: "mp4".into(),
                    platform: MediaPlatform::Split60.as_str().into(),
                    source_url: String::new(),
                    duration_secs: clip["duration_secs"].as_f64().unwrap_or(0.0),
                    width: 0,
                    height: 0,
                    size_bytes: clip["size_bytes"].as_u64().unwrap_or(0),
                    thumbnail_path: String::new(),
                };
                let result = ctrl_rc.borrow().backend.create_asset(&rec);
                match result {
                    Ok(_) => count += 1,
                    Err(err) => failure = Some(err),
                }
            }
            ctrl_rc.borrow_mut().reload();
            ctrl_rc.borrow().sync_window(ui);
            ui.app().set_status_is_error(failure.is_some());
            ui.app().set_status_message(
                failure
                    .unwrap_or_else(|| format!("{count} partes de 60s salvas no Vault!"))
                    .into(),
            );
        }
        "download" => {
            let rec = NewAssetRecord {
                vault_id,
                category_id,
                title: val["title"].as_str().unwrap_or("download").to_string(),
                file_name: val["file_name"].as_str().unwrap_or("meme.mp4").to_string(),
                file_path: val["local_file_path"].as_str().unwrap_or("").to_string(),
                format: val["format"].as_str().unwrap_or("mp4").to_string(),
                platform: val["platform"].as_str().unwrap_or("youtube").to_string(),
                source_url: val["source_url"].as_str().unwrap_or("").to_string(),
                duration_secs: val["duration_secs"].as_f64().unwrap_or(0.0),
                width: val["width"]
                    .as_u64()
                    .and_then(|v| u32::try_from(v).ok())
                    .unwrap_or(0),
                height: val["height"]
                    .as_u64()
                    .and_then(|v| u32::try_from(v).ok())
                    .unwrap_or(0),
                size_bytes: val["local_size_bytes"].as_u64().unwrap_or(0),
                thumbnail_path: String::new(),
            };
            let created = ctrl_rc.borrow().backend.create_asset(&rec);
            if let Err(err) = created {
                // The name may have been taken meanwhile by an item that lives at this very path.
                let in_library = ctrl_rc
                    .borrow()
                    .snapshot
                    .assets
                    .iter()
                    .any(|a| a.file_path == rec.file_path);
                if !in_library {
                    let _ = std::fs::remove_file(&rec.file_path);
                }
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
                return;
            }
            ctrl_rc.borrow_mut().reload();
            ctrl_rc.borrow().sync_window(ui);
            ui.app().set_download_url("".into());
            ui.app().set_download_name("".into());
            ui.app().set_status_is_error(false);
            ui.app()
                .set_status_message("Download salvo no Vault do celular!".into());
        }
        _ => {}
    }
}

/// Called by Android JNI when a playlist cover image is picked from the gallery.
#[cfg(target_os = "android")]
pub(crate) fn handle_image_picked(
    ctrl_rc: &Rc<RefCell<UiController>>,
    ui: &DoClipWindow,
    vault_id: i64,
    picked_path: &str,
) {
    let src = Path::new(picked_path);
    let res = ctrl_rc
        .borrow()
        .backend
        .set_vault_cover_from_file(vault_id, src);
    let _ = std::fs::remove_file(src);
    match res {
        Ok((vault, info)) => {
            ctrl_rc.borrow_mut().reload();
            ctrl_rc.borrow().sync_window(ui);
            ui.app().set_status_is_error(false);
            ui.app().set_status_message(
                format!(
                    "Cover updated for '{}' ({}×{} .{}).",
                    vault.name,
                    info.width,
                    info.height,
                    info.format.extension()
                )
                .into(),
            );
        }
        Err(err) => {
            ui.app().set_status_is_error(true);
            ui.app().set_status_message(err.into());
        }
    }
}

/// Called by Android JNI when a background GitHub `/releases/latest` check returns JSON.
#[cfg(target_os = "android")]
pub(crate) fn handle_github_release_json(ui: &DoClipWindow, json_body: &str) {
    if !ui.app().get_auto_upgrade() {
        ui.app().set_remote_update_available(false);
        return;
    }
    if let Ok(Some(info)) =
        crate::domain::parse_github_latest_release(json_body, env!("CARGO_PKG_VERSION"), &[".apk"])
    {
        let url = if info.download_url.is_empty() {
            info.html_url
        } else {
            info.download_url
        };
        ui.app().set_remote_update_available(true);
        ui.app().set_remote_update_version(info.version.into());
        ui.app().set_remote_update_url(url.into());
    } else {
        ui.app().set_remote_update_available(false);
    }
}

/// Called by Android JNI when the native player's volume changes.
#[cfg(target_os = "android")]
pub(crate) fn handle_volume_changed(
    ctrl_rc: &Rc<RefCell<UiController>>,
    ui: &DoClipWindow,
    volume_pct: i32,
) {
    if let Err(err) = ctrl_rc.borrow().backend.save_volume(volume_pct) {
        ui.app().set_status_is_error(true);
        ui.app().set_status_message(err.into());
    }
}

/// Called by Android JNI when a URL is shared into DoClip via Android Share sheet.
#[cfg(target_os = "android")]
pub(crate) fn handle_shared_link(ui: &DoClipWindow, url: &str) {
    if let Some(platform) = MediaPlatform::detect_from_url(url) {
        ui.app().set_active_tab(platform_to_tab(platform));
        ui.app().set_download_url(url.into());
        ui.app().set_status_is_error(false);
        ui.app().set_status_message(
            format!(
                "Link do {} recebido! Toque em Baixar.",
                platform.display_name()
            )
            .into(),
        );
    }
}

/// Renders an offline QR code boolean matrix into a crisp black-on-white `slint::Image`.
fn build_slint_qr_image(width: usize, modules: &[bool]) -> Option<slint::Image> {
    if width == 0 || modules.len() != width * width {
        return None;
    }
    let quiet = 4usize;
    let scale = 4usize;
    let total_mods = width + quiet * 2;
    let px_dim = u32::try_from(total_mods * scale).ok()?;
    let mut pixel_buf = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(px_dim, px_dim);
    let pixels = pixel_buf.make_mut_slice();
    pixels.fill(slint::Rgb8Pixel::new(255, 255, 255));
    for my in 0..width {
        for mx in 0..width {
            if modules[my * width + mx] {
                let x0 = (mx + quiet) * scale;
                let y0 = (my + quiet) * scale;
                for dy in 0..scale {
                    for dx in 0..scale {
                        let idx = (y0 + dy) * (px_dim as usize) + (x0 + dx);
                        pixels[idx] = slint::Rgb8Pixel::new(0, 0, 0);
                    }
                }
            }
        }
    }
    Some(slint::Image::from_rgb8(pixel_buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_idle_private_copy_is_deleted_when_replaced() {
        let source = |vault_id| PickedVideo {
            path: "uploads/pick_1.mp4".into(),
            title: "clip".into(),
            duration_secs: 90.0,
            size_bytes: 1,
            vault_id,
        };
        let copy = Some(PathBuf::from("uploads/pick_1.mp4"));
        assert_eq!(replaced_copy(Some(&source(None)), false), copy);
        assert_eq!(replaced_copy(Some(&source(None)), true), None);
        assert_eq!(replaced_copy(Some(&source(Some(3))), false), None);
        assert_eq!(replaced_copy(None, false), None);
    }
}
