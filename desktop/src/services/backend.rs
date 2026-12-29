use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use laravel::Application;
use laravel::testing::MakesConsoleRequests as _;

use crate::domain::{
    AppPrefs, Category, CropRect, DownloadFormat, GifRequest, GifResult, HistoryEntry, MediaAsset,
    MediaPlatform, SubtitleFile, SubtitleFormat, TrimRange, UserAccount, VaultFolder,
    VaultSnapshot, detect_upload_format, validate_asset_name, validate_duration,
    vault_media_subdir,
};
use crate::media::{
    self, DownloadExtraOptions, DownloadRequest, EditRequest, MediaProbe, MediaTools,
    ProcessedMedia, RemoteProbe, Split60Request,
};
use crate::services::playlist_jobs::PlaylistJobs;
use crate::store::{self, NewAssetRecord, VaultDeleteMode};
use crate::telemetry;

#[cfg(windows)]
use std::os::windows::process::CommandExt as _;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Per-call cookies override used by CLI (`--cookies`, `--cookies-browser`, `--no-cookies`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaToolsOverride {
    pub cookies_file: Option<PathBuf>,
    pub cookies_browser: Option<String>,
    pub no_cookies: bool,
}

/// Optional quality, subtitle, advanced `yt-dlp`, and cancellation settings for a remote download.
#[derive(Debug, Clone, Default)]
pub struct DownloadOptions {
    pub max_height: Option<u32>,
    pub subtitle_lang: Option<String>,
    pub subtitle_format: Option<SubtitleFormat>,
    pub subtitle_auto: bool,
    pub subtitles_only: bool,
    pub cancel: Option<Arc<AtomicBool>>,
    pub extra: DownloadExtraOptions,
    pub tools_override: MediaToolsOverride,
}

/// Result of a completed download: either a saved library asset (with optional companion
/// subtitles) or standalone subtitle files when `subtitles_only` was requested.
#[derive(Debug, Clone)]
pub enum DownloadOutcome {
    Asset {
        asset: Box<MediaAsset>,
        subtitles: Vec<SubtitleFile>,
    },
    SubtitlesOnly {
        subtitles: Vec<SubtitleFile>,
    },
}

/// Thread-safe handle to the in-process Laravel Rust + SQLite backend and media pipeline.
#[derive(Clone)]
pub struct DesktopBackend {
    app: Application,
    rt: Arc<tokio::runtime::Runtime>,
    db_path: PathBuf,
    default_vault_root: PathBuf,
    thumb_dir: PathBuf,
    playlist_jobs: PlaylistJobs,
}

impl DesktopBackend {
    /// Boots SQLite via Laravel Rust, runs pending migrations, and seeds initial data.
    ///
    /// # Errors
    /// Returns a Portuguese error message when database initialization fails.
    pub fn boot(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent()
            && !parent.as_os_str().is_empty()
            && db_path.as_os_str() != ":memory:"
        {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("Erro ao criar pasta do banco: {err}"))?;
        }

        let default_vault_root = store::resolve_default_vault_root(&db_path);
        let thumb_dir = store::resolve_thumb_dir(&db_path);
        let db_url = store::sqlite_url_for_path(&db_path);
        let app = crate::app::configure_for_sqlite(&db_url, &db_path).create();

        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(2)
            .build()
            .map_err(|err| format!("Erro ao iniciar runtime async: {err}"))?;

        let root_ref = &default_vault_root;
        rt.block_on(async {
            app.boot()
                .await
                .map_err(|err| format!("Falha ao iniciar Laravel Rust: {err}"))?;

            let migrate = app.command("migrate --force").await;
            if migrate.exit_code() != 0 {
                return Err(format!(
                    "Migrações SQLite falharam: {}",
                    migrate.error_output()
                ));
            }

            app.scope(async || {
                store::configure_sqlite_pragmas().await?;
                store::ensure_seeded(root_ref).await?;
                Ok::<(), laravel::Error>(())
            })
            .await
            .map_err(|err| format!("Falha ao preparar banco SQLite: {err}"))?;

            Ok::<(), String>(())
        })?;

        Ok(Self {
            app,
            rt: Arc::new(rt),
            db_path,
            default_vault_root,
            thumb_dir,
            playlist_jobs: PlaylistJobs::default(),
        })
    }

    /// The downloads of playlists and channels of this process.
    #[must_use]
    pub fn playlist_jobs(&self) -> &PlaylistJobs {
        &self.playlist_jobs
    }

    #[must_use]
    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    #[must_use]
    pub fn default_vault_root(&self) -> &Path {
        &self.default_vault_root
    }

    #[must_use]
    pub fn uploads_dir(&self) -> PathBuf {
        store::resolve_uploads_dir(&self.db_path)
    }

    /// Copies a locally picked upload video into `uploads/` for organized processing.
    pub fn archive_upload(&self, source_path: &Path) -> Result<PathBuf, String> {
        let dir = self.uploads_dir();
        std::fs::create_dir_all(&dir)
            .map_err(|err| format!("Erro ao criar pasta uploads/: {err}"))?;
        let name = source_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("upload.mp4");
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let dest = dir.join(format!("{ts}_{name}"));
        if source_path == dest {
            return Ok(dest);
        }
        std::fs::copy(source_path, &dest)
            .map_err(|err| format!("Erro ao copiar arquivo para uploads/: {err}"))?;
        Ok(dest)
    }

    pub fn edit_asset_full(
        &self,
        asset_id: i64,
        new_title: &str,
        new_file_stem: Option<&str>,
        category_id: Option<i64>,
        target_vault_id: Option<i64>,
    ) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::edit_asset_full(
                    asset_id,
                    new_title,
                    new_file_stem,
                    category_id,
                    target_vault_id,
                )
                .await
            }))
            .map_err(|err| err.to_string())
    }

    /// Registers a finished file in the library, or removes it when that fails.
    pub(crate) fn save_output(
        &self,
        output: &ProcessedMedia,
        vault_id: i64,
        category_id: Option<i64>,
        platform: &str,
        source_url: String,
    ) -> Result<i64, String> {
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
        watch_db(self.rt.block_on(
            self.app.scope(async || {
                store::create_asset_with_compressed(&record, output.compressed).await
            }),
        ))
        .inspect_err(|_| self.discard_unsaved(output))
    }

    /// A folder scan can register a file between its encoding and its saving, and then it is not
    /// ours to delete. When the library cannot tell, the file stays.
    fn discard_unsaved(&self, output: &ProcessedMedia) {
        let path = output.file_path.to_string_lossy();
        let registered = self.rt.block_on(
            self.app
                .scope(async || store::is_file_registered(&path).await),
        );
        if matches!(registered, Ok(false)) {
            media::discard_output(output);
        }
    }

    /// Stage 1 of two-stage download: fetches remote metadata & preview thumbnail and validates <= 2 h.
    pub fn probe_remote_url(
        &self,
        platform: MediaPlatform,
        url: &str,
    ) -> Result<RemoteProbe, String> {
        self.probe_remote_url_with_override(platform, url, &MediaToolsOverride::default())
    }

    /// Stage 1 probe applying an optional per-call cookies override.
    pub fn probe_remote_url_with_override(
        &self,
        platform: MediaPlatform,
        url: &str,
        override_tools: &MediaToolsOverride,
    ) -> Result<RemoteProbe, String> {
        let valid_url = platform.validate_url(url)?;
        let tools = self.discover_tools_with_override(override_tools);
        telemetry::watch_media(
            "probe",
            &tools,
            &[],
            &[("platform", platform.as_str())],
            media::probe_remote_url_with_thumb(&tools, &valid_url, Some(&self.thumb_dir)),
        )
    }

    /// Applies per-call cookie overrides on top of discovered tools and saved preferences.
    #[must_use]
    pub fn discover_tools_with_override(&self, ov: &MediaToolsOverride) -> MediaTools {
        let mut tools = self.discover_tools();
        if ov.no_cookies {
            tools.cookies_browser = None;
            tools.cookies_file = None;
        } else {
            if let Some(browser) = &ov.cookies_browser {
                tools.cookies_browser = Some(browser.clone());
            }
            if let Some(file) = &ov.cookies_file {
                tools.cookies_file = Some(file.clone());
            }
        }
        tools
    }

    /// Looks up an existing asset previously downloaded from `source_url` whose file is still on disk.
    pub fn find_existing_by_url(&self, source_url: &str) -> Result<Option<MediaAsset>, String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::find_asset_by_source_url(source_url).await),
            )
            .map_err(|err| err.to_string())
    }

    /// Converts a video clip (library asset or local file) to a palette-optimized `.gif`.
    pub fn convert_video_to_gif(&self, req: &GifRequest) -> Result<GifResult, String> {
        let tools = self.discover_tools();
        media::convert_video_to_gif(&tools, req)
    }

    /// Stage 2 of two-stage download: downloads media or companion subtitles with optional
    /// cancellation, quality cap, and live 0..100% progress callbacks.
    #[allow(clippy::too_many_arguments)]
    pub fn download_media_cancellable<F>(
        &self,
        platform: MediaPlatform,
        url: &str,
        custom_name: &str,
        format: DownloadFormat,
        vault_id: i64,
        category_id: Option<i64>,
        prefetched: Option<RemoteProbe>,
        options: DownloadOptions,
        on_progress: F,
    ) -> Result<DownloadOutcome, String>
    where
        F: FnMut(f32),
    {
        if options
            .cancel
            .as_deref()
            .is_some_and(|flag| flag.load(Ordering::Relaxed))
        {
            return Err(media::DOWNLOAD_CANCELLED_ERR.to_string());
        }
        let clean_name = if options.subtitles_only {
            validate_asset_name(custom_name)?
        } else {
            self.rt
                .block_on(
                    self.app
                        .scope(async || store::assert_unique_asset_name(custom_name, None).await),
                )
                .map_err(|err| err.to_string())?
        };
        let snap = self.load_snapshot()?;
        let vault = snap
            .vaults
            .into_iter()
            .find(|v| v.id == vault_id)
            .ok_or_else(|| "Pasta (Vault) selecionada não encontrada.".to_string())?;
        let tools = self.discover_tools_with_override(&options.tools_override);
        let req = DownloadRequest {
            platform,
            url: url.to_string(),
            custom_name: clean_name,
            format,
            output_dir: PathBuf::from(&vault.folder_path),
            thumb_dir: self.thumb_dir.clone(),
            max_height: options.max_height,
            subtitle_lang: options.subtitle_lang,
            subtitle_format: options.subtitle_format,
            subtitle_auto: options.subtitle_auto,
            subtitles_only: options.subtitles_only,
            extra: options.extra,
        };
        let raw = media::download_from_platform_cancellable(
            &tools,
            &req,
            prefetched,
            options.cancel.as_deref(),
            on_progress,
        );
        if let Err(ref err) = raw
            && media::is_download_cancelled_error(err)
        {
            return Err(media::DOWNLOAD_CANCELLED_ERR.to_string());
        }
        let processed = telemetry::watch_media(
            "download",
            &tools,
            &[&req.custom_name],
            &[
                ("platform", platform.as_str()),
                ("format", format.extension()),
            ],
            raw,
        )?;
        if req.subtitles_only {
            return Ok(DownloadOutcome::SubtitlesOnly {
                subtitles: processed.subtitles,
            });
        }
        let id = self.save_output(
            &processed,
            vault_id,
            category_id,
            platform.as_str(),
            url.to_string(),
        )?;
        let asset = self
            .rt
            .block_on(self.app.scope(async || store::find_asset(id).await))
            .map_err(|err| err.to_string())?
            .ok_or_else(|| "Falha ao recarregar asset salvo.".to_string())?;
        Ok(DownloadOutcome::Asset {
            asset: Box::new(asset),
            subtitles: processed.subtitles,
        })
    }

    /// Stage 2 of two-stage download: downloads media with live 0..100% progress callbacks.
    #[allow(clippy::too_many_arguments)]
    pub fn download_media_with_progress<F>(
        &self,
        platform: MediaPlatform,
        url: &str,
        custom_name: &str,
        format: DownloadFormat,
        vault_id: i64,
        category_id: Option<i64>,
        prefetched: Option<RemoteProbe>,
        on_progress: F,
    ) -> Result<MediaAsset, String>
    where
        F: FnMut(f32),
    {
        match self.download_media_cancellable(
            platform,
            url,
            custom_name,
            format,
            vault_id,
            category_id,
            prefetched,
            DownloadOptions::default(),
            on_progress,
        )? {
            DownloadOutcome::Asset { asset, .. } => Ok(*asset),
            DownloadOutcome::SubtitlesOnly { .. } => Err("Falha ao recarregar asset salvo.".into()),
        }
    }

    #[must_use]
    pub fn thumb_dir(&self) -> &Path {
        &self.thumb_dir
    }

    pub fn load_snapshot(&self) -> Result<VaultSnapshot, String> {
        watch_db(self.rt.block_on(self.app.scope(store::load_snapshot)))
    }

    pub fn list_users(&self) -> Result<Vec<UserAccount>, String> {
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
    ) -> Result<crate::domain::CreatedAccount, String> {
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
    pub fn load_saved_login(&self) -> Option<crate::auth::SavedLogin> {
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
        verification_code: &str,
    ) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::enable_user_totp(username, secret_base32, verification_code).await
            }))
            .map_err(|err| err.to_string())
    }

    pub fn disable_user_totp(&self, username: &str, password_or_code: &str) -> Result<(), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::disable_user_totp(username, password_or_code).await),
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

    #[must_use]
    pub fn discover_tools(&self) -> MediaTools {
        let prefs = self.load_prefs().unwrap_or_default();
        media::discover_tools_with_cookies(
            &prefs.yt_dlp_path,
            &prefs.ffmpeg_path,
            &prefs.ffprobe_path,
            &prefs.yt_dlp_cookies_browser,
            &prefs.yt_dlp_cookies_file,
        )
        .with_lang(crate::i18n::Lang::from_code(&prefs.lang))
    }

    pub fn create_category(&self, name: &str) -> Result<Category, String> {
        self.rt
            .block_on(self.app.scope(async || store::create_category(name).await))
            .map_err(|err| err.to_string())
    }

    pub fn update_category(&self, category_id: i64, new_name: &str) -> Result<Category, String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::update_category(category_id, new_name).await),
            )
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

    pub fn create_vault(
        &self,
        name: &str,
        folder_path: Option<&str>,
        description: &str,
    ) -> Result<VaultFolder, String> {
        let root = self.default_vault_root.clone();
        self.rt
            .block_on(
                self.app.scope(async || {
                    store::create_vault(name, folder_path, description, &root).await
                }),
            )
            .map_err(|err| err.to_string())
    }

    pub fn create_vault_in_parent(
        &self,
        name: &str,
        parent_vault_id: Option<i64>,
        description: &str,
    ) -> Result<VaultFolder, String> {
        let root = self.default_vault_root.clone();
        self.rt
            .block_on(self.app.scope(async || {
                store::create_vault_in_parent(name, parent_vault_id, description, &root).await
            }))
            .map_err(|err| err.to_string())
    }

    /// A folder of a batch download, which does not get a category of its own.
    pub(crate) fn create_vault_without_category(
        &self,
        name: &str,
        parent_vault_id: Option<i64>,
        description: &str,
    ) -> Result<VaultFolder, String> {
        let root = self.default_vault_root.clone();
        watch_db(self.rt.block_on(self.app.scope(async || {
            store::create_vault_without_category(name, parent_vault_id, description, &root).await
        })))
    }

    /// `None` when the library has no room for another category.
    pub(crate) fn ensure_category_for_vault(
        &self,
        vault_name: &str,
    ) -> Result<Option<Category>, String> {
        watch_db(
            self.rt.block_on(
                self.app
                    .scope(async || store::ensure_category_for_vault(vault_name).await),
            ),
        )
    }

    pub(crate) fn first_free_asset_name(
        &self,
        stem: &str,
        dir: &Path,
        ext: &str,
        reserved: &HashSet<String>,
    ) -> Result<String, String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::first_free_asset_name_excluding(stem, dir, ext, reserved).await
            }))
            .map_err(|err| err.to_string())
    }

    pub(crate) fn find_asset(&self, asset_id: i64) -> Result<MediaAsset, String> {
        self.rt
            .block_on(self.app.scope(async || store::find_asset(asset_id).await))
            .map_err(|err| err.to_string())?
            .ok_or_else(|| "Falha ao recarregar asset salvo.".into())
    }

    pub fn list_history(
        &self,
        limit: usize,
        action_filter: Option<&str>,
    ) -> Result<Vec<HistoryEntry>, String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::list_history(limit, action_filter).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn update_vault(
        &self,
        vault_id: i64,
        new_name: &str,
        new_folder_path: Option<&str>,
        new_description: &str,
    ) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::update_vault(vault_id, new_name, new_folder_path, new_description).await
            }))
            .map_err(|err| err.to_string())
    }

    pub fn delete_vault(&self, vault_id: i64, mode: VaultDeleteMode) -> Result<(), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::delete_vault(vault_id, mode).await),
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
        mode: VaultDeleteMode,
    ) -> Result<usize, String> {
        self.rt
            .block_on(self.app.scope(async || {
                store::delete_vault_with_transfer(vault_id, target_vault_id, mode).await
            }))
            .map_err(|err| err.to_string())
    }

    /// Puts a clip in another category or playlist and leaves its name alone.
    pub fn refile_asset(
        &self,
        asset: &MediaAsset,
        vault_id: i64,
        category_id: Option<i64>,
    ) -> Result<(), String> {
        if category_id != asset.category_id {
            // Before the move, which can add a suffix to the name of the file.
            let stem = Path::new(&asset.file_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(&asset.title);
            self.edit_asset_full(asset.id, &asset.title, Some(stem), category_id, None)?;
        }
        if vault_id != asset.vault_id {
            self.move_asset(asset.id, vault_id)?;
        }
        Ok(())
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

    pub fn delete_asset(&self, asset_id: i64) -> Result<(), String> {
        self.rt
            .block_on(self.app.scope(async || store::delete_asset(asset_id).await))
            .map_err(|err| err.to_string())
    }

    /// Deletes what compressions interrupted by a crash or a shutdown left in the library.
    pub fn remove_stale_compressions(&self) {
        for vault in self
            .load_snapshot()
            .map_or_else(|_| Vec::new(), |snap| snap.vaults)
        {
            let folder = Path::new(&vault.folder_path);
            for dir in [
                folder.to_path_buf(),
                folder.join("video"),
                folder.join("audio"),
            ] {
                media::remove_stale_compressions(&dir);
            }
        }
    }

    /// Scans a Vault's physical directory on disk and imports any untracked `.mp4`/`.mp3` files <= 2 h.
    pub fn scan_vault_folder(
        &self,
        vault_id: i64,
        default_category_id: Option<i64>,
    ) -> Result<usize, String> {
        let snap = self.load_snapshot()?;
        let Some(vault) = snap.vaults.iter().find(|v| v.id == vault_id) else {
            return Err("Pasta (Vault) não encontrada.".into());
        };
        let existing_paths: std::collections::HashSet<String> =
            snap.assets.iter().map(|a| a.file_path.clone()).collect();
        let tools = self.discover_tools();

        let root_dir = PathBuf::from(&vault.folder_path);
        let scan_dirs = [
            root_dir.clone(),
            root_dir.join("video"),
            root_dir.join("audio"),
        ];

        let mut imported = 0usize;
        for dir in scan_dirs {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() || media::is_work_file(&entry.file_name().to_string_lossy()) {
                    continue;
                }
                let ext = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let Some(fmt) = DownloadFormat::parse(&ext) else {
                    continue;
                };
                let path_str = path.to_string_lossy().to_string();
                if existing_paths.contains(&path_str) {
                    continue;
                }
                let Ok(probe) = media::probe_local_media(&tools, &path) else {
                    continue;
                };
                if probe.duration_secs > 0.0 && validate_duration(probe.duration_secs).is_err() {
                    continue;
                }

                let file_name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("asset")
                    .to_string();
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("asset")
                    .to_string();
                let thumb_path = if fmt.is_video() {
                    let candidate = media::new_poster_path(&self.thumb_dir);
                    if media::generate_thumbnail(&tools, &path, &candidate) {
                        candidate.to_string_lossy().to_string()
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };

                let rec = NewAssetRecord {
                    vault_id,
                    category_id: default_category_id,
                    title: stem,
                    file_name,
                    file_path: path_str,
                    format: fmt.extension().to_string(),
                    platform: MediaPlatform::Local.as_str().to_string(),
                    source_url: String::new(),
                    duration_secs: probe.duration_secs,
                    width: probe.width,
                    height: probe.height,
                    size_bytes: probe.size_bytes,
                    thumbnail_path: thumb_path,
                };
                if self
                    .rt
                    .block_on(self.app.scope(async || store::create_asset(&rec).await))
                    .is_ok()
                {
                    imported += 1;
                } else if !rec.thumbnail_path.is_empty() {
                    // The scanned file stays, but this poster was made for a row that does not exist.
                    let _ = std::fs::remove_file(&rec.thumbnail_path);
                }
            }
        }

        Ok(imported)
    }

    /// Extracts `.mp3` audio from an existing Vault video asset into `<vault>/audio/` and registers it.
    /// Blocks extracting the same audio twice and enforces global name uniqueness.
    pub fn extract_asset_audio_mp3(&self, asset_id: i64) -> Result<MediaAsset, String> {
        let snap = self.load_snapshot()?;
        let asset = snap
            .assets
            .into_iter()
            .find(|a| a.id == asset_id)
            .ok_or_else(|| "Vídeo não encontrado.".to_string())?;
        if asset.is_audio() {
            return Err("Este asset já é um arquivo de áudio.".into());
        }
        let clean_audio_stem = self
            .rt
            .block_on(
                self.app
                    .scope(async || store::assert_audio_not_extracted_yet(&asset).await),
            )
            .map_err(|err| err.to_string())?;
        let vault = snap
            .vaults
            .into_iter()
            .find(|v| v.id == asset.vault_id)
            .ok_or_else(|| "Pasta (Vault) não encontrada.".to_string())?;
        let tools = self.discover_tools();
        let processed = telemetry::watch_media(
            "mp3",
            &tools,
            &[&clean_audio_stem, &asset.title],
            &[],
            media::extract_audio_mp3(
                &tools,
                Path::new(&asset.file_path),
                Path::new(&vault.folder_path),
                &clean_audio_stem,
            ),
        )?;
        let id = self.save_output(
            &processed,
            vault.id,
            asset.category_id,
            &asset.platform,
            format!("extracted:{asset_id}"),
        )?;
        self.rt
            .block_on(self.app.scope(async || store::find_asset(id).await))
            .map_err(|err| err.to_string())?
            .ok_or_else(|| "Áudio MP3 salvo, mas não encontrado no SQLite.".to_string())
    }

    pub fn download_media(
        &self,
        platform: MediaPlatform,
        url: &str,
        custom_name: &str,
        format: DownloadFormat,
        vault_id: i64,
        category_id: Option<i64>,
    ) -> Result<MediaAsset, String> {
        self.download_media_with_progress(
            platform,
            url,
            custom_name,
            format,
            vault_id,
            category_id,
            None,
            |_| {},
        )
    }

    pub fn edit_video(
        &self,
        input_path: PathBuf,
        output_name: String,
        vault_id: i64,
        category_id: Option<i64>,
        trim: Option<TrimRange>,
        crop: Option<CropRect>,
    ) -> Result<MediaAsset, String> {
        let candidate_name = if output_name.trim().is_empty() {
            let orig = input_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("editado");
            format!("{orig}_edit")
        } else {
            output_name
        };
        let clean_name = self
            .rt
            .block_on(
                self.app
                    .scope(async || store::assert_unique_asset_name(&candidate_name, None).await),
            )
            .map_err(|err| err.to_string())?;
        let snap = self.load_snapshot()?;
        let vault = snap
            .vaults
            .into_iter()
            .find(|v| v.id == vault_id)
            .ok_or_else(|| "Pasta (Vault) selecionada não encontrada.".to_string())?;
        let tools = self.discover_tools();
        let req = EditRequest {
            input_path,
            output_name: clean_name,
            output_dir: PathBuf::from(&vault.folder_path),
            thumb_dir: self.thumb_dir.clone(),
            trim,
            crop,
        };
        let processed = telemetry::watch_media(
            "edit",
            &tools,
            &[&req.output_name, file_stem(&req.input_path)],
            &[],
            media::edit_video(&tools, &req),
        )?;
        let id = self.save_output(
            &processed,
            vault_id,
            category_id,
            MediaPlatform::Edited.as_str(),
            String::new(),
        )?;
        self.rt
            .block_on(self.app.scope(async || store::find_asset(id).await))
            .map_err(|err| err.to_string())?
            .ok_or_else(|| "Falha ao recarregar vídeo editado.".into())
    }

    pub fn split_video_60s(
        &self,
        input_path: PathBuf,
        base_name: String,
        vault_id: i64,
        category_id: Option<i64>,
        parts: Option<Vec<usize>>,
    ) -> Result<Vec<MediaAsset>, String> {
        let snap = self.load_snapshot()?;
        let vault = snap
            .vaults
            .into_iter()
            .find(|v| v.id == vault_id)
            .ok_or_else(|| "Pasta (Vault) selecionada não encontrada.".to_string())?;
        let tools = self.discover_tools();
        let req = Split60Request {
            input_path,
            base_name,
            output_dir: PathBuf::from(&vault.folder_path),
            thumb_dir: self.thumb_dir.clone(),
            parts,
        };
        let part_names = telemetry::watch_media(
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
        )?;
        self.rt
            .block_on(
                self.app
                    .scope(async || store::assert_unique_asset_names(&part_names).await),
            )
            .map_err(|err| err.to_string())?;
        let (_, outputs) = telemetry::watch_media(
            "split",
            &tools,
            &[&req.base_name, file_stem(&req.input_path)],
            &[],
            media::split_video_60s(&tools, &req),
        )?;
        let mut saved = Vec::with_capacity(outputs.len());
        let mut pending = outputs.into_iter();
        while let Some(processed) = pending.next() {
            let id = self
                .save_output(
                    &processed,
                    vault_id,
                    category_id,
                    MediaPlatform::Split60.as_str(),
                    String::new(),
                )
                .inspect_err(|_| {
                    for unsaved in pending.by_ref() {
                        self.discard_unsaved(&unsaved);
                    }
                })?;
            if let Ok(Some(asset)) = self
                .rt
                .block_on(self.app.scope(async || store::find_asset(id).await))
            {
                saved.push(asset);
            }
        }
        Ok(saved)
    }

    /// Uploads a local video (`.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, ...) or audio
    /// (`.mp3`, `.wav`, `.m4a`, `.ogg`, `.flac`, ...) into a pre-created playlist OR without a
    /// playlist (falling back to `exports/outros/`), enforcing <= 2 h and auto-compressing.
    pub fn import_local_media(
        &self,
        source_path: &Path,
        custom_name: Option<&str>,
        vault_id: Option<i64>,
        category_id: Option<i64>,
    ) -> Result<MediaAsset, String> {
        let vault_root = self.default_vault_root.clone();
        let vault =
            self.rt
                .block_on(self.app.scope(async || {
                    store::resolve_upload_target_vault(vault_id, &vault_root).await
                }))
                .map_err(|err| err.to_string())?;

        let typed_name = custom_name.map(str::trim).filter(|name| !name.is_empty());
        let ext = detect_upload_format(source_path)?.extension();
        let target_dir = vault_media_subdir(Path::new(&vault.folder_path), ext);
        let wanted = media::import_stem(typed_name, source_path);
        // A name the user typed is not changed behind their back, one taken from the file may be.
        let name =
            if typed_name.is_some() {
                let name = self
                    .rt
                    .block_on(
                        self.app
                            .scope(async || store::assert_unique_asset_name(&wanted, None).await),
                    )
                    .map_err(|err| err.to_string())?;
                if target_dir.join(format!("{name}.{ext}")).exists() {
                    return Err(format!(
                        "File '{name}.{ext}' already exists. Choose a unique name."
                    ));
                }
                name
            } else {
                self.rt
                    .block_on(self.app.scope(async || {
                        store::first_free_asset_name(&wanted, &target_dir, ext).await
                    }))
                    .map_err(|err| err.to_string())?
            };

        let tools = self.discover_tools();
        let processed = telemetry::watch_media(
            "upload",
            &tools,
            &[&name, file_stem(source_path)],
            &[],
            media::import_local_media_to_vault(
                &tools,
                source_path,
                Some(&name),
                Path::new(&vault.folder_path),
                &self.thumb_dir,
            ),
        )?;

        let id = self.save_output(
            &processed,
            vault.id,
            category_id,
            MediaPlatform::Local.as_str(),
            String::new(),
        )?;
        self.rt
            .block_on(self.app.scope(async || store::find_asset(id).await))
            .map_err(|err| err.to_string())?
            .ok_or_else(|| "Failed to reload uploaded asset.".into())
    }

    /// Compresses all uncompressed `.mp4` and `.mp3` assets in `vault_id` (or the entire library when `None`),
    /// skipping every asset already marked `compressed == true`.
    pub fn compress_uncompressed_assets(
        &self,
        vault_id: Option<i64>,
    ) -> Result<media::CompressionBatchSummary, String> {
        let snap = self.load_snapshot()?;
        let tools = self.discover_tools();
        if tools.ffmpeg.is_none() {
            return Err("FFmpeg not found. Install FFmpeg to compress videos and audios.".into());
        }
        let mut summary = media::CompressionBatchSummary::default();
        for asset in snap
            .assets
            .into_iter()
            .filter(|a| vault_id.is_none_or(|vid| a.vault_id == vid))
        {
            if asset.compressed {
                summary.skipped_already_compressed += 1;
                continue;
            }
            let fmt = DownloadFormat::parse(&asset.format).unwrap_or(DownloadFormat::Mp4);
            if fmt.is_lossless() {
                continue;
            }
            match telemetry::watch_media(
                "compress",
                &tools,
                &[&asset.title],
                &[("format", fmt.extension())],
                media::compress_media_in_place(&tools, Path::new(&asset.file_path), fmt),
            ) {
                Ok(res) => {
                    let _ = self.rt.block_on(self.app.scope(async || {
                        store::mark_asset_compressed(
                            asset.id,
                            res.final_bytes,
                            res.width,
                            res.height,
                            res.saved_bytes,
                        )
                        .await
                    }));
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

    /// Validates and imports a custom playlist cover/logo image (PNG/JPG/WebP, 256..=4096 px, <= 5 MB, ratio <= 1.5:1).
    pub fn set_vault_cover_from_file(
        &self,
        vault_id: i64,
        source_path: &Path,
    ) -> Result<(VaultFolder, crate::domain::PlaylistCoverInfo), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::set_vault_cover_from_file(vault_id, source_path).await),
            )
            .map_err(|err| err.to_string())
    }

    /// Validates raw image bytes and sets them as the playlist cover/logo image.
    pub fn set_vault_cover_from_bytes(
        &self,
        vault_id: i64,
        bytes: &[u8],
    ) -> Result<(VaultFolder, crate::domain::PlaylistCoverInfo), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::set_vault_cover_from_bytes(vault_id, bytes).await),
            )
            .map_err(|err| err.to_string())
    }

    /// Removes a playlist's custom cover image and reverts to the default monogram tile.
    pub fn clear_vault_cover(&self, vault_id: i64) -> Result<(), String> {
        self.rt
            .block_on(
                self.app
                    .scope(async || store::clear_vault_cover(vault_id).await),
            )
            .map_err(|err| err.to_string())
    }

    pub fn probe_local(&self, path: &Path) -> Result<MediaProbe, String> {
        let tools = self.discover_tools();
        telemetry::watch_media(
            "probe",
            &tools,
            &[file_stem(path)],
            &[],
            media::probe_local_media(&tools, path),
        )
    }

    /// Extracts a single JPEG frame at `timestamp_secs` for inline scrubbing/preview in GPUI.
    #[must_use]
    pub fn extract_preview_frame(&self, video_path: &Path, timestamp_secs: f64) -> Option<PathBuf> {
        let cache_key = file_cache_key(video_path)?;
        let tools = self.discover_tools();
        let ffmpeg = tools.ffmpeg?;
        let out_dir = self.thumb_dir.join("scrub");
        let _ = std::fs::create_dir_all(&out_dir);
        let ts_ms = (timestamp_secs.max(0.0) * 1000.0).round() as u64;
        let frame_path = out_dir.join(format!("{cache_key}_{ts_ms}.jpg"));
        if frame_path.is_file() {
            return Some(frame_path);
        }
        let mut cmd = Command::new(ffmpeg);
        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let ok = cmd
            .args([
                "-y",
                "-ss",
                &format!("{:.2}", timestamp_secs.max(0.0)),
                "-i",
            ])
            .arg(video_path)
            .args([
                "-frames:v",
                "1",
                "-update",
                "1",
                "-vf",
                "scale=640:-2",
                "-q:v",
                "4",
            ])
            .arg(&frame_path)
            .status()
            .is_ok_and(|s| s.success());
        if ok && frame_path.is_file() {
            Some(frame_path)
        } else {
            None
        }
    }
}

