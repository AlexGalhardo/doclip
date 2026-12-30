use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use laravel::Application;
use laravel::testing::MakesConsoleRequests as _;
use slint::{ComponentHandle as _, ModelRc, SharedString, VecModel, Weak};

pub mod display;
mod learn;
mod reports;
pub mod screens;
pub mod text;

use crate::auth;
use crate::changelog;
use crate::convert::{
    self, AudioChannels, AudioConvertRequest, AudioOutputFormat, GifDither, LoudnessMode,
    VideoAudioCodec, VideoCodec, VideoCompressPreset, VideoConvertRequest, VideoOutputFormat,
    VideoToGifRequest,
};
use crate::design;
#[cfg(target_os = "android")]
use crate::domain::validate_duration;
use crate::domain::{
    AccentColor, AppPrefs, CreatedAccount, DEFAULT_VOLUME_PCT, DownloadFormat, HistoryEntry,
    MediaAsset, MediaPlatform, SPLIT_CHUNK_SECS, SubtitleFormat, SubtitleTrack, VaultSnapshot,
    VideoQualityOption, format_duration, hex_color, normalize_auto_logout_mins, plan_60s_splits,
    sanitize_filename, split_part_stem, validate_asset_name, vault_media_subdir,
};
use crate::i18n::{Lang, tr};
use crate::licenses;
#[cfg(target_os = "android")]
use crate::media::unique_output_path;
use crate::media::{CompressionBatchSummary, MediaTools};
use crate::store::{self, NewAssetRecord, VaultDeleteMode};
use crate::telemetry;
use crate::transcribe::{self, ModelStore, TranscribeRequest, TranscriptFormat};
use crate::{
    AccentOption, AssetItemData, CategoryItemData, ChangelogItemData, DoClipWindow,
    HistoryItemData, LicenseItemData, SplitPartData, VaultItemData, WhisperModelItemData,
};
use display::{category_title, size_label, total_size_label};

const DOWNLOAD_TAB: i32 = 1;
const SETTINGS_TAB: i32 = 8;
const HISTORY_TAB: i32 = 9;
const CHANGELOG_TAB: i32 = 10;
const LEARN_TAB: i32 = 11;
const CONVERT_TAB: i32 = 12;
const TRANSCRIBE_TAB: i32 = 13;
const LICENSES_TAB: i32 = 14;
const REPORT_BUG_TAB: i32 = 15;
/// Shown where there is nothing to choose from.
const NONE: &str = "—";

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
    fn cancel_active_download(&self) -> Result<(), String> {
        Ok(())
    }
    fn probe_remote_url(&self, _url: &str, _cookies_file: &str) -> Result<(), String> {
        Ok(())
    }
    fn update_ytdlp(&self) -> Result<(), String>;
    fn check_pending_share(&self) {}
    fn query_safe_insets(&self) {}
    fn copy_to_clipboard(&self, _text: &str) -> Result<(), String> {
        Ok(())
    }
    fn check_github_release(&self) {}
    /// Colors of the screen under the status and navigation bars; `light` asks for dark icons.
    fn set_system_bars(&self, _status: &str, _navigation: &str, _light: bool) {}
    fn open_url(&self, _url: &str) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(not(target_os = "android"))]
static PREVIEW_WINDOW: std::sync::Mutex<Option<Weak<DoClipWindow>>> = std::sync::Mutex::new(None);

#[cfg(not(target_os = "android"))]
thread_local! {
    static PREVIEW_CONTROLLER: RefCell<Option<Rc<RefCell<UiController>>>> = const { RefCell::new(None) };
}

/// Host preview stub when running `cargo run` on Windows/Linux.
pub struct PreviewBridge;

impl PlatformBridge for PreviewBridge {
    fn configure(&self, window: Weak<DoClipWindow>) {
        #[cfg(not(target_os = "android"))]
        if let Ok(mut guard) = PREVIEW_WINDOW.lock() {
            *guard = Some(window);
        }
        #[cfg(target_os = "android")]
        let _ = window;
    }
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
    fn probe_remote_url(&self, url: &str, cookies_file: &str) -> Result<(), String> {
        #[cfg(not(target_os = "android"))]
        {
            let url_owned = url.to_string();
            let cookies_owned = cookies_file.to_string();
            std::thread::spawn(move || {
                let tools =
                    crate::media::discover_tools_with_cookies("", "", "", "", &cookies_owned);
                let result = crate::media::probe_remote_url(&tools, &url_owned);
                let (kind, payload) = match result {
                    Ok(probe) => (
                        "probe",
                        serde_json::json!({
                            "url": url_owned,
                            "title": probe.title,
                            "duration_secs": probe.duration_secs,
                            "width": probe.width,
                            "height": probe.height,
                            "available_qualities": probe.available_qualities,
                            "subtitles": probe.subtitles,
                        })
                        .to_string(),
                    ),
                    Err(err) => (
                        "probe_failed",
                        serde_json::json!({
                            "url": url_owned,
                            "error": err,
                        })
                        .to_string(),
                    ),
                };
                if let Some(win) = PREVIEW_WINDOW.lock().ok().and_then(|g| g.clone()) {
                    let _ = win.upgrade_in_event_loop(move |ui| {
                        PREVIEW_CONTROLLER.with(|cell| {
                            if let Some(ctrl) = cell.borrow().as_ref() {
                                handle_media_job_finished(ctrl, &ui, kind, &payload);
                            }
                        });
                    });
                }
            });
            Ok(())
        }
        #[cfg(target_os = "android")]
        {
            let _ = (url, cookies_file);
            Ok(())
        }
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

    /// Persists the Repeat choice of the players.
    pub fn save_repeat(&self, repeat: bool) -> Result<(), String> {
        self.update_prefs(|prefs| prefs.repeat = repeat).map(|_| ())
    }

    /// Saved volume, Repeat choice and localized labels handed to the native player.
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
            "repeat": prefs.repeat,
            "repeatLabel": tr(lang, "ui.player.repeat"),
            "play": tr(lang, "btn.play"),
            "pause": tr(lang, "btn.pause"),
            "replay": tr(lang, "player.replay"),
            "close": tr(lang, "btn.close"),
            "seek": tr(lang, "mobile.seek"),
            "volumeLabel": tr(lang, "player.volume"),
            "mute": tr(lang, "player.mute"),
            "unmute": tr(lang, "player.unmute"),
            "fullscreen": tr(lang, "player.fullscreen"),
            "exitFullscreen": tr(lang, "player.exit_fullscreen"),
            "minimize": tr(lang, "mobile.minimize"),
            "stop": tr(lang, "mobile.stop_playback"),
            "expand": tr(lang, "mobile.expand_player"),
            "nowPlaying": tr(lang, "mobile.now_playing"),
            "speed": tr(lang, "mobile.speed"),
            "decimal": if matches!(lang, Lang::Pt | Lang::Es) { "," } else { "." },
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
            let Some(fmt) = DownloadFormat::parse(&asset.format) else {
                summary.skipped_already_compressed += 1;
                continue;
            };
            if fmt.is_lossless() {
                summary.skipped_already_compressed += 1;
                continue;
            }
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
    /// Category of the running download, which may not be the selected one when it ends.
    download_category_id: Option<i64>,
    /// Playlist and category picked on the Download screen; 0 follows the Library.
    download_vault_pick: i64,
    download_category_pick: i64,
    download_cancel: Arc<AtomicBool>,
    download_format: DownloadFormat,
    download_max_height: Option<u32>,
    download_subtitle_lang: Option<String>,
    download_subtitle_auto: bool,
    download_subtitle_format: SubtitleFormat,
    download_subtitles_only: bool,
    probed_url: String,
    probed_duration_secs: f64,
    probed_height: u32,
    probed_qualities: Vec<VideoQualityOption>,
    probed_subtitles: Vec<SubtitleTrack>,
    format_filter: String,
    history_filter: String,
    search: String,
    edit_source: Option<PickedVideo>,
    split_source: Option<PickedVideo>,
    nav_history: Vec<i32>,
    media: screens::MediaState,
    bridge: Rc<dyn PlatformBridge>,
}

impl UiController {
    fn whisper_data_dir(&self) -> PathBuf {
        self.backend
            .db_path
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.backend.vault_root.clone())
    }

    fn sync_whisper_models(&self, ui: &DoClipWindow) {
        let store = ModelStore::in_data_dir(&self.whisper_data_dir());
        let models: Vec<WhisperModelItemData> = store
            .list_models()
            .into_iter()
            .map(|m| WhisperModelItemData {
                id: m.id.into(),
                label: m.label.into(),
                note: m.note.into(),
                installed: m.installed,
            })
            .collect();
        ui.app()
            .set_whisper_models(ModelRc::new(VecModel::from(models)));
    }

    fn sync_media_tool_clips(&self, ui: &DoClipWindow) {
        let cur_conv = i64::from(ui.app().get_convert_clip_id());
        let conv_asset = self
            .snapshot
            .assets
            .iter()
            .find(|a| a.id == cur_conv)
            .or_else(|| self.snapshot.assets.first());
        match conv_asset {
            Some(a) => {
                ui.app()
                    .set_convert_clip_id(i32::try_from(a.id).unwrap_or(0));
                ui.app()
                    .set_convert_clip_label(format!("{} ({})", a.title, a.format).into());
            }
            None => {
                ui.app().set_convert_clip_id(0);
                ui.app().set_convert_clip_label("".into());
            }
        }

        let cur_tr = i64::from(ui.app().get_transcribe_clip_id());
        let tr_asset = self
            .snapshot
            .assets
            .iter()
            .find(|a| a.id == cur_tr)
            .or_else(|| self.snapshot.assets.first());
        match tr_asset {
            Some(a) => {
                ui.app()
                    .set_transcribe_clip_id(i32::try_from(a.id).unwrap_or(0));
                ui.app()
                    .set_transcribe_clip_label(format!("{} ({})", a.title, a.format).into());
            }
            None => {
                ui.app().set_transcribe_clip_id(0);
                ui.app().set_transcribe_clip_label("".into());
            }
        }
    }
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