/// Identifies a file and its content, so that another video or a replaced one gets a new image.
fn file_cache_key(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    meta.len().hash(&mut hasher);
    meta.modified().ok().hash(&mut hasher);
    Some(format!("{:016x}", hasher.finish()))
}

/// A database write or read that must work: its failure is reported.
fn watch_db<T>(result: laravel::Result<T>) -> Result<T, String> {
    telemetry::watch("database", result.map_err(|err| err.to_string()))
}

fn file_stem(path: &Path) -> &str {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
}

/// Builds the call that makes Explorer open `target`, a path or a URL, with its default program.
///
/// The quotes are written here because Explorer splits its command line at commas, and
/// [`Command::arg`] only adds them when there is a space. A path cannot contain a quote itself.
#[cfg(windows)]
pub(crate) fn explorer_command(option: &str, target: &std::ffi::OsStr) -> Command {
    let mut argument = std::ffi::OsString::from(option);
    argument.push("\"");
    argument.push(target);
    argument.push("\"");
    let mut cmd = Command::new(media::windows_dir().join("explorer.exe"));
    cmd.raw_arg(argument);
    cmd
}

/// Explorer does not understand `/` in a path, which a `--db C:/...` argument brings in.
#[cfg(windows)]
fn native_separators(path: &Path) -> PathBuf {
    path.components().collect()
}