    /// Where the next download goes: the playlist picked for it, else the one of the Library.
    fn download_vault(&self) -> Option<(i64, String)> {
        self.snapshot
            .vaults
            .iter()
            .find(|v| v.id == self.download_vault_pick)
            .map(|v| (v.id, v.folder_path.clone()))
            .or_else(|| self.active_target_vault())
    }

    fn download_category(&self) -> Option<i64> {
        self.snapshot
            .categories
            .iter()
            .find(|c| c.id == self.download_category_pick)
            .map(|c| c.id)
            .or_else(|| self.active_target_category())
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

    /// A clip as the lists and the actions sheet show it. `with_poster` asks for its picture.
    fn asset_item(&self, a: &MediaAsset, lang: Lang, with_poster: bool) -> AssetItemData {
        let is_video = a.is_video();
        let file_exists = Path::new(&a.file_path).is_file();
        let (has_thumb, thumb) = if with_poster && file_exists {
            self.thumbnail(&a.file_path)
        } else {
            (false, slint::Image::default())
        };
        let size = size_label(a.size_bytes, lang);
        let mut details = Vec::new();
        let short_side = a.width.min(a.height);
        if short_side > 0 {
            details.push(format!("{short_side}p"));
        }
        details.push(a.created_at.clone());
        if a.compressed {
            details.push(tr(lang, "lbl.compressed").to_string());
        }
        let subtitles_label = if file_exists {
            let subs = crate::media::list_clip_subtitles(Path::new(&a.file_path));
            subs.iter()
                .map(|s| format!("{} ({})", s.lang, s.format.extension().to_ascii_uppercase()))
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            String::new()
        };
        AssetItemData {
            id: i32::try_from(a.id).unwrap_or(0),
            title: a.title.clone().into(),
            category_name: category_title(&a.category_name).into(),
            duration_label: format_duration(a.duration_secs).into(),
            is_video,
            has_thumb,
            thumb,
            category_id: a
                .category_id
                .and_then(|id| i32::try_from(id).ok())
                .unwrap_or(0),
            category_color: css_color(&a.category_color),
            can_split: is_video
                && screens::is_muxer_supported_path(&a.file_path)
                && a.duration_secs > SPLIT_CHUNK_SECS,
            source_url: a.source_url.clone().into(),
            row_line: format!("{} · {size}", a.vault_name).into(),
            details: details.join(" · ").into(),
            subtitles_label: subtitles_label.into(),
        }
    }

    fn format_quality_chip(opt: &VideoQualityOption, duration_secs: f64, lang: Lang) -> String {
        match crate::domain::estimate_video_quality_bytes(duration_secs, opt) {
            Some(bytes) if bytes > 0 => format!("{} · ~{}", opt.label, size_label(bytes, lang)),
            _ => opt.label.clone(),
        }
    }

    fn sync_download_size_preview(&self, ui: &DoClipWindow) {
        let lang = current_lang(ui);
        if self.download_subtitles_only && self.download_subtitle_lang.is_some() {
            ui.app().set_dl_size_preview("".into());
            return;
        }
        let est = crate::domain::estimate_download_size_bytes(
            self.probed_duration_secs,
            &self.probed_qualities,
            self.download_format,
            self.download_max_height,
            self.probed_height,
        );
        let Some(bytes) = est else {
            ui.app().set_dl_size_preview("".into());
            return;
        };
        let formatted = size_label(bytes, lang);
        let fmt_upper = self.download_format.extension().to_ascii_uppercase();
        let text = if self.download_format.is_video() {
            let q = self
                .download_max_height
                .map(|h| format!("{h}p"))
                .or_else(|| self.probed_qualities.first().map(|o| o.label.clone()))
                .unwrap_or_else(|| tr(lang, "ui.dl.quality_auto").to_string());
            let spec = format!("{fmt_upper} · {q}");
            tr(lang, "ui.dl.size_preview")
                .replace("{size}", &formatted)
                .replace("{spec}", &spec)
        } else {
            tr(lang, "ui.dl.size_preview_audio")
                .replace("{size}", &formatted)
                .replace("{format}", &fmt_upper)
        };
        ui.app().set_dl_size_preview(text.into());
    }

    fn format_subtitle_chip(track: &SubtitleTrack) -> String {
        if track.label.eq_ignore_ascii_case(&track.lang) {
            track.lang.clone()
        } else {
            format!("{} [{}]", track.label, track.lang)
        }
    }

    fn clear_download_probe(&mut self, ui: &DoClipWindow) {
        self.probed_url.clear();
        self.probed_duration_secs = 0.0;
        self.probed_height = 0;
        self.probed_qualities.clear();
        self.probed_subtitles.clear();
        self.download_max_height = None;
        self.download_subtitle_lang = None;
        self.download_subtitle_auto = false;
        self.download_subtitles_only = false;
        ui.app().set_dl_probing(false);
        ui.app()
            .set_dl_qualities(ModelRc::new(VecModel::<SharedString>::default()));
        ui.app().set_dl_quality("".into());
        ui.app().set_dl_size_preview("".into());
        ui.app()
            .set_dl_subtitles(ModelRc::new(VecModel::<SharedString>::default()));
        ui.app().set_dl_subtitle("".into());
        ui.app().set_dl_subtitles_only(false);
    }

    fn sync_download_probe_ui(&self, ui: &DoClipWindow) {
        let lang = current_lang(ui);
        if self.probed_qualities.is_empty() {
            ui.app()
                .set_dl_qualities(ModelRc::new(VecModel::<SharedString>::default()));
            ui.app().set_dl_quality("".into());
        } else {
            let auto_base = tr(lang, "ui.dl.quality_auto").to_string();
            let auto_label = self
                .probed_qualities
                .first()
                .and_then(|top| {
                    crate::domain::estimate_video_quality_bytes(self.probed_duration_secs, top)
                })
                .map_or_else(
                    || auto_base.clone(),
                    |bytes| format!("{auto_base} · ~{}", size_label(bytes, lang)),
                );
            let mut items: Vec<SharedString> = Vec::with_capacity(self.probed_qualities.len() + 1);
            items.push(auto_label.as_str().into());
            let mut selected = auto_label;
            for opt in &self.probed_qualities {
                let chip = Self::format_quality_chip(opt, self.probed_duration_secs, lang);
                if self.download_max_height == Some(opt.height) {
                    selected.clone_from(&chip);
                }
                items.push(chip.into());
            }
            ui.app()
                .set_dl_qualities(ModelRc::new(VecModel::from(items)));
            ui.app().set_dl_quality(selected.into());
        }
        self.sync_download_size_preview(ui);

        if self.probed_subtitles.is_empty() {
            ui.app()
                .set_dl_subtitles(ModelRc::new(VecModel::<SharedString>::default()));
            ui.app().set_dl_subtitle("".into());
            ui.app().set_dl_subtitles_only(false);
        } else {
            let none_label = tr(lang, "ui.dl.subtitles_none").to_string();
            let mut items: Vec<SharedString> = Vec::with_capacity(self.probed_subtitles.len() + 1);
            items.push(none_label.as_str().into());
            let mut selected = none_label;
            for track in &self.probed_subtitles {
                let chip = Self::format_subtitle_chip(track);
                if self.download_subtitle_lang.as_deref() == Some(track.lang.as_str()) {
                    selected.clone_from(&chip);
                }
                items.push(chip.into());
            }
            ui.app()
                .set_dl_subtitles(ModelRc::new(VecModel::from(items)));
            ui.app().set_dl_subtitle(selected.into());
            ui.app().set_dl_subtitles_only(
                self.download_subtitles_only && self.download_subtitle_lang.is_some(),
            );
        }
    }

    fn trigger_download_probe(&mut self, ui: &DoClipWindow) {
        if ui.app().get_download_stage() != 0 {
            return;
        }
        let url = ui.app().get_download_url().trim().to_string();
        if MediaPlatform::detect_from_url(&url).is_none() {
            if !self.probed_url.is_empty() {
                self.clear_download_probe(ui);
            }
            return;
        }
        if url == self.probed_url {
            return;
        }
        self.clear_download_probe(ui);
        self.probed_url = url.clone();
        ui.app().set_dl_probing(true);
        let cookies_file = self
            .backend
            .load_prefs()
            .map(|p| p.yt_dlp_cookies_file)
            .unwrap_or_default();
        if self.bridge.probe_remote_url(&url, &cookies_file).is_err() {
            ui.app().set_dl_probing(false);
        }
    }

    fn reset_media_preview_context(&mut self, ui: &DoClipWindow) {
        if !ui.app().get_edit_busy() {
            self.clear_edit_source(ui);
        }
        if !ui.app().get_split_busy() {
            self.clear_split_source(ui);
        }
        self.reset_picker(ui);
        // A failed download keeps its link, so it can be tried again.
        if ui.app().get_download_stage() == 0 && ui.app().get_download_error_title().is_empty() {
            ui.app().set_download_url("".into());
            ui.app().set_download_name("".into());
            ui.app().set_download_site("".into());
            ui.app().set_download_progress(0);
            ui.app().set_dl_cancelling(false);
            self.clear_download_probe(ui);
        }
    }

    fn sync_window(&self, ui: &DoClipWindow) {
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
        let clips = |count: usize| {
            if count == 1 {
                tr(lang, "mobile.clip_count_one").to_string()
            } else {
                tr(lang, "mobile.clip_count").replace("{}", &count.to_string())
            }
        };
        let mut vault_items = vec![VaultItemData {
            id: 0,
            name: tr(lang, "vault.all_folders").into(),
            count_label: clips(self.snapshot.assets.len()).into(),
            size_label: total_size_label(self.snapshot.total_size_bytes, lang).into(),
            selected: self.selected_vault_id == 0,
            has_cover: false,
            cover_image: slint::Image::default(),
        }];
        for group in crate::domain::group_vaults(&self.snapshot.vaults) {
            let v = group.parent;
            let (has_cover, cover_image) = load_cover(&v.cover_image_path);
            let total_clips = group.total_assets;
            vault_items.push(VaultItemData {
                id: i32::try_from(v.id).unwrap_or(0),
                name: v.name.clone().into(),
                count_label: clips(total_clips).into(),
                size_label: total_size_label(v.size_bytes, lang).into(),
                selected: self.selected_vault_id == v.id,
                has_cover,
                cover_image,
            });
            for child in group.children {
                let (child_cover, child_image) = load_cover(&child.cover_image_path);
                vault_items.push(VaultItemData {
                    id: i32::try_from(child.id).unwrap_or(0),
                    name: child.name.clone().into(),
                    count_label: clips(child.asset_count).into(),
                    size_label: total_size_label(child.size_bytes, lang).into(),
                    selected: self.selected_vault_id == child.id,
                    has_cover: child_cover,
                    cover_image: child_image,
                });
            }
        }
        ui.app()
            .set_vaults(ModelRc::new(VecModel::from(vault_items)));

        let mut cat_items = vec![CategoryItemData {
            id: 0,
            name: tr(lang, "mobile.all_categories").into(),
            selected: self.selected_category_id == 0,
        }];
        for c in &self.snapshot.categories {
            cat_items.push(CategoryItemData {
                id: i32::try_from(c.id).unwrap_or(0),
                name: category_title(&c.name).into(),
                selected: self.selected_category_id == c.id,
            });
        }
        ui.app()
            .set_categories(ModelRc::new(VecModel::from(cat_items)));

        let active_tab = ui.app().get_active_tab();
        let q = self.search.trim().to_lowercase();
        let vault_scope = (self.selected_vault_id > 0)
            .then(|| crate::domain::vault_scope_ids(&self.snapshot.vaults, self.selected_vault_id));
        let asset_items: Vec<AssetItemData> = self
            .snapshot
            .assets
            .iter()
            .filter(|a| {
                if let Some(scope) = &vault_scope
                    && !scope.contains(&a.vault_id)
                {
                    return false;
                }
                if self.selected_category_id > 0 && a.category_id != Some(self.selected_category_id)
                {
                    return false;
                }
                match self.format_filter.as_str() {
                    "all" | "" => {}
                    "mp4" | "video" => {
                        if !a.is_video() {
                            return false;
                        }
                    }
                    "mp3" | "audio" => {
                        if !a.is_audio() {
                            return false;
                        }
                    }
                    other => {
                        if !a.format.eq_ignore_ascii_case(other) {
                            return false;
                        }
                    }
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
            .map(|a| {
                let visible = active_tab == 0 && a.is_video();
                self.asset_item(a, lang, visible)
            })
            .collect();
        ui.app()
            .set_assets(ModelRc::new(VecModel::from(asset_items)));

        ui.app()
            .set_selected_vault_id(i32::try_from(self.selected_vault_id).unwrap_or(0));
        ui.app()
            .set_selected_category_id(i32::try_from(self.selected_category_id).unwrap_or(0));
        let selected_vault = self
            .snapshot
            .vaults
            .iter()
            .find(|v| self.selected_vault_id > 0 && v.id == self.selected_vault_id);
        let (count, bytes) = selected_vault.map_or(
            (self.snapshot.assets.len(), self.snapshot.total_size_bytes),
            |v| {
                let total_count = self
                    .snapshot
                    .vaults
                    .iter()
                    .filter(|item| {
                        vault_scope
                            .as_ref()
                            .is_some_and(|scope| scope.contains(&item.id))
                    })
                    .map(|item| item.asset_count)
                    .sum();
                (total_count, v.size_bytes)
            },
        );
        ui.app().set_library_summary(
            format!("{} · {}", clips(count), total_size_label(bytes, lang)).into(),
        );
        ui.app().set_selected_has_cover(
            selected_vault.is_some_and(|v| load_cover(&v.cover_image_path).0),
        );
        let uncompressed = self
            .snapshot
            .assets
            .iter()
            .filter(|a| {
                vault_scope
                    .as_ref()
                    .is_none_or(|scope| scope.contains(&a.vault_id))
            })
            .filter(|a| !a.compressed)
            .count();
        ui.app()
            .set_library_uncompressed_count(i32::try_from(uncompressed).unwrap_or(0));
        let compress_label = if uncompressed == 0 {
            tr(lang, "mobile.compress_done").to_string()
        } else {
            tr(lang, "mobile.compress").replace("{}", &uncompressed.to_string())
        };
        ui.app().set_library_compress_label(compress_label.into());

        // Highlighted only once the user played it.
        let playing = self
            .library_active_asset_id
            .filter(|id| self.snapshot.assets.iter().any(|a| a.id == *id));
        ui.app()
            .set_library_active_id(playing.and_then(|id| i32::try_from(id).ok()).unwrap_or(0));

        self.sync_media_tool_clips(ui);
        if active_tab == TRANSCRIBE_TAB {
            self.sync_whisper_models(ui);
        }

        let src_v_label = self
            .snapshot
            .vaults
            .iter()
            .find(|v| v.id == self.manage_src_vault_id)
            .map(|v| format!("{} ({})", v.name, v.asset_count))
            .unwrap_or_else(|| NONE.into());
        let dst_v_label = self
            .snapshot
            .vaults
            .iter()
            .find(|v| v.id == self.manage_dst_vault_id)
            .map(|v| format!("{} ({})", v.name, v.asset_count))
            .unwrap_or_else(|| NONE.into());
        let src_c_label = self
            .snapshot
            .categories
            .iter()
            .find(|c| c.id == self.manage_src_cat_id)
            .map(|c| category_title(&c.name))
            .unwrap_or_else(|| NONE.into());
        let dst_c_label = self
            .snapshot
            .categories
            .iter()
            .find(|c| c.id == self.manage_dst_cat_id)
            .map(|c| category_title(&c.name))
            .unwrap_or_else(|| NONE.into());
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
        let category_name = |id: i64| {
            self.snapshot
                .categories
                .iter()
                .find(|c| c.id == id)
                .map(|c| category_title(&c.name))
        };
        let cat_filter_label = category_name(self.selected_category_id)
            .unwrap_or_else(|| tr(lang, "mobile.all_categories").into());
        ui.app()
            .set_vault_category_filter_label(cat_filter_label.into());

        let vault_id = self.download_vault().map_or(0, |(id, _)| id);
        let vault_label = self
            .snapshot
            .vaults
            .iter()
            .find(|v| v.id == vault_id)
            .map_or_else(|| NONE.to_string(), |v| v.name.clone());
        ui.app()
            .set_download_vault_id(i32::try_from(vault_id).unwrap_or(0));
        ui.app().set_download_vault_label(vault_label.into());
        let category_id = self.download_category().unwrap_or(0);
        ui.app()
            .set_download_category_id(i32::try_from(category_id).unwrap_or(0));
        ui.app().set_download_category_label(
            category_name(category_id)
                .unwrap_or_else(|| NONE.into())
                .into(),
        );
        set_download_site(ui);
        self.sync_download_probe_ui(ui);

        let recent: Vec<AssetItemData> = if active_tab == DOWNLOAD_TAB {
            self.snapshot
                .assets
                .iter()
                .filter(|a| {
                    a.platform
                        .parse::<MediaPlatform>()
                        .is_ok_and(MediaPlatform::is_remote)
                })
                .take(8)
                .map(|a| self.asset_item(a, lang, a.is_video()))
                .collect()
        } else {
            Vec::new()
        };
        ui.app()
            .set_download_recent_assets(ModelRc::new(VecModel::from(recent)));

        let history_visible = active_tab == HISTORY_TAB;
        let today = chrono::Local::now().date_naive();
        let mut previous_day = String::new();
        let hist_items: Vec<HistoryItemData> = self
            .history
            .iter()
            .filter(|h| matches_history_filter(&h.action, &self.history_filter))
            .map(|h| {
                let mut row = self.history_card(h, lang, history_visible);
                let day = display::day_heading(&h.created_at, today, lang);
                if day != previous_day {
                    previous_day.clone_from(&day);
                    row.day = day.into();
                }
                row
            })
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

fn current_lang(ui: &DoClipWindow) -> Lang {
    Lang::from_code(ui.app().get_lang().as_str())
}

/// Shows a translated success message; `value` fills the `{}` of the text.
fn notify(ui: &DoClipWindow, key: &str, value: &str) {
    ui.app().set_status_is_error(false);
    ui.app()
        .set_status_message(tr(current_lang(ui), key).replace("{}", value).into());
}

fn show_error(ui: &DoClipWindow, message: impl Into<SharedString>) {
    ui.app().set_status_is_error(true);
    ui.app().set_status_message(message.into());
}

/// An error whose text is in the language of the app.
fn refuse(ui: &DoClipWindow, key: &str) {
    show_error(ui, tr(current_lang(ui), key));
}

/// A success about one clip: the message gets a button that plays it.
fn notify_clip(ui: &DoClipWindow, message: String, clip_id: i64) {
    ui.app().set_status_is_error(false);
    ui.app()
        .set_status_clip(i32::try_from(clip_id).unwrap_or(0));
    ui.app().set_status_clip_message(message.as_str().into());
    ui.app().set_status_message(message.into());
}

/// Says on the Download screen what went wrong, and in the message bar when another tab is open.
fn show_download_error(ui: &DoClipWindow, title: &str, detail: &str, retry: bool) {
    ui.app().set_download_error_title(title.into());
    ui.app().set_download_error_text(detail.into());
    ui.app().set_download_retry(retry);
    if ui.app().get_active_tab() != DOWNLOAD_TAB {
        show_error(ui, title);
    }
}

fn clear_download_error(ui: &DoClipWindow) {
    ui.app().set_download_error_title("".into());
    ui.app().set_download_error_text("".into());
    ui.app().set_download_retry(false);
}

/// The site the typed link belongs to, empty when it is none of the five.
fn set_download_site(ui: &DoClipWindow) {
    let site = MediaPlatform::detect_from_url(&ui.app().get_download_url())
        .map_or("", MediaPlatform::display_name);
    ui.app().set_download_site(site.into());
}

/// A message from the Java side, translated. A failed download is shown where it was started.
pub(crate) fn handle_status_message(ui: &DoClipWindow, raw: &str, is_error: bool) {
    let lang = current_lang(ui);
    if crate::media::is_download_cancelled_error(raw) {
        ui.app().set_download_stage(0);
        ui.app().set_download_progress(0);
        ui.app().set_dl_cancelling(false);
        clear_download_error(ui);
        ui.app().set_status_is_error(false);
        ui.app()
            .set_status_message(tr(lang, "ui.dl.cancelled").into());
        return;
    }
    let (key, message) = display::java_message(raw, lang);
    if key == "mobile.download_failed" {
        ui.app().set_download_stage(0);
        ui.app().set_download_progress(0);
        ui.app().set_dl_cancelling(false);
        let raw_detail = raw.split_once('|').map_or("", |(_, detail)| detail);
        let detail = if raw_detail.starts_with('@') {
            display::java_message(raw_detail, lang).1
        } else {
            raw_detail.to_string()
        };
        show_download_error(ui, &message, &detail, true);
        return;
    }
    ui.app().set_status_is_error(is_error);
    ui.app().set_status_message(message.into());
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
pub fn compression_message(summary: &CompressionBatchSummary, lang: Lang) -> String {
    if summary.compressed_count == 0 && summary.failed_count == 0 {
        return tr(lang, "mobile.compress_none").into();
    }
    let done = tr(lang, "mobile.compress_summary")
        .replace("{done}", &summary.compressed_count.to_string())
        .replace("{saved}", &size_label(summary.saved_bytes, lang))
        .replace("{skipped}", &summary.skipped_already_compressed.to_string());
    if summary.failed_count == 0 {
        done
    } else {
        let failed =
            tr(lang, "mobile.compress_failed").replace("{}", &summary.failed_count.to_string());
        format!("{failed} {done}")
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

/// `#rrggbb` of a category; transparent when it is not one.
fn css_color(css: &str) -> slint::Color {
    css.strip_prefix('#')
        .filter(|hex| hex.len() == 6)
        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
        .map_or_else(slint::Color::default, |rgb| {
            slint::Color::from_argb_encoded(0xff00_0000 | rgb)
        })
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
    ui.app().set_text(text::ui_text(lang));
    ui.app().set_report_text(reports::text(lang));
    ui.app().set_learn(learn::content(lang));
    let releases = build_changelog_items(changelog::all_releases(), lang);
    ui.app()
        .set_changelog_items(ModelRc::new(VecModel::from(releases)));
}

fn build_changelog_items(
    releases: Vec<changelog::ChangelogRelease>,
    lang: Lang,
) -> Vec<ChangelogItemData> {
    releases
        .into_iter()
        .map(|rel| {
            let mut lines = Vec::new();
            for sec in rel.sections {
                let heading = match sec.heading.trim().to_ascii_lowercase().as_str() {
                    "added" => tr(lang, "ui.changelog.added"),
                    "changed" => tr(lang, "ui.changelog.changed"),
                    "fixed" => tr(lang, "ui.changelog.fixed"),
                    "removed" => tr(lang, "ui.changelog.removed"),
                    "security" => tr(lang, "ui.changelog.security"),
                    _ => sec.heading.as_str(),
                };
                if !lines.is_empty() {
                    lines.push(String::new());
                }
                lines.push(heading.to_string());
                for item in sec.items {
                    lines.push(format!("• {item}"));
                }
            }
            let current = rel.version == crate::VERSION;
            ChangelogItemData {
                version: rel.version.into(),
                date: rel.date.into(),
                body: lines.join("\n").into(),
                current,
            }
        })
        .collect()
}

/// Sends the system the colors of the screen under its bars.
fn apply_system_bars(ui: &DoClipWindow, bridge: &dyn PlatformBridge) {
    let dark = ui.app().get_dark_mode();
    let palette = if dark { design::DARK } else { design::LIGHT };
    // Under the navigation bar there is the tab bar once signed in.
    let bottom = if ui.app().get_logged_in() {
        palette.side
    } else {
        palette.bg
    };
    bridge.set_system_bars(&hex_color(palette.bg), &hex_color(bottom), !dark);
}

/// Text follows the font size of the phone, from its normal size up to 130%.
pub(crate) fn apply_font_scale(ui: &DoClipWindow, percent: i32) {
    let percent = u16::try_from(percent.clamp(100, 130)).unwrap_or(100);
    ui.app().set_font_scale(f32::from(percent) / 100.0);
}

/// Text of the first rule a new username or password breaks.
fn broken_account_rule(username: &str, password: &str) -> Option<&'static str> {
    if auth::validate_username(username).is_err() {
        return Some("mobile.username_hint");
    }
    let checks = auth::evaluate_password_strength(password);
    [
        (checks.min_len, "mobile.rule_length"),
        (checks.has_upper, "mobile.rule_upper"),
        (checks.has_lower, "mobile.rule_lower"),
        (checks.has_digit, "mobile.rule_digit"),
        (checks.has_special, "mobile.rule_special"),
    ]
    .into_iter()
    .find_map(|(met, key)| (!met).then_some(key))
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
    _probe_debounce: Rc<slint::Timer>,
}

impl WiredWindow {
    /// Saves the output of a native job, as `onMediaJobFinished` does on Android.
    pub fn finish_media_job(&self, ui: &DoClipWindow, kind: &str, json_payload: &str) {
        handle_media_job_finished(&self.state, ui, kind, json_payload);
    }

    /// The same handling that the font size of the phone gets through JNI.
    pub fn font_scale_from_java(&self, ui: &DoClipWindow, percent: i32) {
        apply_font_scale(ui, percent);
    }

    /// The same handling that the Repeat button of a native player gets through JNI.
    pub fn repeat_from_java(&self, ui: &DoClipWindow, repeat: bool) {
        handle_repeat_changed(&self.state, ui, repeat);
    }

    /// The same handling that the status messages of Java get through JNI.
    pub fn status_from_java(&self, ui: &DoClipWindow, message: &str, is_error: bool) {
        handle_status_message(ui, message, is_error);
    }
}

/// Fills the window from the library and connects its callbacks, without showing it.
pub fn wire(
    window: &DoClipWindow,
    backend: MobileBackend,
    bridge: &Rc<dyn PlatformBridge>,
) -> WiredWindow {
    // Install Slint Kit form validation and field services so KitTextField
    // `commit-requested` (Enter key) and clear/edit actions work on every screen.
    slint_kit::install(window);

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
    window.app().set_auto_upgrade(prefs.auto_upgrade);
    window.app().set_player_repeat(prefs.repeat);
    let initial_auto_logout = normalize_auto_logout_mins(prefs.auto_logout_mins);
    window
        .app()
        .set_auto_logout_mins(i32::try_from(initial_auto_logout).unwrap_or(30));
    window.app().set_session_delete_enabled(false);
    window
        .app()
        .set_copyleft_notice(licenses::COPYLEFT_NOTICE.into());
    let license_items: Vec<LicenseItemData> = licenses::all_licenses()
        .iter()
        .map(|entry| LicenseItemData {
            name: entry.name.into(),
            spdx: entry.spdx.into(),
            purpose: entry.purpose.into(),
            url: entry.url.into(),
        })
        .collect();
    window
        .app()
        .set_license_items(ModelRc::new(VecModel::from(license_items)));

    // A read that fails is not a first run: it opens sign-in.
    let is_first_setup = backend.list_users().is_ok_and(|users| users.is_empty());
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
        window
            .app()
            .set_current_user(crate::domain::AuthSession::direct_access().username.into());
        window.app().set_accounts_enabled(false);
    }

    {
        let br = Rc::clone(bridge);
        let weak = window.as_weak();
        window.app().on_system_bars_changed(move || {
            if let Some(ui) = weak.upgrade() {
                apply_system_bars(&ui, br.as_ref());
            }
        });
    }
    apply_system_bars(window, bridge.as_ref());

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
        download_vault_pick: 0,
        download_category_pick: 0,
        download_cancel: Arc::new(AtomicBool::new(false)),
        download_format: DownloadFormat::Mp4,
        download_max_height: None,
        download_subtitle_lang: None,
        download_subtitle_auto: false,
        download_subtitle_format: SubtitleFormat::Srt,
        download_subtitles_only: false,
        probed_url: String::new(),
        probed_duration_secs: 0.0,
        probed_height: 0,
        probed_qualities: Vec::new(),
        probed_subtitles: Vec::new(),
        format_filter: "all".into(),
        history_filter: "all".into(),
        search: String::new(),
        edit_source: None,
        split_source: None,
        nav_history: Vec::new(),
        media: screens::MediaState::default(),
        bridge: Rc::clone(bridge),
    }));
    state.borrow().sync_whisper_models(window);
    state.borrow().sync_window(window);

    // Register global JNI event hooks via Slint callbacks or shared Rc
    #[cfg(target_os = "android")]
    crate::android::register_controller(Rc::clone(&state));
    #[cfg(not(target_os = "android"))]
    PREVIEW_CONTROLLER.with(|cell| {
        *cell.borrow_mut() = Some(Rc::clone(&state));
    });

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
                    ui.app().set_logged_in(true);
                    ui.app().set_current_user(session.username.into());
                    ui.app().set_totp_enabled(false);
                    ui.app().set_login_error("".into());
                    ui.app().set_login_password("".into());
                    st.borrow().sync_window(&ui);
                }
            } else {
                ui.app()
                    .set_login_error(tr(current_lang(&ui), "mobile.wrong_login").into());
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
                    .set_login_error(tr(current_lang(&ui), "auth.2fa_invalid").into());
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
                refuse(&ui, "mobile.sign_in_first");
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
                notify(&ui, "mobile.key_copied", "");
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
                    notify(&ui, "mobile.two_step_enabled", "");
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
                    notify(&ui, "mobile.two_step_disabled", "");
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
            ui.app().set_status_is_warning(false);
            notify(&ui, "mobile.language_set", lang.label());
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
            let key = if next {
                "mobile.delete_now_on"
            } else {
                "mobile.delete_now_off"
            };
            notify(&ui, key, "");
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
            let key = if next {
                "mobile.upgrade_on"
            } else {
                "mobile.upgrade_off"
            };
            notify(&ui, key, "");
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
            if let Some(key) = broken_account_rule(&user, &pass) {
                ui.app().set_login_error(tr(current_lang(&ui), key).into());
                return;
            }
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
            let header = tr(current_lang(&ui), "mobile.codes_header").replace("{}", &uname);
            let _ = br.copy_to_clipboard(&format!("{header}\n{}", codes.join("\n")));
            notify(&ui, "mobile.codes_copied", "");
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
            if let Some(key) = broken_account_rule(&user, &new_pw) {
                ui.app().set_login_error(tr(current_lang(&ui), key).into());
                return;
            }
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
            notify(&ui, "mobile.auto_logout_set", label);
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
                    let mut ctrl = st.borrow_mut();
                    ctrl.reset_media_preview_context(&ui);
                    ctrl.nav_history.push(prev_tab);
                    if ctrl.nav_history.len() > 50 {
                        ctrl.nav_history.remove(0);
                    }
                    ui.app().set_can_go_back(!ctrl.nav_history.is_empty());
                }
                ui.app().set_active_tab(tab);
                ui.app().set_status_message("".into());
                if matches!(tab, HISTORY_TAB | CONVERT_TAB | TRANSCRIBE_TAB) {
                    st.borrow_mut().reload();
                } else if tab == CHANGELOG_TAB {
                    let weak_cl = weak.window.clone();
                    let lang = Lang::from_code(&ui.app().get_lang());
                    std::thread::spawn(move || {
                        if let Ok(live) = changelog::fetch_github_releases()
                            && !live.is_empty()
                        {
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(ui) = weak_cl.upgrade() {
                                    let items = build_changelog_items(live, lang);
                                    ui.app()
                                        .set_changelog_items(ModelRc::new(VecModel::from(items)));
                                }
                            });
                        }
                    });
                }
                let _ = (LICENSES_TAB, REPORT_BUG_TAB);
                st.borrow().sync_window(&ui);
            }
        });
    }
    // Generic open URL & copy text callbacks
    {
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_open_url(move |url| {
            let Some(ui) = weak.upgrade() else { return };
            if let Err(err) = br.open_url(&url) {
                show_error(&ui, err);
            }
        });
    }
    {
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_copy_text(move |content| {
            let Some(ui) = weak.upgrade() else { return };
            let lang = current_lang(&ui);
            match br.copy_to_clipboard(&content) {
                Ok(()) => {
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_is_warning(false);
                    ui.app()
                        .set_status_message(tr(lang, "transcribe.copied").into());
                }
                Err(err) => show_error(&ui, err),
            }
        });
    }
    // Convert screen callbacks
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_cycle_convert_clip(move || {
            let Some(ui) = weak.upgrade() else { return };
            let ctrl = st.borrow();
            let assets = &ctrl.snapshot.assets;
            if assets.is_empty() {
                return;
            }
            let cur = i64::from(ui.app().get_convert_clip_id());
            let next_idx = assets
                .iter()
                .position(|a| a.id == cur)
                .map_or(0, |i| (i + 1) % assets.len());
            if let Some(a) = assets.get(next_idx) {
                ui.app()
                    .set_convert_clip_id(i32::try_from(a.id).unwrap_or(0));
                ui.app()
                    .set_convert_clip_label(format!("{} ({})", a.title, a.format).into());
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_start_convert(move || {
            let Some(ui) = weak.upgrade() else { return };
            if ui.app().get_convert_busy() {
                return;
            }
            let ctrl = st.borrow();
            let clip_id = i64::from(ui.app().get_convert_clip_id());
            let Some(asset) = ctrl
                .snapshot
                .assets
                .iter()
                .find(|a| a.id == clip_id)
                .cloned()
            else {
                return;
            };
            let prefs = ctrl.backend.load_prefs().unwrap_or_default();
            let tools = crate::media::discover_tools(
                &prefs.yt_dlp_path,
                &prefs.ffmpeg_path,
                &prefs.ffprobe_path,
            );
            let mode = ui.app().get_convert_mode().to_string();
            let v_fmt = ui.app().get_convert_video_format().to_string();
            let a_fmt = ui.app().get_convert_audio_format().to_string();
            let loud = ui.app().get_convert_loudness().to_string();
            let preset = ui.app().get_convert_preset().to_string();
            let out_dir = ctrl.backend.vault_root.join("converted");
            let input = PathBuf::from(&asset.file_path);
            let stem = input
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("converted")
                .to_owned();
            let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();

            ui.app().set_convert_busy(true);
            ui.app().set_convert_result("".into());
            let weak_win = weak.window.clone();
            let lang = current_lang(&ui);
            std::thread::spawn(move || {
                let res = match mode.as_str() {
                    "audio" => {
                        let format = AudioOutputFormat::parse(&a_fmt).unwrap_or_default();
                        let loudness = match loud.as_str() {
                            "off" => LoudnessMode::Off,
                            "single_pass" => LoudnessMode::SinglePass,
                            _ => LoudnessMode::TwoPass,
                        };
                        let output = out_dir.join(format!("{stem}_{stamp}.{}", format.extension()));
                        convert::convert_audio(
                            &tools,
                            &AudioConvertRequest {
                                input,
                                output,
                                format,
                                bitrate_kbps: None,
                                sample_rate: None,
                                channels: AudioChannels::Original,
                                loudness,
                            },
                        )
                    }
                    "gif" => {
                        let output = out_dir.join(format!("{stem}_{stamp}.gif"));
                        convert::convert_video_to_gif_advanced(
                            &tools,
                            &VideoToGifRequest {
                                input,
                                output,
                                start_secs: 0.0,
                                duration_secs: 6.0,
                                fps: 15,
                                width: 480,
                                dither: GifDither::Sierra24a,
                            },
                        )
                    }
                    "compress" => {
                        let p = VideoCompressPreset::parse(&preset).unwrap_or_default();
                        let output = out_dir.join(format!("{stem}_compressed_{stamp}.mp4"));
                        convert::compress_video_preset(&tools, &input, &output, p)
                    }
                    _ => {
                        let format = VideoOutputFormat::parse(&v_fmt).unwrap_or_default();
                        let (video_codec, audio_codec) = if format == VideoOutputFormat::Webm {
                            (VideoCodec::Vp9, VideoAudioCodec::Opus)
                        } else {
                            (VideoCodec::H264, VideoAudioCodec::Aac)
                        };
                        let output = out_dir.join(format!("{stem}_{stamp}.{}", format.extension()));
                        convert::convert_video(
                            &tools,
                            &VideoConvertRequest {
                                input,
                                output,
                                format,
                                video_codec,
                                audio_codec,
                                crf: None,
                                max_height: None,
                                fps: None,
                                audio_bitrate_kbps: None,
                            },
                        )
                    }
                }
                .map_err(|err| err.to_string());

                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak_win.upgrade() {
                        ui.app().set_convert_busy(false);
                        match res {
                            Ok(out) => {
                                let name = out
                                    .output_path
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("output")
                                    .to_owned();
                                let msg = tr(lang, "convert.done")
                                    .replace("{name}", &name)
                                    .replace("{size}", &size_label(out.output_bytes, lang));
                                ui.app().set_convert_result(msg.clone().into());
                                ui.app().set_status_is_error(false);
                                ui.app().set_status_message(msg.into());
                            }
                            Err(err) => show_error(&ui, err),
                        }
                    }
                });
            });
        });
    }
    // Transcribe screen callbacks
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_cycle_transcribe_clip(move || {
            let Some(ui) = weak.upgrade() else { return };
            let ctrl = st.borrow();
            let assets = &ctrl.snapshot.assets;
            if assets.is_empty() {
                return;
            }
            let cur = i64::from(ui.app().get_transcribe_clip_id());
            let next_idx = assets
                .iter()
                .position(|a| a.id == cur)
                .map_or(0, |i| (i + 1) % assets.len());
            if let Some(a) = assets.get(next_idx) {
                ui.app()
                    .set_transcribe_clip_id(i32::try_from(a.id).unwrap_or(0));
                ui.app()
                    .set_transcribe_clip_label(format!("{} ({})", a.title, a.format).into());
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_download_whisper_model(move |model_id| {
            let Some(ui) = weak.upgrade() else { return };
            let dir = st.borrow().whisper_data_dir();
            let id = model_id.to_string();
            let lang = current_lang(&ui);
            let weak_win = weak.window.clone();
            ui.app().set_status_is_error(false);
            ui.app()
                .set_status_message(tr(lang, "transcribe.downloading").into());
            std::thread::spawn(move || {
                let store = ModelStore::in_data_dir(&dir);
                let res = store.download_model(&id).map_err(|e| e.to_string());
                let updated: Vec<WhisperModelItemData> = store
                    .list_models()
                    .into_iter()
                    .map(|m| WhisperModelItemData {
                        id: m.id.into(),
                        label: m.label.into(),
                        note: m.note.into(),
                        installed: m.installed,
                    })
                    .collect();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak_win.upgrade() {
                        ui.app()
                            .set_whisper_models(ModelRc::new(VecModel::from(updated)));
                        match res {
                            Ok(_) => {
                                ui.app().set_transcribe_model(id.clone().into());
                                ui.app().set_status_is_error(false);
                                ui.app().set_status_message(
                                    tr(lang, "transcribe.model_ready")
                                        .replace("{name}", &id)
                                        .into(),
                                );
                            }
                            Err(err) => show_error(&ui, err),
                        }
                    }
                });
            });
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_start_transcribe(move || {
            let Some(ui) = weak.upgrade() else { return };
            if ui.app().get_transcribe_busy() {
                return;
            }
            let ctrl = st.borrow();
            let clip_id = i64::from(ui.app().get_transcribe_clip_id());
            let Some(asset) = ctrl
                .snapshot
                .assets
                .iter()
                .find(|a| a.id == clip_id)
                .cloned()
            else {
                return;
            };
            let prefs = ctrl.backend.load_prefs().unwrap_or_default();
            let tools = crate::media::discover_tools(
                &prefs.yt_dlp_path,
                &prefs.ffmpeg_path,
                &prefs.ffprobe_path,
            );
            let dir = ctrl.whisper_data_dir();
            let req = TranscribeRequest {
                input: PathBuf::from(&asset.file_path),
                model: ui.app().get_transcribe_model().to_string(),
                language: ui.app().get_transcribe_lang().to_string(),
                attach_subtitle_format: Some(TranscriptFormat::Srt),
            };
            let lang = current_lang(&ui);
            let weak_win = weak.window.clone();
            ui.app().set_transcribe_busy(true);
            std::thread::spawn(move || {
                let store = ModelStore::in_data_dir(&dir);
                let res =
                    transcribe::transcribe_media(&tools, &store, &req).map_err(|e| e.to_string());
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak_win.upgrade() {
                        ui.app().set_transcribe_busy(false);
                        match res {
                            Ok(tr_res) => {
                                let count = tr_res.segments.len();
                                ui.app().set_transcribe_text(tr_res.text.into());
                                ui.app().set_transcribe_srt(tr_res.srt.into());
                                ui.app().set_status_is_error(false);
                                ui.app().set_status_message(
                                    tr(lang, "transcribe.done")
                                        .replace("{n}", &count.to_string())
                                        .into(),
                                );
                            }
                            Err(err) => show_error(&ui, err),
                        }
                    }
                });
            });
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
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_export_history(move |raw_fmt| {
            let Some(ui) = weak.upgrade() else { return };
            let format = match raw_fmt
                .as_str()
                .parse::<crate::history_export::HistoryExportFormat>()
            {
                Ok(fmt) => fmt,
                Err(err) => {
                    show_error(&ui, err);
                    return;
                }
            };
            let ctrl = st.borrow();
            let filtered: Vec<_> = ctrl
                .history
                .iter()
                .filter(|h| matches_history_filter(&h.action, &ctrl.history_filter))
                .cloned()
                .collect();
            let rows = crate::history_export::build_export_rows(&filtered, &ctrl.snapshot.assets);
            let now = chrono::Local::now();
            let exported_at = now.format("%d/%m/%Y %H:%M").to_string();
            let stamp = now.format("%Y%m%d-%H%M%S").to_string();
            let filename = format.default_filename(&stamp);
            let dest = ctrl.backend.vault_root.join(&filename);
            let _ = std::fs::create_dir_all(&ctrl.backend.vault_root);
            let bytes = crate::history_export::export_history_bytes(&rows, format, &exported_at);
            match std::fs::write(&dest, bytes) {
                Ok(()) => {
                    let msg = tr(current_lang(&ui), "ui.history.exported")
                        .replace("{path}", &dest.display().to_string());
                    ui.app().set_status_is_error(false);
                    ui.app().set_status_message(msg.into());
                }
                Err(err) => show_error(&ui, format!("Failed to save history: {err}")),
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window
            .app()
            .on_export_vault_archive(move |vault_id, raw_fmt| {
                let Some(ui) = weak.upgrade() else { return };
                let format = match raw_fmt
                    .as_str()
                    .parse::<crate::archive_export::ArchiveFormat>()
                {
                    Ok(fmt) => fmt,
                    Err(err) => {
                        show_error(&ui, err);
                        return;
                    }
                };
                let ctrl = st.borrow();
                let vid = i64::from(vault_id);
                let vault_name = ctrl
                    .snapshot
                    .vaults
                    .iter()
                    .find(|v| v.id == vid)
                    .map_or_else(|| "playlist".to_string(), |v| v.name.clone());
                let dest = ctrl
                    .backend
                    .vault_root
                    .join(format.default_filename(&vault_name));
                match crate::archive_export::export_vault_archive(
                    vid,
                    &ctrl.snapshot.vaults,
                    &ctrl.snapshot.assets,
                    format,
                    &dest,
                ) {
                    Ok(summary) => {
                        let msg = tr(current_lang(&ui), "ui.lib.exported_archive")
                            .replace("{path}", &summary.archive_path);
                        ui.app().set_status_is_error(false);
                        ui.app().set_status_message(msg.into());
                    }
                    Err(err) => show_error(&ui, err),
                }
            });
    }
    {
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_copy_history_link(move |url| {
            let Some(ui) = weak.upgrade() else { return };
            match br.copy_to_clipboard(url.as_str()) {
                Ok(()) => {
                    notify(&ui, "mobile.link_copied", "");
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
                    .unwrap_or_default();
                notify(&ui, "mobile.showing_playlist", &folder_name);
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
                        notify(&ui, "mobile.playlist_created", &name);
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
                    notify(&ui, "mobile.category_created", &category_title(&upper));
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
                ui.app()
                    .set_status_message(tr(current_lang(&ui), "mobile.delete_off").into());
                return;
            }
            let name = st
                .borrow()
                .snapshot
                .vaults
                .iter()
                .find(|v| v.id == i64::from(vid))
                .map(|v| v.name.clone())
                .unwrap_or_default();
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
                    notify(&ui, "mobile.playlist_deleted", "");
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

    // Category of a clip
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_set_asset_category(move |aid, cid| {
            let Some(ui) = weak.upgrade() else { return };
            let (title, category) = {
                let ctrl = st.borrow();
                let asset = ctrl.snapshot.assets.iter().find(|a| a.id == i64::from(aid));
                let category = ctrl
                    .snapshot
                    .categories
                    .iter()
                    .find(|c| c.id == i64::from(cid));
                let (Some(asset), Some(category)) = (asset, category) else {
                    return;
                };
                (asset.title.clone(), category.clone())
            };
            let result =
                st.borrow()
                    .backend
                    .update_asset(i64::from(aid), &title, Some(category.id));
            match result {
                Ok(()) => {
                    st.borrow_mut().reload();
                    st.borrow().sync_window(&ui);
                    notify(&ui, "mobile.category_set", &category_title(&category.name));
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
                ui.app().set_edit_asset_stem(stem.into());
                ui.app()
                    .set_edit_asset_vault_id(i32::try_from(a.vault_id).unwrap_or(0));
                ui.app().set_modal_kind("edit-asset".into());
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window
            .app()
            .on_save_edit_asset(move |aid, title, stem, vault| {
                let Some(ui) = weak.upgrade() else { return };
                let found = st
                    .borrow()
                    .snapshot
                    .assets
                    .iter()
                    .find(|a| a.id == i64::from(aid))
                    .map(|a| (a.category_id, a.vault_id));
                let Some((cat_id, current_vault)) = found else {
                    return;
                };
                // A different playlist moves the file along with the new name.
                let vault_id = Some(i64::from(vault)).filter(|id| *id > 0);
                let moved_to = st
                    .borrow()
                    .snapshot
                    .vaults
                    .iter()
                    .find(|v| Some(v.id) == vault_id && v.id != current_vault)
                    .map(|v| v.name.clone());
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
                        match &moved_to {
                            Some(name) => notify(&ui, "mobile.moved_to", name),
                            None => notify(&ui, "mobile.clip_saved", ""),
                        }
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
                ui.app()
                    .set_status_message(tr(current_lang(&ui), "mobile.delete_off").into());
                return;
            }
            let title = st
                .borrow()
                .snapshot
                .assets
                .iter()
                .find(|a| a.id == i64::from(aid))
                .map(|a| a.title.clone())
                .unwrap_or_default();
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
                    notify(&ui, "mobile.clip_deleted", "");
                }
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }

    // The download form: the site follows the link, and an old error leaves once it is edited.
    let probe_debounce = Rc::new(slint::Timer::default());
    {
        let st = Rc::clone(&state);
        let timer = Rc::clone(&probe_debounce);
        let weak = user.clone();
        window.app().on_download_inputs_changed(move || {
            if let Some(ui) = weak.upgrade() {
                clear_download_error(&ui);
                set_download_site(&ui);
                let url = ui.app().get_download_url().trim().to_string();
                let url_changed = st.borrow().probed_url != url;
                if url_changed {
                    st.borrow_mut().clear_download_probe(&ui);
                    timer.stop();
                    if MediaPlatform::detect_from_url(&url).is_some()
                        && ui.app().get_download_stage() == 0
                    {
                        let st_t = Rc::clone(&st);
                        let weak_t = weak.clone();
                        timer.start(
                            slint::TimerMode::SingleShot,
                            Duration::from_millis(650),
                            move || {
                                if let Some(ui) = weak_t.upgrade() {
                                    st_t.borrow_mut().trigger_download_probe(&ui);
                                }
                            },
                        );
                    }
                }
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_probe_download_url(move || {
            if let Some(ui) = weak.upgrade() {
                st.borrow_mut().trigger_download_probe(&ui);
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_format(move |fmt| {
            let Some(ui) = weak.upgrade() else { return };
            let parsed = DownloadFormat::parse(&fmt).unwrap_or(DownloadFormat::Mp4);
            st.borrow_mut().download_format = parsed;
            ui.app().set_dl_format(parsed.extension().into());
            ui.app().set_dl_format_is_audio(parsed.is_audio());
            ui.app().set_download_is_mp3(parsed.is_audio());
            st.borrow().sync_download_size_preview(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_quality(move |label| {
            let Some(ui) = weak.upgrade() else { return };
            let lang = current_lang(&ui);
            let label_str = label.as_str();
            let auto_prefix = tr(lang, "ui.dl.quality_auto");
            let chosen = if label_str.is_empty()
                || label_str == auto_prefix
                || label_str.starts_with(auto_prefix)
            {
                None
            } else {
                let ctrl = st.borrow();
                ctrl.probed_qualities
                    .iter()
                    .find(|opt| {
                        UiController::format_quality_chip(opt, ctrl.probed_duration_secs, lang)
                            == label_str
                            || opt.label == label_str
                    })
                    .map(|opt| opt.height)
            };
            st.borrow_mut().download_max_height = chosen;
            ui.app().set_dl_quality(label);
            st.borrow().sync_download_size_preview(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_subtitle(move |label| {
            let Some(ui) = weak.upgrade() else { return };
            let lang = current_lang(&ui);
            let label_str = label.as_str();
            if label_str.is_empty() || label_str == tr(lang, "ui.dl.subtitles_none") {
                let mut ctrl = st.borrow_mut();
                ctrl.download_subtitle_lang = None;
                ctrl.download_subtitle_auto = false;
                ctrl.download_subtitles_only = false;
                ui.app().set_dl_subtitles_only(false);
            } else {
                let found = st
                    .borrow()
                    .probed_subtitles
                    .iter()
                    .find(|t| {
                        UiController::format_subtitle_chip(t) == label_str
                            || t.lang == label_str
                            || t.label == label_str
                    })
                    .cloned();
                let mut ctrl = st.borrow_mut();
                if let Some(track) = found {
                    ctrl.download_subtitle_lang = Some(track.lang);
                    ctrl.download_subtitle_auto = track.auto_generated;
                } else {
                    ctrl.download_subtitle_lang = None;
                    ctrl.download_subtitle_auto = false;
                    ctrl.download_subtitles_only = false;
                    ui.app().set_dl_subtitles_only(false);
                }
            }
            ui.app().set_dl_subtitle(label);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_subtitle_format(move |fmt| {
            let Some(ui) = weak.upgrade() else { return };
            let parsed = SubtitleFormat::parse(&fmt).unwrap_or(SubtitleFormat::Srt);
            st.borrow_mut().download_subtitle_format = parsed;
            ui.app().set_dl_subtitle_format(parsed.extension().into());
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_toggle_subtitles_only(move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut ctrl = st.borrow_mut();
            if ctrl.download_subtitle_lang.is_none() {
                ctrl.download_subtitles_only = false;
                ui.app().set_dl_subtitles_only(false);
                return;
            }
            ctrl.download_subtitles_only = !ctrl.download_subtitles_only;
            ui.app().set_dl_subtitles_only(ctrl.download_subtitles_only);
        });
    }
    {
        let st = Rc::clone(&state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_cancel_download(move || {
            let Some(ui) = weak.upgrade() else { return };
            if ui.app().get_download_stage() == 0 || ui.app().get_dl_cancelling() {
                return;
            }
            st.borrow().download_cancel.store(true, Ordering::Relaxed);
            ui.app().set_dl_cancelling(true);
            if let Err(err) = br.cancel_active_download() {
                ui.app().set_dl_cancelling(false);
                show_error(&ui, err);
            }
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_download_vault(move |vid| {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().download_vault_pick = i64::from(vid);
            st.borrow().sync_window(&ui);
        });
    }
    {
        let st = Rc::clone(&state);
        let weak = user.clone();
        window.app().on_select_download_category(move |cid| {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().download_category_pick = i64::from(cid);
            st.borrow().sync_window(&ui);
        });
    }

    // Start download with the on-device yt-dlp
    {
        let st = Rc::clone(&state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_start_download(move || {
            let Some(ui) = weak.upgrade() else { return };
            let lang = current_lang(&ui);
            if ui.app().get_download_stage() != 0 {
                refuse(&ui, "mobile.download_running");
                return;
            }
            clear_download_error(&ui);
            let url = ui.app().get_download_url().trim().to_string();
            set_download_site(&ui);
            let Some(platform) = MediaPlatform::detect_from_url(&url) else {
                let key = if url.is_empty() {
                    "mobile.link_empty"
                } else {
                    "mobile.link_unknown"
                };
                show_download_error(&ui, tr(lang, key), "", false);
                return;
            };
            let Ok(custom_name) = validate_asset_name(&ui.app().get_download_name()) else {
                show_download_error(&ui, tr(lang, "mobile.name_rule"), "", false);
                return;
            };
            let (
                subtitles_only,
                subtitle_lang,
                subtitle_format,
                subtitle_auto,
                max_height,
                cookies_file,
            ) = {
                let ctrl = st.borrow();
                let cookies = ctrl
                    .backend
                    .load_prefs()
                    .map(|p| p.yt_dlp_cookies_file)
                    .unwrap_or_default();
                (
                    ctrl.download_subtitles_only,
                    ctrl.download_subtitle_lang.clone(),
                    ctrl.download_subtitle_format,
                    ctrl.download_subtitle_auto,
                    ctrl.download_max_height,
                    cookies,
                )
            };
            if subtitles_only && subtitle_lang.is_none() {
                show_download_error(&ui, tr(lang, "err.media.no_subtitles"), "", false);
                return;
            }
            if !subtitles_only && screens::name_taken(&st.borrow().snapshot.assets, &custom_name) {
                // The download would overwrite that file, or fail to be saved in the library.
                show_download_error(&ui, tr(lang, "mobile.name_taken"), "", false);
                return;
            }
            let Some((vault_id, folder_path)) = st.borrow().download_vault() else {
                show_download_error(&ui, tr(lang, "mobile.need_playlist"), "", false);
                return;
            };
            let format = {
                let raw = ui.app().get_dl_format();
                let parsed = DownloadFormat::parse(raw.as_str()).unwrap_or(DownloadFormat::Mp4);
                if parsed == DownloadFormat::Mp4 && ui.app().get_download_is_mp3() {
                    DownloadFormat::Mp3
                } else {
                    parsed
                }
            };
            let effective_max_height = if format.is_video() {
                max_height.unwrap_or(0)
            } else {
                0
            };
            let category_id = st.borrow().download_category();
            {
                let mut ctrl = st.borrow_mut();
                ctrl.download_category_id = category_id;
                ctrl.download_format = format;
                ctrl.download_cancel.store(false, Ordering::Relaxed);
            }
            let payload = serde_json::json!({
                "platform": platform.as_str(),
                "url": url,
                "custom_name": custom_name,
                "format": format.extension(),
                "vault_id": vault_id,
                "category_id": category_id,
                "max_height": effective_max_height,
                "subtitle_lang": subtitle_lang.unwrap_or_default(),
                "subtitle_format": subtitle_format.extension(),
                "subtitle_auto": subtitle_auto,
                "subtitles_only": subtitles_only,
                "cookies_file": cookies_file,
            })
            .to_string();

            ui.app().set_dl_cancelling(false);
            ui.app().set_download_stage(1);
            ui.app().set_download_progress(15);
            ui.app().set_status_message("".into());
            let target_dir = vault_media_subdir(Path::new(&folder_path), format.extension());
            let _ = std::fs::create_dir_all(&target_dir);
            let target_dir_str = target_dir.to_string_lossy().to_string();
            if let Err(err) = br.local_download(&payload, &target_dir_str) {
                ui.app().set_download_stage(0);
                ui.app().set_dl_cancelling(false);
                show_download_error(&ui, tr(lang, "mobile.download_failed"), &err, true);
            }
        });
    }

    // Update built-in on-device yt-dlp zipapp from GitHub Releases
    {
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_update_ytdlp(move || {
            let Some(ui) = weak.upgrade() else { return };
            notify(&ui, "mobile.downloader_updating", "");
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
                } else if !st.borrow_mut().leave_source(&ui) {
                    let popped = {
                        let mut ctrl = st.borrow_mut();
                        let prev = ctrl.nav_history.pop();
                        ui.app().set_can_go_back(!ctrl.nav_history.is_empty());
                        prev
                    };
                    if let Some(prev_tab) = popped {
                        st.borrow_mut().reset_media_preview_context(&ui);
                        ui.app().set_active_tab(prev_tab);
                        ui.app().set_status_message("".into());
                        st.borrow().sync_window(&ui);
                    } else if matches!(
                        ui.app().get_active_tab(),
                        CHANGELOG_TAB
                            | LEARN_TAB
                            | CONVERT_TAB
                            | TRANSCRIBE_TAB
                            | LICENSES_TAB
                            | REPORT_BUG_TAB
                    ) {
                        ui.app().set_active_tab(SETTINGS_TAB);
                        st.borrow().sync_window(&ui);
                    } else if ui.app().get_active_tab() != 0 {
                        st.borrow_mut().reset_media_preview_context(&ui);
                        ui.app().set_active_tab(0);
                        st.borrow().sync_window(&ui);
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
                    notify(&ui, "mobile.playlist_renamed", "");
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
                    notify(&ui, "mobile.items_moved", &n.to_string());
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
                    if moved > 0 {
                        notify(&ui, "mobile.items_moved", &moved.to_string());
                    } else {
                        notify(&ui, "mobile.playlist_deleted", "");
                    }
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
                    ui.app()
                        .set_status_message(compression_message(&s, current_lang(&ui)).into());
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
                    notify(&ui, "mobile.cover_removed", "");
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
                    notify(&ui, "mobile.category_renamed", &category_title(&saved));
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
                    notify(&ui, "mobile.items_moved", &n.to_string());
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
                    if moved > 0 {
                        notify(&ui, "mobile.items_moved", &moved.to_string());
                    } else {
                        notify(&ui, "mobile.category_deleted", "");
                    }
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
        _probe_debounce: probe_debounce,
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
    if duration_secs > 0.0 && validate_duration(duration_secs).is_err() {
        let _ = std::fs::remove_file(&path);
        refuse(ui, "mobile.err_too_long");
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
                vault_id: None,
            };
            let tab = if purpose == "edit" { 6 } else { 7 };
            let mut ctrl = ctrl_rc.borrow_mut();
            let replaced = if purpose == "edit" {
                replaced_copy(ctrl.edit_source.as_ref(), ui.app().get_edit_busy())
            } else {
                replaced_copy(ctrl.split_source.as_ref(), ui.app().get_split_busy())
            };
            let unused = match screens::load_checked(&mut ctrl, ui, tab, source) {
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
                    refuse(ui, "mobile.need_folder");
                    return;
                };
                (vid, dir, ctrl.active_target_category())
            };
            let ext = Path::new(&name)
                .extension()
                .and_then(|e| e.to_str())
                .and_then(DownloadFormat::parse)
                .map_or("mp4", DownloadFormat::extension);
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
            let id = match created {
                Ok(id) => id,
                Err(err) => {
                    let _ = std::fs::remove_file(&final_path);
                    show_error(ui, err);
                    return;
                }
            };
            ctrl_rc.borrow_mut().reload();
            ctrl_rc.borrow().sync_window(ui);
            let message = tr(current_lang(ui), "mobile.imported").replace("{}", &stem);
            notify_clip(ui, message, id);
        }
    }
}

/// Called by Android JNI when a trim, a split, a probe or a download completes.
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
        "probe" => {
            let probed_url = val["url"].as_str().unwrap_or("").trim();
            let current_url = ui.app().get_download_url().trim().to_string();
            ui.app().set_dl_probing(false);
            if !probed_url.is_empty() && probed_url != current_url {
                return;
            }
            let qualities: Vec<VideoQualityOption> =
                serde_json::from_value(val["available_qualities"].clone()).unwrap_or_default();
            let subtitles: Vec<SubtitleTrack> =
                serde_json::from_value(val["subtitles"].clone()).unwrap_or_default();
            let duration_secs = val["duration_secs"].as_f64().unwrap_or(0.0);
            let height = val["height"].as_u64().unwrap_or(0) as u32;
            {
                let mut ctrl = ctrl_rc.borrow_mut();
                ctrl.probed_url = if probed_url.is_empty() {
                    current_url
                } else {
                    probed_url.to_string()
                };
                ctrl.probed_duration_secs = duration_secs;
                ctrl.probed_height = height;
                ctrl.probed_qualities = qualities;
                ctrl.probed_subtitles = subtitles;
                ctrl.download_max_height = None;
                ctrl.download_subtitle_lang = None;
                ctrl.download_subtitle_auto = false;
                ctrl.download_subtitles_only = false;
                ctrl.sync_download_probe_ui(ui);
            }
            return;
        }
        "probe_failed" => {
            ui.app().set_dl_probing(false);
            return;
        }
        "download_cancelled" => {
            let lang = current_lang(ui);
            ctrl_rc
                .borrow()
                .download_cancel
                .store(false, Ordering::Relaxed);
            ui.app().set_download_stage(0);
            ui.app().set_download_progress(0);
            ui.app().set_dl_cancelling(false);
            clear_download_error(ui);
            ui.app().set_status_is_error(false);
            ui.app()
                .set_status_message(tr(lang, "ui.dl.cancelled").into());
            return;
        }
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
            let title = display::clip_title(&file_name).to_string();
            let rec = NewAssetRecord {
                vault_id,
                category_id,
                title: title.clone(),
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
            let id = match created {
                Ok(id) => id,
                Err(err) => {
                    let _ = std::fs::remove_file(&output);
                    show_error(ui, err);
                    return;
                }
            };
            ctrl_rc.borrow_mut().reload();
            let ctrl = ctrl_rc.borrow();
            if let Some(source) = &ctrl.edit_source {
                ui.app().set_edit_output_name(
                    screens::free_asset_name(&ctrl.snapshot.assets, &source.title).into(),
                );
            }
            ctrl.sync_window(ui);
            let message = tr(current_lang(ui), "mobile.saved_clip").replace("{}", &title);
            notify_clip(ui, message, id);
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
            match failure {
                Some(err) => show_error(ui, err),
                None => notify(ui, "mobile.split_saved", &count.to_string()),
            }
        }
        "download" => {
            ctrl_rc
                .borrow()
                .download_cancel
                .store(false, Ordering::Relaxed);
            ui.app().set_download_stage(0);
            ui.app().set_download_progress(0);
            ui.app().set_dl_cancelling(false);
            if val["subtitles_only"].as_bool().unwrap_or(false) {
                let lang = current_lang(ui);
                let name = val["file_name"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .or_else(|| val["title"].as_str())
                    .unwrap_or("subtitles");
                clear_download_error(ui);
                ui.app().set_status_is_error(false);
                ui.app().set_status_message(
                    tr(lang, "ui.dl.subtitles_saved")
                        .replace("{name}", name)
                        .into(),
                );
                return;
            }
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
            // Lossless audio is never re-compressed; MP3 is already compressed unless oversized.
            let parsed_fmt = DownloadFormat::parse(&rec.format);
            let compressed = parsed_fmt.is_some_and(DownloadFormat::is_lossless)
                || (parsed_fmt == Some(DownloadFormat::Mp3)
                    && !crate::media::is_oversized_mp3(rec.size_bytes, rec.duration_secs));
            let created = ctrl_rc
                .borrow()
                .backend
                .create_asset_with_compressed(&rec, compressed);
            if let Err(err) = &created {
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
                show_download_error(
                    ui,
                    tr(current_lang(ui), "mobile.download_failed"),
                    err,
                    true,
                );
                return;
            }
            ui.app().set_download_url("".into());
            ui.app().set_download_name("".into());
            clear_download_error(ui);
            {
                let mut ctrl = ctrl_rc.borrow_mut();
                ctrl.clear_download_probe(ui);
                ctrl.reload();
            }
            ctrl_rc.borrow().sync_window(ui);
            let lang = current_lang(ui);
            let message = tr(lang, "mobile.downloaded")
                .replace("{name}", &rec.title)
                .replace("{size}", &size_label(rec.size_bytes, lang));
            notify_clip(ui, message, created.unwrap_or_default());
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
        Ok((vault, _)) => {
            ctrl_rc.borrow_mut().reload();
            ctrl_rc.borrow().sync_window(ui);
            notify(ui, "mobile.cover_updated", &vault.name);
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

/// Called by Android JNI when the Repeat button of a player is pressed.
pub(crate) fn handle_repeat_changed(
    ctrl_rc: &Rc<RefCell<UiController>>,
    ui: &DoClipWindow,
    repeat: bool,
) {
    ui.app().set_player_repeat(repeat);
    if let Err(err) = ctrl_rc.borrow().backend.save_repeat(repeat) {
        ui.app().set_status_is_error(true);
        ui.app().set_status_message(err.into());
    }
}

/// Called by Android JNI when a URL is shared into DoClip via Android Share sheet.
#[cfg(target_os = "android")]
pub(crate) fn handle_shared_link(ui: &DoClipWindow, url: &str) {
    if MediaPlatform::detect_from_url(url).is_none() {
        return;
    }
    if ui.app().get_logged_in() {
        ui.app().invoke_select_tab(DOWNLOAD_TAB);
    } else {
        ui.app().set_active_tab(DOWNLOAD_TAB);
    }
    clear_download_error(ui);
    ui.app().set_download_url(url.into());
    set_download_site(ui);
    ui.app().invoke_probe_download_url();
    notify(ui, "mobile.shared_link", "");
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
            vault_id,
        };
        let copy = Some(PathBuf::from("uploads/pick_1.mp4"));
        assert_eq!(replaced_copy(Some(&source(None)), false), copy);
        assert_eq!(replaced_copy(Some(&source(None)), true), None);
        assert_eq!(replaced_copy(Some(&source(Some(3))), false), None);
        assert_eq!(replaced_copy(None, false), None);
    }
}