/// Opens a media file in the OS native player for full-video playback with synchronized audio.
pub fn open_in_native_player(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err(format!("Arquivo não encontrado: {}", path.display()));
    }
    #[cfg(windows)]
    {
        explorer_command("", native_separators(path).as_os_str())
            .spawn()
            .map_err(|err| format!("Falha ao abrir player de vídeo: {err}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|err| format!("Falha ao abrir player no macOS: {err}"))?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|err| format!("Falha ao abrir player no Linux: {err}"))?;
        Ok(())
    }
}

/// Opens the system file manager highlighting the media file or folder (Windows/macOS/Linux).
pub fn reveal_in_explorer(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        let option = if path.is_file() { "/select," } else { "" };
        explorer_command(option, native_separators(path).as_os_str())
            .spawn()
            .map_err(|err| format!("Falha ao abrir Explorer: {err}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let mut cmd = Command::new("open");
        if path.is_file() {
            cmd.arg("-R").arg(path);
        } else {
            cmd.arg(path);
        }
        cmd.spawn()
            .map_err(|err| format!("Falha ao abrir Finder: {err}"))?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let dir = if path.is_file() {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|err| format!("Falha ao abrir gerenciador de arquivos: {err}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_images_are_kept_per_file_and_content() {
        let dir = tempfile::tempdir().expect("temp dir");
        let [first, second] = ["first.mp4", "second.mp4"].map(|name| dir.path().join(name));
        std::fs::write(&first, b"same").expect("write");
        std::fs::write(&second, b"same").expect("write");
        let key = file_cache_key(&first);

        assert!(key.is_some());
        assert_eq!(key, file_cache_key(&first));
        assert_ne!(key, file_cache_key(&second));
        std::fs::write(&first, b"another video").expect("replace");
        assert_ne!(key, file_cache_key(&first));
        assert_eq!(file_cache_key(&dir.path().join("missing.mp4")), None);
    }

    #[cfg(windows)]
    #[test]
    fn explorer_gets_hostile_names_as_one_quoted_argument() {
        for name in [
            r"C:\clips\a & calc.mp4",
            r"C:\clips\%TEMP%^|x.mp4",
            r"C:\clips\one,two.mp4",
        ] {
            let cmd = explorer_command("", name.as_ref());
            let args: Vec<_> = cmd.get_args().collect();
            assert_eq!(args, [format!("\"{name}\"").as_str()]);
            assert!(Path::new(cmd.get_program()).is_absolute());

            let select = explorer_command("/select,", name.as_ref());
            let args: Vec<_> = select.get_args().collect();
            assert_eq!(args, [format!("/select,\"{name}\"").as_str()]);
        }
        assert_eq!(
            native_separators(Path::new("C:/clips/a.mp4")).as_os_str(),
            r"C:\clips\a.mp4"
        );
    }
}
