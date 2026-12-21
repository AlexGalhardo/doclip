pub mod assets;
pub mod common;
pub mod configuracoes;
pub mod download;
pub mod edit_video;
pub mod history;
pub mod library;
pub mod login;
pub mod mcp;
pub mod modals;
pub mod preview;
pub mod split60;
pub mod vault;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::InputEvent;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, WindowExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    AUTO_UPGRADE_CHECK_INTERVAL_SECS, AuthSession, DisplayProfile, HistoryEntry, MAX_CATEGORIES,
    MediaAsset, MediaPlatform, RemoteReleaseInfo, TrimRange, VaultFolder, VaultSnapshot,
    format_bytes, format_duration, normalize_auto_logout_mins, normalize_zoom_pct, parse_timestamp,
    validate_asset_name,
};
use crate::i18n::{Lang, tr};
use crate::media::{self, MediaTools};
use crate::services::audio_player::LiveAudioPlayer;
use crate::services::backend::DesktopBackend;
use crate::services::display::detect_primary_monitor;
use crate::services::mcp::{DEFAULT_MCP_HTTP_PORT, McpHttpServer};
use crate::services::updater::{self, LocalUpdate, UpdateCheckResult};
use crate::services::video_player::LiveVideoStream;
use crate::ui::assets::LOGO_ASSET_PATH;
use crate::ui::common::{PageId, accent_fg, apply_theme_and_zoom, indigo_soft};
use crate::ui::configuracoes::render_configuracoes_page;
use crate::ui::download::{DownloadStage, DownloadUiState, render_download_page};
use crate::ui::edit_video::{
    EditVideoUiState, TrimDragMode, VisualCropBox, render_edit_video_page,
};
use crate::ui::history::render_history_page;
use crate::ui::library::{
    LibraryUiState, pick_and_upload_media, render_library_page, run_batch_compress_media,
};
use crate::ui::mcp::render_mcp_page;
use crate::ui::modals::{ActiveModal, ManageTab, ModalInputs, render_active_modal};
use crate::ui::preview::{LocalPreview, PreviewState};
use crate::ui::split60::{Split60UiState, render_split60_page};
use crate::ui::vault::{VaultUiState, render_vault_page};

const SIDEBAR_MAIN_ITEMS: &[(PageId, IconName)] = &[
    (PageId::Vault, IconName::FolderOpen),
    (PageId::Library, IconName::BookOpen),
    (PageId::YouTube, IconName::Play),
    (PageId::X, IconName::Globe),
    (PageId::Reddit, IconName::Inbox),
    (PageId::Instagram, IconName::Frame),
    (PageId::TikTok, IconName::GalleryVerticalEnd),
    (PageId::EditVideo, IconName::Settings2),
    (PageId::Split60, IconName::RotateCw),
    (PageId::History, IconName::RefreshCw),
    (PageId::Mcp, IconName::SquareTerminal),
];

pub struct LogoutRequested;

/// Root authenticated GPUI Kit application for DoClip Desktop.
pub struct DoClipApp {
    pub backend: DesktopBackend,
    pub snapshot: VaultSnapshot,
    pub tools: MediaTools,
    pub session: AuthSession,
    pub auth_enabled: bool,
    pub dark: bool,
    pub lang: Lang,
    pub side_min: bool,
    pub zoom_pct: u16,
    pub display_profile: DisplayProfile,
    pub fullscreen: bool,
    pub auto_upgrade: bool,
    pub auto_logout_mins: u32,
    pub auto_logout_dropdown_open: bool,
    pub last_activity_at: Instant,
    /// Session-only safety toggle (always starts `false`, matching Patrimonio).
    pub session_delete_enabled: bool,
    pub update_check: Option<UpdateCheckResult>,
    pub remote_update: Option<RemoteReleaseInfo>,
    pub update_error: Option<String>,
    pub active_page: PageId,
    pub installing_yt_dlp: bool,
    pub uploading_media: bool,
    pub compressing_media: bool,

    pub preview: PreviewState,
    pub vault_ui: VaultUiState,
    pub library_ui: LibraryUiState,
    pub download_ui: DownloadUiState,
    pub edit_ui: EditVideoUiState,
    pub split_ui: Split60UiState,
    pub active_modal: Option<ActiveModal>,
    pub modal_inputs: ModalInputs,
    pub history_entries: Vec<HistoryEntry>,
    pub history_filter: String,
    pub mcp_server: Option<McpHttpServer>,

    _cat_input_sub: Subscription,
    _manage_cat_input_sub: Subscription,
    _video_pump_task: Option<Task<()>>,
    _audio_pump_task: Option<Task<()>>,
    _download_poll_task: Option<Task<()>>,
    _update_poll_task: Option<Task<()>>,
    _idle_logout_task: Option<Task<()>>,
    _display_poll_task: Option<Task<()>>,
}

impl EventEmitter<LogoutRequested> for DoClipApp {}

impl DoClipApp {
    pub fn new(
        backend: DesktopBackend,
        session: AuthSession,
        auth_enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let snapshot = backend.load_snapshot().unwrap_or_default();
        let history_entries = backend.list_history(200, None).unwrap_or_default();
        let tools = backend.discover_tools();
        let prefs = backend.load_prefs().unwrap_or_default();
        let dark = prefs.theme != "light";
        let lang = Lang::from_code(&prefs.lang);
        let side_min = prefs.side_min;
        let zoom_pct = normalize_zoom_pct(prefs.zoom_pct);
        let fullscreen = prefs.fullscreen;
        let auto_upgrade = prefs.auto_upgrade;
        let auto_logout_mins = normalize_auto_logout_mins(prefs.auto_logout_mins);
        let display_profile = detect_primary_monitor().to_display_profile();

        apply_theme_and_zoom(dark, zoom_pct, display_profile, window, cx);
        if fullscreen != window.is_fullscreen() {
            window.toggle_fullscreen();
        }

        let mut preview = PreviewState::default();
        if let Some(first) = snapshot.assets.first().cloned() {
            preview.set_asset(first);
        }

        let vault_ui = VaultUiState::new(window, cx);
        let library_ui = LibraryUiState::new(window, cx);
        let download_ui = DownloadUiState::new(window, cx);
        let edit_ui = EditVideoUiState::new(window, cx);
        let split_ui = Split60UiState::new(window, cx);
        let modal_inputs = ModalInputs::new(window, cx);

        // Live UPPERCASE + alphanumeric-only enforcement while typing category name
        let cat_input_sub = cx.subscribe_in(
            &modal_inputs.category_name_input,
            window,
            |this, input, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let cur = input.read(cx).value().to_string();
                    let filtered: String =
                        cur.chars()
                            .filter_map(|ch| {
                                if ch.is_ascii_alphanumeric() || ch == ' ' {
                                    Some(ch.to_ascii_uppercase())
                                } else {
                                    match ch {
                                        'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã'
                                        | 'Ä' => Some('A'),
                                        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => {
                                            Some('E')
                                        }
                                        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => {
                                            Some('I')
                                        }
                                        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ'
                                        | 'Ö' => Some('O'),
                                        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => {
                                            Some('U')
                                        }
                                        'ç' | 'Ç' => Some('C'),
                                        'ñ' | 'Ñ' => Some('N'),
                                        _ => None,
                                    }
                                }
                            })
                            .take(48)
                            .collect();
                    if filtered != cur {
                        input.update(cx, |state, cx| state.set_value(filtered, window, cx));
                    }
                    let _ = this;
                    cx.notify();
                }
            },
        );

        let manage_cat_input_sub = cx.subscribe_in(
            &modal_inputs.manage_category_name_input,
            window,
            |this, input, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let cur = input.read(cx).value().to_string();
                    let filtered: String =
                        cur.chars()
                            .filter_map(|ch| {
                                if ch.is_ascii_alphanumeric() || ch == ' ' {
                                    Some(ch.to_ascii_uppercase())
                                } else {
                                    match ch {
                                        'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã'
                                        | 'Ä' => Some('A'),
                                        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => {
                                            Some('E')
                                        }
                                        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => {
                                            Some('I')
                                        }
                                        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ'
                                        | 'Ö' => Some('O'),
                                        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => {
                                            Some('U')
                                        }
                                        'ç' | 'Ç' => Some('C'),
                                        'ñ' | 'Ñ' => Some('N'),
                                        _ => None,
                                    }
                                }
                            })
                            .take(48)
                            .collect();
                    if filtered != cur {
                        input.update(cx, |state, cx| state.set_value(filtered, window, cx));
                    }
                    let _ = this;
                    cx.notify();
                }
            },
        );

        let mut app = Self {
            backend,
            snapshot,
            tools,
            session,
            auth_enabled,
            dark,
            lang,
            side_min,
            zoom_pct,
            display_profile,
            fullscreen,
            auto_upgrade,
            auto_logout_mins,
            auto_logout_dropdown_open: false,
            last_activity_at: Instant::now(),
            session_delete_enabled: false,
            update_check: None,
            remote_update: None,
            update_error: None,
            active_page: PageId::Vault,
            installing_yt_dlp: false,
            uploading_media: false,
            compressing_media: false,
            preview,
            vault_ui,
            library_ui,
            download_ui,
            edit_ui,
            split_ui,
            active_modal: None,
            modal_inputs,
            history_entries,
            history_filter: "all".into(),
            mcp_server: None,
            _cat_input_sub: cat_input_sub,
            _manage_cat_input_sub: manage_cat_input_sub,
            _video_pump_task: None,
            _audio_pump_task: None,
            _download_poll_task: None,
            _update_poll_task: None,
            _idle_logout_task: None,
            _display_poll_task: None,
        };
        app.start_auto_upgrade_monitor(cx);
        app.start_idle_logout_monitor(cx);
        app.start_display_monitor(window, cx);
        app
    }

    /// Watches monitor dimensions in the background so switching displays or resolution
    /// automatically re-adapts the UI tier, sidebar width, panel proportions, and font size.
    fn start_display_monitor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let task = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(5)).await;
                let detected = cx
                    .background_executor()
                    .spawn(async move { detect_primary_monitor() })
                    .await;
                let keep_going = this
                    .update_in(cx, |app, window, cx| {
                        let vp = window.viewport_size();
                        let vp_w = f32::from(vp.width).round().max(800.0) as u32;
                        let vp_h = f32::from(vp.height).round().max(600.0) as u32;
                        let eff_w = vp_w.min(detected.screen_width);
                        let eff_h = vp_h.min(detected.screen_height);
                        let next = DisplayProfile::for_resolution(eff_w, eff_h);
                        if next.tier != app.display_profile.tier
                            || (next.base_font_px - app.display_profile.base_font_px).abs() > 0.1
                        {
                            app.display_profile = next;
                            apply_theme_and_zoom(app.dark, app.zoom_pct, next, window, cx);
                            cx.notify();
                        }
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        });
        self._display_poll_task = Some(task);
    }

    pub fn reload_snapshot(&mut self) {
        if let Ok(snap) = self.backend.load_snapshot() {
            self.snapshot = snap;
        }
        self.refresh_history();
        self.tools = self.backend.discover_tools();
    }

    pub fn refresh_history(&mut self) {
        if let Ok(entries) = self.backend.list_history(200, None) {
            self.history_entries = entries;
        }
    }

    pub fn toggle_mcp_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(server) = self.mcp_server.take() {
            server.stop();
            self.toast_success("Local HTTP MCP server stopped.", window, cx);
            return;
        }
        match McpHttpServer::start(self.backend.clone(), DEFAULT_MCP_HTTP_PORT) {
            Ok(server) => {
                let url = server.endpoint_url();
                self.mcp_server = Some(server);
                self.toast_success(
                    format!("Local HTTP MCP server running at {url}"),
                    window,
                    cx,
                );
            }
            Err(err) => self.toast_error(err, window, cx),
        }
    }

    fn persist_prefs(&self) {
        let mut prefs = self.backend.load_prefs().unwrap_or_default();
        prefs.theme = if self.dark {
            "dark".into()
        } else {
            "light".into()
        };
        prefs.lang = self.lang.code().to_string();
        prefs.side_min = self.side_min;
        prefs.zoom_pct = normalize_zoom_pct(self.zoom_pct);
        prefs.fullscreen = self.fullscreen;
        prefs.auto_upgrade = self.auto_upgrade;
        prefs.auto_logout_mins = normalize_auto_logout_mins(self.auto_logout_mins);
        let _ = self.backend.save_prefs(&prefs);
    }

    // Task 1: Top-right floating Toast Notifications (no fixed inline alerts!)
    pub fn toast_success(
        &mut self,
        msg: impl Into<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.push_notification(Notification::success(msg.into()), cx);
        cx.notify();
    }

    pub fn toast_error(
        &mut self,
        msg: impl Into<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.push_notification(Notification::error(msg.into()), cx);
        cx.notify();
    }

    pub fn toast_warning(
        &mut self,
        msg: impl Into<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.push_notification(Notification::warning(msg.into()), cx);
        cx.notify();
    }

    pub fn set_language(&mut self, lang: Lang, window: &mut Window, cx: &mut Context<Self>) {
        self.lang = lang;
        self.persist_prefs();
        self.toast_success(format!("Language: {}", lang.label()), window, cx);
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.side_min = !self.side_min;
        self.persist_prefs();
        cx.notify();
    }

    pub fn open_create_category_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.snapshot.categories.len() >= MAX_CATEGORIES {
            self.toast_warning(
                format!("Category limit reached ({MAX_CATEGORIES} maximum)."),
                window,
                cx,
            );
            return;
        }
        self.modal_inputs
            .category_name_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.active_modal = Some(ActiveModal::CategoryForm);
        cx.notify();
    }

    pub fn open_manage_library_modal(
        &mut self,
        tab: ManageTab,
        preselect_vault: Option<i64>,
        preselect_category: Option<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selected_vault_id =
            preselect_vault.or_else(|| self.snapshot.vaults.first().map(|v| v.id));
        let target_vault_id = selected_vault_id.and_then(|sv| {
            self.snapshot
                .vaults
                .iter()
                .find(|v| v.id != sv)
                .map(|v| v.id)
        });
        if let Some(vault) =
            selected_vault_id.and_then(|vid| self.snapshot.vaults.iter().find(|v| v.id == vid))
        {
            let leaf = vault
                .name
                .rsplit('/')
                .next()
                .unwrap_or(&vault.name)
                .to_string();
            let desc = vault.description.clone();
            self.modal_inputs
                .manage_vault_name_input
                .update(cx, |s, cx| s.set_value(leaf, window, cx));
            self.modal_inputs
                .manage_vault_desc_input
                .update(cx, |s, cx| s.set_value(desc, window, cx));
        }

        let selected_category_id =
            preselect_category.or_else(|| self.snapshot.categories.first().map(|c| c.id));
        let target_category_id = selected_category_id.and_then(|sc| {
            self.snapshot
                .categories
                .iter()
                .find(|c| c.id != sc)
                .map(|c| c.id)
        });
        if let Some(cat) = selected_category_id
            .and_then(|cid| self.snapshot.categories.iter().find(|c| c.id == cid))
        {
            let cname = cat.name.clone();
            self.modal_inputs
                .manage_category_name_input
                .update(cx, |s, cx| s.set_value(cname, window, cx));
        }

        self.active_modal = Some(ActiveModal::ManageLibrary {
            tab,
            selected_vault_id,
            target_vault_id,
            also_delete_disk: false,
            selected_category_id,
            target_category_id,
        });
        cx.notify();
    }

    /// Picks a `cookies.txt` file on a dedicated OS thread so Win32 COM never re-enters GPUI.
    pub fn pick_cookies_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("doclip-pick-cookies".into())
            .spawn(move || {
                let picked = rfd::FileDialog::new()
                    .add_filter("Cookies (.txt)", &["txt"])
                    .set_title("Select Netscape cookies.txt for yt-dlp (Reddit / social auth)")
                    .pick_file();
                let _ = tx.send(picked);
            })
            .ok();

        cx.spawn_in(window, async move |this, cx| {
            let picked = cx
                .background_executor()
                .spawn(async move { rx.recv().ok().flatten() })
                .await;
            let Some(path) = picked else {
                return;
            };
            let _ = this.update_in(cx, |app, window, cx| {
                let path_str = path.display().to_string();
                let mut prefs = app.backend.load_prefs().unwrap_or_default();
                prefs.yt_dlp_cookies_file = path_str.clone();
                prefs.yt_dlp_cookies_browser.clear();
                let _ = app.backend.save_prefs(&prefs);
                app.tools = app.backend.discover_tools();
                app.toast_success(format!("Cookies file configured: {path_str}"), window, cx);
            });
        })
        .detach();
    }

    pub fn set_cookies_browser(
        &mut self,
        browser: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut prefs = self.backend.load_prefs().unwrap_or_default();
        prefs.yt_dlp_cookies_browser = browser.to_string();
        prefs.yt_dlp_cookies_file.clear();
        let _ = self.backend.save_prefs(&prefs);
        self.tools = self.backend.discover_tools();
        self.toast_success(
            format!("Browser cookies enabled for yt-dlp: {browser}"),
            window,
            cx,
        );
    }

    pub fn clear_cookies(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut prefs = self.backend.load_prefs().unwrap_or_default();
        prefs.yt_dlp_cookies_browser.clear();
        prefs.yt_dlp_cookies_file.clear();
        let _ = self.backend.save_prefs(&prefs);
        self.tools = self.backend.discover_tools();
        self.toast_success("Cookies cleared.", window, cx);
    }

    pub fn toggle_session_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.session_delete_enabled = !self.session_delete_enabled;
        if self.session_delete_enabled {
            self.toast_warning("Deletion ENABLED for this session only.", window, cx);
        } else {
            self.toast_success(
                "Deletion DISABLED for this session (protected).",
                window,
                cx,
            );
        }
    }

    /// Starts the background GitHub Releases (`latest`) monitor:
    /// checks immediately at session start and re-checks every 1 hour while `auto_upgrade` is enabled.
    pub fn start_auto_upgrade_monitor(&mut self, cx: &mut Context<Self>) {
        let task = cx.spawn(async move |this, cx| {
            loop {
                let should_check = this
                    .read_with(cx, |app, _| app.auto_upgrade)
                    .unwrap_or(false);
                if should_check {
                    let (tx, rx) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let res = updater::check_github_latest_release_for_current();
                        let _ = tx.send(res);
                    });
                    let mut result = None;
                    for _ in 0..80 {
                        if let Ok(r) = rx.try_recv() {
                            result = Some(r);
                            break;
                        }
                        cx.background_executor()
                            .timer(Duration::from_millis(150))
                            .await;
                    }
                    if let Some(Ok(remote_opt)) = result {
                        let _ = this.update(cx, |app, cx| {
                            app.remote_update = remote_opt;
                            cx.notify();
                        });
                    }
                }
                cx.background_executor()
                    .timer(Duration::from_secs(AUTO_UPGRADE_CHECK_INTERVAL_SECS))
                    .await;
            }
        });
        self._update_poll_task = Some(task);
    }

    /// Starts the background inactivity watchdog that emits `LogoutRequested` after `auto_logout_mins`.
    pub fn start_idle_logout_monitor(&mut self, cx: &mut Context<Self>) {
        let task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(10))
                    .await;
                let should_logout = this
                    .read_with(cx, |app, _| {
                        app.auth_enabled
                            && app.auto_logout_mins > 0
                            && app.last_activity_at.elapsed()
                                >= Duration::from_secs(u64::from(app.auto_logout_mins) * 60)
                    })
                    .unwrap_or(false);
                if should_logout {
                    let _ = this.update(cx, |app, cx| {
                        app.preview.clear();
                        cx.emit(LogoutRequested);
                    });
                    break;
                }
            }
        });
        self._idle_logout_task = Some(task);
    }

    pub fn set_auto_logout_mins(&mut self, mins: u32, window: &mut Window, cx: &mut Context<Self>) {
        let normalized = normalize_auto_logout_mins(mins);
        self.auto_logout_mins = normalized;
        self.auto_logout_dropdown_open = false;
        self.last_activity_at = Instant::now();
        self.persist_prefs();
        let label = match normalized {
            0 => tr(self.lang, "cfg.auto_logout_never"),
            5 => tr(self.lang, "cfg.auto_logout_5m"),
            15 => tr(self.lang, "cfg.auto_logout_15m"),
            30 => tr(self.lang, "cfg.auto_logout_30m"),
            _ => tr(self.lang, "cfg.auto_logout_60m"),
        };
        self.toast_success(
            format!("{}: {label}", tr(self.lang, "cfg.auto_logout_title")),
            window,
            cx,
        );
    }

    pub fn toggle_auto_upgrade(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.auto_upgrade = !self.auto_upgrade;
        self.persist_prefs();
        if self.auto_upgrade {
            self.start_auto_upgrade_monitor(cx);
        } else {
            self.remote_update = None;
            self._update_poll_task = None;
        }
        let msg = if self.auto_upgrade {
            "Auto-upgrade enabled (checks GitHub Releases on startup and every 1 hour)."
        } else {
            "Auto-upgrade disabled."
        };
        self.toast_success(msg, window, cx);
    }

    pub fn trigger_remote_upgrade(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(UpdateCheckResult::Available(local)) = self.update_check.clone() {
            self.apply_local_update(local, window, cx);
            return;
        }
        let url = self
            .remote_update
            .as_ref()
            .map(|r| {
                if !r.download_url.is_empty() {
                    r.download_url.clone()
                } else {
                    r.html_url.clone()
                }
            })
            .unwrap_or_else(|| crate::domain::GITHUB_LATEST_RELEASE_PAGE_URL.to_string());
        match updater::open_release_upgrade_url(&url) {
            Ok(()) => self.toast_success(
                "Opening GitHub Releases to download the latest DoClip version...",
                window,
                cx,
            ),
            Err(err) => self.toast_error(err, window, cx),
        }
    }

    pub fn check_for_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match updater::check_github_latest_release_for_current() {
            Ok(Some(remote)) => {
                let tag = remote.tag_name.clone();
                self.remote_update = Some(remote);
                self.update_error = None;
                self.toast_success(
                    format!("New release available on GitHub: {tag}."),
                    window,
                    cx,
                );
            }
            Ok(None) => {
                self.remote_update = None;
            }
            Err(err) => {
                self.update_error = Some(err);
            }
        }

        match updater::check_for_update() {
            Ok(result) => {
                let cleanup = updater::cleanup_obsolete_builds_for_result(&result);
                let cleanup_note = match cleanup.removed_files.len() {
                    0 => String::new(),
                    1 => " 1 old binary removed.".to_string(),
                    n => format!(" {n} old binaries removed."),
                };
                if self.remote_update.is_none() {
                    self.update_error = None;
                    let msg = match &result {
                        UpdateCheckResult::Available(u) => format!(
                            "New local build found: {} (Build {}).{}",
                            u.file_name, u.build_display, cleanup_note
                        ),
                        UpdateCheckResult::UpToDate {
                            current_display, ..
                        } => format!(
                            "Up to date (v{} · Build {current_display}).{cleanup_note}",
                            crate::VERSION
                        ),
                    };
                    self.toast_success(msg, window, cx);
                }
                self.update_check = Some(result);
            }
            Err(err) => {
                if self.remote_update.is_none() {
                    self.update_error = Some(err.clone());
                    self.toast_error(format!("Update check failed: {err}"), window, cx);
                }
            }
        }
        cx.notify();
    }

    pub fn apply_local_update(
        &mut self,
        update: LocalUpdate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match updater::launch_upgrade(&update, None) {
            Ok(()) => {
                cx.quit();
            }
            Err(err) => {
                self.update_error = Some(err.clone());
                self.toast_error(format!("Upgrade failed: {err}"), window, cx);
            }
        }
    }

    pub fn toggle_fullscreen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = !window.is_fullscreen();
        window.toggle_fullscreen();
        self.fullscreen = next;
        self.persist_prefs();
        cx.notify();
    }

    pub fn set_zoom_pct(&mut self, zoom_pct: u16, window: &mut Window, cx: &mut Context<Self>) {
        let normalized = normalize_zoom_pct(zoom_pct);
        self.zoom_pct = normalized;
        apply_theme_and_zoom(self.dark, normalized, self.display_profile, window, cx);
        self.persist_prefs();
        self.toast_success(format!("Zoom: {normalized}%"), window, cx);
    }

    pub fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dark = !self.dark;
        apply_theme_and_zoom(self.dark, self.zoom_pct, self.display_profile, window, cx);
        self.persist_prefs();
        cx.notify();
    }

    pub fn open_create_vault_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.vault_ui
            .vault_name_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.vault_ui
            .vault_desc_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.active_modal = Some(ActiveModal::VaultForm {
            editing_vault_id: None,
            parent_vault_id: None,
        });
        cx.notify();
    }

    pub fn open_edit_vault_modal(
        &mut self,
        vault: VaultFolder,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.vault_ui
            .vault_name_input
            .update(cx, |s, cx| s.set_value(vault.name, window, cx));
        self.vault_ui
            .vault_desc_input
            .update(cx, |s, cx| s.set_value(vault.description, window, cx));
        self.active_modal = Some(ActiveModal::VaultForm {
            editing_vault_id: Some(vault.id),
            parent_vault_id: None,
        });
        cx.notify();
    }

    pub fn open_edit_asset_modal(
        &mut self,
        asset: MediaAsset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stem = PathBuf::from(&asset.file_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&asset.title)
            .to_string();
        self.modal_inputs
            .asset_name_input
            .update(cx, |s, cx| s.set_value(stem, window, cx));
        self.active_modal = Some(ActiveModal::AssetEdit {
            asset_id: asset.id,
            selected_category_id: asset.category_id,
            selected_vault_id: asset.vault_id,
        });
        cx.notify();
    }

    /// Extracts `.mp3` audio from the currently previewed video directly into `<vault>/audio/`.
    pub fn extract_preview_audio_mp3(
        &mut self,
        asset_id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.preview.extracting_mp3 {
            return;
        }
        self.preview.extracting_mp3 = true;
        cx.notify();
        let backend = self.backend.clone();

        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { backend.extract_asset_audio_mp3(asset_id) })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                app.preview.extracting_mp3 = false;
                match result {
                    Ok(mp3) => {
                        app.reload_snapshot();
                        app.toast_success(
                            format!(
                                "MP3 saved to audio/: {} ({})",
                                mp3.file_name,
                                format_bytes(mp3.size_bytes)
                            ),
                            window,
                            cx,
                        );
                    }
                    Err(err) => app.toast_error(err, window, cx),
                }
            });
        })
        .detach();
    }

    /// Switches to another sidebar section, stopping active media streams and clearing
    /// the current video/audio preview context so clips do not bleed across screens.
    pub fn navigate_to(&mut self, page: PageId, window: &mut Window, cx: &mut Context<Self>) {
        self.last_activity_at = Instant::now();
        if self.active_page != page {
            self.stop_video_player(window, cx);
            self.preview.clear();
            self.vault_ui.open_dropdown = None;
            self.download_ui.open_dropdown = None;
            if !self.edit_ui.busy {
                self.edit_ui.selected_asset_id = None;
                self.edit_ui.local_file = None;
                self.edit_ui.local_duration = 0.0;
                self.edit_ui.local_width = 0;
                self.edit_ui.local_height = 0;
                self.edit_ui.crop_box = None;
                self.edit_ui.crop_drag = None;
                self.edit_ui.trim_drag = None;
            }
            if !self.split_ui.busy {
                self.split_ui.selected_asset_id = None;
                self.split_ui.local_file = None;
                self.split_ui.local_duration = 0.0;
            }
            self.active_page = page;
        }
        if page == PageId::History {
            self.reload_snapshot();
        }
        if page == PageId::Library && self.preview.asset.is_none() {
            let first = self
                .snapshot
                .assets
                .iter()
                .find(|a| {
                    self.library_ui
                        .selected_vault_id
                        .is_none_or(|vid| a.vault_id == vid)
                })
                .cloned();
            if let Some(asset) = first {
                self.preview.set_asset(asset);
            }
        }
        cx.notify();
    }

    /// Plays an existing asset referenced by a History row directly inside the History screen.
    pub fn play_history_asset(
        &mut self,
        asset_id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut found = self
            .snapshot
            .assets
            .iter()
            .find(|a| a.id == asset_id)
            .cloned();
        if found.is_none() {
            self.reload_snapshot();
            found = self
                .snapshot
                .assets
                .iter()
                .find(|a| a.id == asset_id)
                .cloned();
        }
        let Some(asset) = found else {
            self.refresh_history();
            self.toast_warning("Asset was deleted or is no longer available.", window, cx);
            return;
        };
        if !std::path::Path::new(&asset.file_path).is_file() {
            self.refresh_history();
            self.toast_warning("Media file no longer exists on disk.", window, cx);
            return;
        }
        self.select_and_play_asset(asset, window, cx);
    }

    /// Navigates to the Home/Vault screen filtered to the asset's folder and selects that asset.
    pub fn view_history_asset_in_folder(
        &mut self,
        asset_id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reload_snapshot();
        let Some(asset) = self
            .snapshot
            .assets
            .iter()
            .find(|a| a.id == asset_id)
            .cloned()
        else {
            self.toast_warning("Asset was deleted or is no longer available.", window, cx);
            return;
        };
        if !std::path::Path::new(&asset.file_path).is_file() {
            self.toast_warning("Media file no longer exists on disk.", window, cx);
            return;
        }
        self.stop_video_player(window, cx);
        self.vault_ui.open_dropdown = None;
        self.download_ui.open_dropdown = None;
        self.vault_ui.selected_vault_id = Some(asset.vault_id);
        self.vault_ui.selected_category_id = None;
        self.vault_ui.format_filter = "all".into();
        self.vault_ui
            .search_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.active_page = PageId::Vault;
        self.preview.set_asset(asset);
        cx.notify();
    }

    /// Stops any live video or audio decoder stream and frees cached GPU textures.
    pub fn stop_video_player(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self._video_pump_task = None;
        self._audio_pump_task = None;
        self.preview.stop_stream();
        if let Some(old_frame) = self.preview.live_frame.take() {
            let _ = window.drop_image(old_frame);
        }
        cx.notify();
    }

    /// Loads an asset into the inline player and starts smooth playback immediately (.mp4 or .mp3).
    pub fn select_and_play_asset(
        &mut self,
        asset: MediaAsset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stop_video_player(window, cx);
        let is_video = !asset.format.eq_ignore_ascii_case("mp3");
        self.preview.set_asset(asset);
        if is_video {
            self.start_live_video_stream(0.0, window, cx);
        } else {
            self.start_live_audio_stream(0.0, window, cx);
        }
    }

    fn start_live_audio_stream(
        &mut self,
        start_secs: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self._audio_pump_task = None;
        self.preview.stop_stream();
        let Some(audio_path) = self.preview.active_path() else {
            return;
        };
        if !self.preview.is_audio() || !audio_path.is_file() {
            cx.notify();
            return;
        }
        let Some(ffmpeg) = self.tools.ffmpeg.clone() else {
            self.toast_error(
                "FFmpeg not found for inline MP3 audio playback.",
                window,
                cx,
            );
            return;
        };

        let speed = self.preview.speed;
        let effective_vol = if self.preview.muted {
            0
        } else {
            self.preview.volume_pct
        };
        let player = LiveAudioPlayer::start(ffmpeg, audio_path, start_secs, speed, effective_vol);
        self.preview.audio_player = Some(player);
        self.preview.playing = true;
        self.preview.current_secs = start_secs.max(0.0);

        let task = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let keep_going = this
                    .update_in(cx, |app, window, cx| {
                        let Some(player) = &app.preview.audio_player else {
                            return false;
                        };
                        let dur = app.preview.active_duration();
                        let pos = player.current_secs();
                        let notice = player.take_notice();
                        let error = player.take_error();
                        let ended = player.is_ended();
                        app.preview.current_secs = if dur > 0.0 { pos.min(dur) } else { pos };
                        if let Some(notice) = notice {
                            app.toast_warning(notice, window, cx);
                        }
                        if let Some(err) = error {
                            app.preview.stop_stream();
                            app.toast_error(err, window, cx);
                            return false;
                        }
                        if ended {
                            app.preview.playing = false;
                            app.preview.audio_player = None;
                            cx.notify();
                            return false;
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        });
        self._audio_pump_task = Some(task);
        cx.notify();
    }

    pub fn toggle_audio_play_pause(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(player) = &self.preview.audio_player {
            let next_paused = !player.is_paused();
            player.set_paused(next_paused);
            self.preview.playing = !next_paused;
            cx.notify();
        } else {
            let dur = self.preview.active_duration();
            let start = if dur > 0.0 && self.preview.current_secs >= (dur - 0.5).max(0.0) {
                0.0
            } else {
                self.preview.current_secs
            };
            self.start_live_audio_stream(start, window, cx);
        }
    }

    pub fn seek_audio_to(&mut self, target_secs: f64, window: &mut Window, cx: &mut Context<Self>) {
        let clamped = target_secs.max(0.0);
        self.preview.current_secs = clamped;
        self.start_live_audio_stream(clamped, window, cx);
    }

    pub fn set_audio_volume(&mut self, pct: u32, cx: &mut Context<Self>) {
        let clamped = pct.min(100);
        self.preview.volume_pct = clamped;
        self.preview.muted = clamped == 0;
        if let Some(player) = &self.preview.audio_player {
            player.set_volume_pct(clamped);
        }
        cx.notify();
    }

    pub fn toggle_audio_mute(&mut self, cx: &mut Context<Self>) {
        self.preview.muted = !self.preview.muted;
        let effective = if self.preview.muted {
            0
        } else {
            self.preview.volume_pct
        };
        if let Some(player) = &self.preview.audio_player {
            player.set_volume_pct(effective);
        }
        cx.notify();
    }

    pub fn set_audio_speed(&mut self, speed: f32, window: &mut Window, cx: &mut Context<Self>) {
        let clamped = speed.clamp(0.5, 2.0);
        self.preview.speed = clamped;
        if self.preview.audio_player.is_some() {
            let pos = self.preview.current_secs;
            self.start_live_audio_stream(pos, window, cx);
        } else {
            cx.notify();
        }
    }

    fn start_live_video_stream(
        &mut self,
        start_secs: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self._video_pump_task = None;
        self._audio_pump_task = None;
        self.preview.stop_stream();
        let Some(video_path) = self.preview.active_path() else {
            return;
        };
        if self.preview.is_audio() || !video_path.is_file() {
            cx.notify();
            return;
        }
        let Some(ffmpeg) = self.tools.ffmpeg.clone() else {
            self.toast_error("FFmpeg not found for inline video playback.", window, cx);
            return;
        };

        let (src_w, src_h) = self.preview.active_dimensions();
        let speed = self.preview.speed;
        let effective_vol = if self.preview.muted {
            0
        } else {
            self.preview.volume_pct
        };
        // Start synchronized video frames + live MP4 audio playback together (Task 4)
        let stream = LiveVideoStream::start(
            ffmpeg.clone(),
            video_path.clone(),
            start_secs,
            src_w,
            src_h,
            speed,
        );
        let audio = LiveAudioPlayer::start(ffmpeg, video_path, start_secs, speed, effective_vol);
        self.preview.stream = Some(stream);
        self.preview.audio_player = Some(audio);
        self.preview.playing = true;
        self.preview.current_secs = start_secs.max(0.0);
        self.preview.live_seq = 0;

        let task = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(33))
                    .await;
                let keep_going = this
                    .update_in(cx, |app, window, cx| {
                        let Some(stream) = &app.preview.stream else {
                            return false;
                        };
                        let (frame_opt, ended, err_opt) = stream.poll_frame(app.preview.live_seq);
                        if let Some(frame) = frame_opt {
                            app.preview.live_seq = frame.seq;
                            app.preview.current_secs = frame.timestamp_secs;
                            if let Some(old) = app.preview.live_frame.replace(frame.image) {
                                let _ = window.drop_image(old);
                            }
                            if app.active_page == PageId::EditVideo
                                && app.edit_ui.trim_drag.is_none()
                                && let Some((trim_start, trim_end)) = app.edit_trim_window(cx)
                                && app.preview.current_secs >= trim_end
                            {
                                app.start_live_video_stream(trim_start, window, cx);
                                return false;
                            }
                            cx.notify();
                        }
                        if let Some(err) = err_opt {
                            app.preview.stop_stream();
                            app.toast_error(err, window, cx);
                            return false;
                        }
                        if ended {
                            if app.active_page == PageId::EditVideo
                                && app.edit_ui.trim_drag.is_none()
                                && let Some((trim_start, _)) = app.edit_trim_window(cx)
                            {
                                app.start_live_video_stream(trim_start, window, cx);
                                return false;
                            }
                            app.preview.stop_stream();
                            cx.notify();
                            return false;
                        }
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        });
        self._video_pump_task = Some(task);
        cx.notify();
    }

    pub fn toggle_video_play_pause(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(stream) = &self.preview.stream {
            let next_paused = !stream.is_paused();
            stream.set_paused(next_paused);
            if let Some(audio) = &self.preview.audio_player {
                audio.set_paused(next_paused);
            }
            self.preview.playing = !next_paused;
            cx.notify();
        } else {
            let dur = self.preview.active_duration();
            let start = if dur > 0.0 && self.preview.current_secs >= (dur - 0.5).max(0.0) {
                0.0
            } else {
                self.preview.current_secs
            };
            self.start_live_video_stream(start, window, cx);
        }
    }

    pub fn seek_video_to(&mut self, target_secs: f64, window: &mut Window, cx: &mut Context<Self>) {
        let clamped = target_secs.max(0.0);
        self.preview.current_secs = clamped;
        self.start_live_video_stream(clamped, window, cx);
    }

    pub fn set_video_speed(&mut self, speed: f32, window: &mut Window, cx: &mut Context<Self>) {
        let clamped = speed.clamp(0.5, 2.0);
        self.preview.speed = clamped;
        if self.preview.stream.is_some() {
            let pos = self.preview.current_secs;
            self.start_live_video_stream(pos, window, cx);
        } else {
            cx.notify();
        }
    }

    pub fn cycle_video_speed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let speeds = crate::domain::PLAYBACK_SPEEDS;
        let cur = self.preview.speed;
        let idx = speeds
            .iter()
            .position(|&s| (s - cur).abs() < 0.05)
            .unwrap_or(1);
        let next = speeds[(idx + 1) % speeds.len()];
        self.set_video_speed(next, window, cx);
    }

    pub fn install_yt_dlp(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.installing_yt_dlp {
            return;
        }
        self.installing_yt_dlp = true;
        self.toast_success("Downloading official yt-dlp.exe...", window, cx);

        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { media::install_yt_dlp_windows() })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                app.installing_yt_dlp = false;
                app.tools = app.backend.discover_tools();
                match result {
                    Ok(path) => app.toast_success(
                        format!("yt-dlp installed at {}", path.display()),
                        window,
                        cx,
                    ),
                    Err(err) => app.toast_error(err, window, cx),
                }
            });
        })
        .detach();
    }

    pub fn start_platform_download(
        &mut self,
        platform: MediaPlatform,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.download_ui.is_busy() {
            return;
        }
        let url = self.download_ui.url_input.read(cx).value().to_string();
        let custom_name = self.download_ui.name_input.read(cx).value().to_string();
        let format = self.download_ui.format;
        let Some(vault_id) = self
            .download_ui
            .target_vault_id
            .or_else(|| self.snapshot.vaults.first().map(|v| v.id))
        else {
            self.toast_error("Create a Vault folder before downloading.", window, cx);
            return;
        };
        let category_id = self
            .download_ui
            .target_category_id
            .or_else(|| self.snapshot.categories.first().map(|c| c.id));

        if let Err(err) = platform.validate_url(&url) {
            self.toast_error(err, window, cx);
            return;
        }
        if let Err(err) = validate_asset_name(&custom_name) {
            self.toast_warning(err, window, cx);
            return;
        }

        self.stop_video_player(window, cx);
        self.download_ui.stage = DownloadStage::FetchingPreview;
        cx.notify();

        let backend = self.backend.clone();
        let url_input = self.download_ui.url_input.clone();
        let name_input = self.download_ui.name_input.clone();
        let pct_x10 = Arc::new(AtomicU32::new(0));
        let pct_poll = Arc::clone(&pct_x10);
        let pct_worker = Arc::clone(&pct_x10);

        let task = cx.spawn_in(window, async move |this, cx| {
            let backend_probe = backend.clone();
            let url_probe = url.clone();
            let probe_res = cx
                .background_executor()
                .spawn(async move { backend_probe.probe_remote_url(platform, &url_probe) })
                .await;

            let probe = match probe_res {
                Ok(p) => p,
                Err(err) => {
                    let _ = this.update_in(cx, |app, window, cx| {
                        app.download_ui.stage = DownloadStage::Idle;
                        app.toast_error(err, window, cx);
                    });
                    return;
                }
            };

            let _ = this.update(cx, |app, cx| {
                app.preview.set_remote_preview(probe.clone());
                app.download_ui.stage = DownloadStage::Downloading { percent: 0.0 };
                cx.notify();
            });

            let done_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let done_bg = Arc::clone(&done_flag);
            let dl_future = cx.background_executor().spawn(async move {
                let res = backend.download_media_with_progress(
                    platform,
                    &url,
                    &custom_name,
                    format,
                    vault_id,
                    category_id,
                    Some(probe),
                    move |pct| {
                        let scaled = (pct.clamp(0.0, 100.0) * 10.0).round() as u32;
                        pct_worker.store(scaled, Ordering::Relaxed);
                    },
                );
                done_bg.store(true, Ordering::Relaxed);
                res
            });

            let poll_this = this.clone();
            let poll_done = Arc::clone(&done_flag);
            let poll_task = cx.spawn(async move |cx| {
                while !poll_done.load(Ordering::Relaxed) {
                    cx.background_executor()
                        .timer(Duration::from_millis(80))
                        .await;
                    let pct = (pct_poll.load(Ordering::Relaxed) as f32) / 10.0;
                    let _ = poll_this.update(cx, |app, cx| {
                        if matches!(app.download_ui.stage, DownloadStage::Downloading { .. }) {
                            app.download_ui.stage = DownloadStage::Downloading { percent: pct };
                            cx.notify();
                        }
                    });
                }
            });

            let result = dl_future.await;
            drop(poll_task);

            let _ = this.update_in(cx, |app, window, cx| {
                app.download_ui.stage = DownloadStage::Idle;
                match result {
                    Ok(asset) => {
                        let msg = format!(
                            "Download saved (100%): {} ({})",
                            asset.file_name,
                            format_bytes(asset.size_bytes)
                        );
                        app.select_and_play_asset(asset, window, cx);
                        app.reload_snapshot();
                        app.toast_success(msg, window, cx);
                        url_input.update(cx, |s, cx| s.set_value("", window, cx));
                        name_input.update(cx, |s, cx| s.set_value("", window, cx));
                    }
                    Err(err) => {
                        app.preview.remote_preview = None;
                        app.toast_error(err, window, cx);
                    }
                }
            });
        });
        self._download_poll_task = Some(task);
    }

    /// Returns the active `(start_secs, end_secs)` trim window in `EditVideo` when a clip is loaded.
    #[must_use]
    pub fn edit_trim_window(&self, cx: &Context<Self>) -> Option<(f64, f64)> {
        let total_dur = self.edit_ui.local_duration;
        if total_dur <= 0.1 {
            return None;
        }
        let start_raw = self.edit_ui.start_input.read(cx).value().to_string();
        let end_raw = self.edit_ui.end_input.read(cx).value().to_string();
        let start_s = parse_timestamp(&start_raw)
            .unwrap_or(0.0)
            .clamp(0.0, total_dur);
        let end_s = parse_timestamp(&end_raw)
            .unwrap_or(total_dur)
            .clamp(start_s, total_dur);
        (end_s > start_s + 0.1).then_some((start_s, end_s))
    }

    /// Updates both trim timestamp inputs from the interactive Trim Range bar.
    pub fn set_edit_trim_range(
        &mut self,
        start_secs: f64,
        end_secs: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start_str = format_duration(start_secs);
        let end_str = format_duration(end_secs);
        self.edit_ui
            .start_input
            .update(cx, |s, cx| s.set_value(start_str, window, cx));
        self.edit_ui
            .end_input
            .update(cx, |s, cx| s.set_value(end_str, window, cx));
        cx.notify();
    }

    /// Seeks and resumes live video preview inside the freshly adjusted trim window.
    pub fn sync_live_preview_after_trim(
        &mut self,
        mode: TrimDragMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((start_s, end_s)) = self.edit_trim_window(cx) else {
            return;
        };
        let target = match mode {
            TrimDragMode::Start | TrimDragMode::Window { .. } => start_s,
            TrimDragMode::End => (end_s - 2.0).max(start_s),
        };
        self.start_live_video_stream(target, window, cx);
    }

    pub fn select_edit_vault_asset(
        &mut self,
        asset: MediaAsset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit_ui.local_file = None;
        self.edit_ui.selected_asset_id = Some(asset.id);
        self.edit_ui.local_duration = asset.duration_secs;
        self.edit_ui.local_width = asset.width;
        self.edit_ui.local_height = asset.height;
        self.edit_ui.crop_box = None;
        self.edit_ui.crop_drag = None;
        self.edit_ui.trim_drag = None;
        let end_str = format_duration(asset.duration_secs);
        let default_out = format!("{}_edit", asset.title);
        self.edit_ui
            .start_input
            .update(cx, |s, cx| s.set_value("00:00", window, cx));
        self.edit_ui
            .end_input
            .update(cx, |s, cx| s.set_value(end_str, window, cx));
        self.edit_ui
            .output_name_input
            .update(cx, |s, cx| s.set_value(default_out, window, cx));
        self.select_and_play_asset(asset, window, cx);
    }

    /// Picks a local video for Edit Video on a dedicated OS thread (fixes Win32 COM GPUI crash).
    pub fn pick_edit_local_video(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("doclip-pick-edit-video".into())
            .spawn(move || {
                let picked = rfd::FileDialog::new()
                    .add_filter("Videos", &["mp4", "mov", "mkv", "webm"])
                    .set_title("Select local video to edit (max 10 min)")
                    .pick_file();
                let _ = tx.send(picked);
            })
            .ok();

        let backend = self.backend.clone();
        cx.spawn_in(window, async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let raw_path = rx.recv().ok().flatten()?;
                    let path = backend.archive_upload(&raw_path).unwrap_or(raw_path);
                    let probe = match backend.probe_local(&path) {
                        Ok(p) => p,
                        Err(err) => return Some(Err(err)),
                    };
                    if probe.duration_secs > 0.0
                        && let Err(err) = crate::domain::validate_duration(probe.duration_secs)
                    {
                        return Some(Err(err));
                    }
                    let frame = backend.extract_preview_frame(&path, 1.0, "edit_local");
                    Some(Ok((path, probe, frame)))
                })
                .await;

            let Some(outcome) = loaded else {
                return;
            };
            let _ = this.update_in(cx, |app, window, cx| match outcome {
                Ok((path, probe, frame)) => {
                    let stem = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("video")
                        .to_string();
                    app.edit_ui.local_file = Some(path.clone());
                    app.edit_ui.selected_asset_id = None;
                    app.edit_ui.local_duration = probe.duration_secs;
                    app.edit_ui.local_width = probe.width;
                    app.edit_ui.local_height = probe.height;
                    app.edit_ui.crop_box = None;
                    app.edit_ui.crop_drag = None;
                    app.edit_ui.trim_drag = None;
                    app.edit_ui.start_input.update(cx, |s, cx| {
                        s.set_value("00:00", window, cx);
                    });
                    app.edit_ui.end_input.update(cx, |s, cx| {
                        s.set_value(format_duration(probe.duration_secs), window, cx);
                    });
                    app.edit_ui.output_name_input.update(cx, |s, cx| {
                        s.set_value(format!("{stem}_edit"), window, cx);
                    });
                    app.stop_video_player(window, cx);
                    app.preview.set_local(LocalPreview {
                        path,
                        title: stem,
                        duration: probe.duration_secs,
                        size: probe.size_bytes,
                        width: probe.width,
                        height: probe.height,
                        frame,
                    });
                    app.start_live_video_stream(0.0, window, cx);
                }
                Err(err) => app.toast_error(err, window, cx),
            });
        })
        .detach();
    }

    pub fn apply_edit_crop_preset(
        &mut self,
        ratio_w: u32,
        ratio_h: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sw = self.edit_ui.local_width;
        let sh = self.edit_ui.local_height;
        if sw == 0 || sh == 0 {
            self.toast_warning("Select a video first to apply a crop preset.", window, cx);
            return;
        }
        let sw_f = sw as f32;
        let sh_f = sh as f32;
        let target_ratio = (ratio_w as f32) / (ratio_h as f32);
        let mut w = sw_f;
        let mut h = w / target_ratio;
        if h > sh_f {
            h = sh_f;
            w = h * target_ratio;
        }
        let norm_w = (w / sw_f).clamp(0.05, 1.0);
        let norm_h = (h / sh_f).clamp(0.05, 1.0);
        self.edit_ui.crop_box = Some(VisualCropBox {
            x: ((1.0 - norm_w) * 0.5).clamp(0.0, 0.95),
            y: ((1.0 - norm_h) * 0.5).clamp(0.0, 0.95),
            w: norm_w,
            h: norm_h,
        });
        cx.notify();
    }

    pub fn start_edit_video(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit_ui.busy {
            return;
        }
        let input_path: PathBuf = if let Some(local) = &self.edit_ui.local_file {
            local.clone()
        } else if let Some(aid) = self.edit_ui.selected_asset_id
            && let Some(a) = self.snapshot.assets.iter().find(|x| x.id == aid)
        {
            PathBuf::from(&a.file_path)
        } else {
            self.toast_warning("Select a Vault video or upload a file first.", window, cx);
            return;
        };

        let Some(vault_id) = self
            .edit_ui
            .target_vault_id
            .or_else(|| self.snapshot.vaults.first().map(|v| v.id))
        else {
            self.toast_error("Create a destination Vault folder first.", window, cx);
            return;
        };
        let category_id = self
            .edit_ui
            .target_category_id
            .or_else(|| self.snapshot.categories.first().map(|c| c.id));
        let output_name = self.edit_ui.output_name_input.read(cx).value().to_string();

        let start_str = self.edit_ui.start_input.read(cx).value().to_string();
        let end_str = self.edit_ui.end_input.read(cx).value().to_string();
        let src_dur = self.edit_ui.local_duration;

        let trim = if !start_str.trim().is_empty() || !end_str.trim().is_empty() {
            let start = if start_str.trim().is_empty() {
                0.0
            } else {
                match parse_timestamp(&start_str) {
                    Ok(v) => v,
                    Err(err) => {
                        self.toast_error(err, window, cx);
                        return;
                    }
                }
            };
            let end = if end_str.trim().is_empty() {
                src_dur
            } else {
                match parse_timestamp(&end_str) {
                    Ok(v) => v,
                    Err(err) => {
                        self.toast_error(err, window, cx);
                        return;
                    }
                }
            };
            match TrimRange::try_new(start, end, src_dur) {
                Ok(t) => Some(t),
                Err(err) => {
                    self.toast_error(err, window, cx);
                    return;
                }
            }
        } else {
            None
        };

        let crop = self
            .edit_ui
            .crop_box
            .and_then(|b| b.to_crop_rect(self.edit_ui.local_width, self.edit_ui.local_height));

        self.edit_ui.busy = true;
        cx.notify();
        let backend = self.backend.clone();

        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    backend.edit_video(input_path, output_name, vault_id, category_id, trim, crop)
                })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                app.edit_ui.busy = false;
                match result {
                    Ok(asset) => {
                        let msg = format!(
                            "Edited video saved: {} ({})",
                            asset.file_name,
                            format_bytes(asset.size_bytes)
                        );
                        app.select_and_play_asset(asset, window, cx);
                        app.reload_snapshot();
                        app.toast_success(msg, window, cx);
                    }
                    Err(err) => app.toast_error(err, window, cx),
                }
            });
        })
        .detach();
    }

    pub fn select_split_vault_asset(
        &mut self,
        asset: MediaAsset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.split_ui.local_file = None;
        self.split_ui.selected_asset_id = Some(asset.id);
        self.split_ui.local_duration = asset.duration_secs;
        self.split_ui.generated_clips.clear();
        self.split_ui
            .base_name_input
            .update(cx, |s, cx| s.set_value(asset.title.clone(), window, cx));
        self.select_and_play_asset(asset, window, cx);
    }

    /// Picks a local video for 60 Seconds Split on a dedicated OS thread (fixes Win32 COM GPUI crash).
    pub fn pick_split60_local_video(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("doclip-pick-split60-video".into())
            .spawn(move || {
                let picked = rfd::FileDialog::new()
                    .add_filter("Videos", &["mp4", "mov", "mkv", "webm"])
                    .set_title("Select local video (> 1 min, max 10 min) to split into 60s Reels")
                    .pick_file();
                let _ = tx.send(picked);
            })
            .ok();

        let backend = self.backend.clone();
        cx.spawn_in(window, async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let raw_path = rx.recv().ok().flatten()?;
                    let path = backend.archive_upload(&raw_path).unwrap_or(raw_path);
                    let probe = match backend.probe_local(&path) {
                        Ok(p) => p,
                        Err(err) => return Some(Err(err)),
                    };
                    let frame = backend.extract_preview_frame(&path, 1.0, "split_local");
                    Some(Ok((path, probe, frame)))
                })
                .await;

            let Some(outcome) = loaded else {
                return;
            };
            let _ = this.update_in(cx, |app, window, cx| match outcome {
                Ok((path, probe, frame)) => {
                    let stem = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("reels")
                        .to_string();
                    app.split_ui.local_file = Some(path.clone());
                    app.split_ui.selected_asset_id = None;
                    app.split_ui.local_duration = probe.duration_secs;
                    app.split_ui.generated_clips.clear();
                    app.split_ui
                        .base_name_input
                        .update(cx, |s, cx| s.set_value(stem.clone(), window, cx));
                    app.stop_video_player(window, cx);
                    app.preview.set_local(LocalPreview {
                        path,
                        title: stem,
                        duration: probe.duration_secs,
                        size: probe.size_bytes,
                        width: probe.width,
                        height: probe.height,
                        frame,
                    });
                    app.start_live_video_stream(0.0, window, cx);
                }
                Err(err) => app.toast_error(err, window, cx),
            });
        })
        .detach();
    }

    pub fn start_split60(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.split_ui.busy {
            return;
        }
        let input_path: PathBuf = if let Some(local) = &self.split_ui.local_file {
            local.clone()
        } else if let Some(aid) = self.split_ui.selected_asset_id
            && let Some(a) = self.snapshot.assets.iter().find(|x| x.id == aid)
        {
            PathBuf::from(&a.file_path)
        } else {
            self.toast_warning("Upload or select a video > 1 minute first.", window, cx);
            return;
        };
        let Some(vault_id) = self
            .split_ui
            .target_vault_id
            .or_else(|| self.snapshot.vaults.first().map(|v| v.id))
        else {
            self.toast_error("Create a destination Vault folder first.", window, cx);
            return;
        };
        let category_id = self
            .split_ui
            .target_category_id
            .or_else(|| self.snapshot.categories.first().map(|c| c.id));
        let base_name = self.split_ui.base_name_input.read(cx).value().to_string();

        self.split_ui.busy = true;
        cx.notify();
        let backend = self.backend.clone();

        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    backend.split_video_60s(input_path, base_name, vault_id, category_id)
                })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                app.split_ui.busy = false;
                match result {
                    Ok(clips) => {
                        let count = clips.len();
                        if let Some(first) = clips.first().cloned() {
                            app.select_and_play_asset(first, window, cx);
                        }
                        app.split_ui.generated_clips = clips;
                        app.reload_snapshot();
                        app.toast_success(
                            format!("{count} clips of 60s saved to Vault!"),
                            window,
                            cx,
                        );
                    }
                    Err(err) => app.toast_error(err, window, cx),
                }
            });
        })
        .detach();
    }
}

impl Render for DoClipApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Keep responsive layout synchronized with live viewport resize
        let vp = window.viewport_size();
        let vp_w = f32::from(vp.width).round() as u32;
        let vp_h = f32::from(vp.height).round() as u32;
        if vp_w >= 800 && vp_h >= 600 {
            let live_profile = DisplayProfile::for_resolution(vp_w, vp_h);
            if live_profile.tier != self.display_profile.tier {
                self.display_profile = live_profile;
                apply_theme_and_zoom(self.dark, self.zoom_pct, live_profile, window, cx);
            }
        }

        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let border = theme.border;
        let dark = self.dark;
        let lang = self.lang;
        let side_min = self.side_min;
        let active_page = self.active_page;
        let cfg_active = active_page == PageId::Configuracoes;
        let dp = self.display_profile;
        let compact = dp.is_compact();

        div()
            .relative()
            .size_full()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.last_activity_at = Instant::now();
                }),
            )
            .on_mouse_move(cx.listener(|this, _, _, _| {
                this.last_activity_at = Instant::now();
            }))
            .on_key_down(cx.listener(|this, _, _, _| {
                this.last_activity_at = Instant::now();
            }))
            .child(
                h_flex()
                    .size_full()
                    .bg(theme.background)
                    .text_color(theme.foreground)
                    // Collapsible Sidebar (~20% slimmer, responsive across all 10 monitor tiers)
                    .child(
                        v_flex()
                            .w(if side_min {
                                px(dp.sidebar_min_w)
                            } else {
                                px(dp.sidebar_w)
                            })
                            .h_full()
                            .flex_shrink_0()
                            .border_r_1()
                            .border_color(border)
                            .bg(theme.secondary)
                            .p_2()
                            .justify_between()
                            .child(
                                v_flex()
                                    .gap_3()
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .when(!side_min, |el| el.justify_between())
                                            .when(side_min, |el| {
                                                el.justify_center().flex_col().gap_2()
                                            })
                                            .px_1()
                                            .py_1()
                                            .child(
                                                h_flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(
                                                        img(LOGO_ASSET_PATH)
                                                            .size(px(32.))
                                                            .rounded_sm()
                                                            .object_fit(ObjectFit::Contain),
                                                    )
                                                    .when(!side_min, |el| {
                                                        el.child(
                                                            div()
                                                                .text_base()
                                                                .font_bold()
                                                                .child("DoClip"),
                                                        )
                                                    }),
                                            )
                                            .child(
                                                Button::new("btn-toggle-sidebar")
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(if side_min {
                                                        IconName::ChevronRight
                                                    } else {
                                                        IconName::ChevronLeft
                                                    })
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.toggle_sidebar(cx);
                                                    })),
                                            ),
                                    )
                                    .child(v_flex().gap_1().children(
                                        SIDEBAR_MAIN_ITEMS.iter().map(|(page, icon)| {
                                            let p = *page;
                                            let is_active = active_page == p;
                                            h_flex()
                                                .id(format!("nav-{p:?}"))
                                                .items_center()
                                                .when(side_min, |el| el.justify_center())
                                                .gap_2p5()
                                                .px_2p5()
                                                .py_2()
                                                .rounded_sm()
                                                .cursor_pointer()
                                                .bg(if is_active {
                                                    accent_fg(dark)
                                                } else {
                                                    gpui_kit::transparent_black()
                                                })
                                                .text_color(if is_active {
                                                    if dark {
                                                        gpui_kit::black()
                                                    } else {
                                                        gpui_kit::white()
                                                    }
                                                } else {
                                                    theme.foreground
                                                })
                                                .hover(|s| {
                                                    s.bg(if is_active {
                                                        accent_fg(dark)
                                                    } else {
                                                        indigo_soft(dark)
                                                    })
                                                })
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.navigate_to(p, window, cx);
                                                    },
                                                ))
                                                .child(Icon::new(icon.clone()))
                                                .when(!side_min, |el| {
                                                    el.child(
                                                        div()
                                                            .text_sm()
                                                            .font_medium()
                                                            .child(p.label_for(lang)),
                                                    )
                                                })
                                        }),
                                    )),
                            )
                            // Eye-catching vibrant orange GitHub Release update alert in sidebar
                            .when_some(
                                self.remote_update
                                    .as_ref()
                                    .map(|r| r.tag_name.clone())
                                    .or_else(|| match &self.update_check {
                                        Some(UpdateCheckResult::Available(u)) => {
                                            Some(u.build_display.clone())
                                        }
                                        _ => None,
                                    }),
                                |sidebar, new_tag| {
                                    let orange = Hsla::from(rgb(0xf97316));
                                    let orange_hover = Hsla::from(rgb(0xea580c));
                                    let orange_bg = if dark {
                                        Hsla::from(rgb(0x2c1404))
                                    } else {
                                        Hsla::from(rgb(0xfff7ed))
                                    };
                                    let orange_text = if dark {
                                        Hsla::from(rgb(0xfdba74))
                                    } else {
                                        Hsla::from(rgb(0xc2410c))
                                    };
                                    if side_min {
                                        sidebar.child(
                                            h_flex()
                                                .id("side-update-cta-min")
                                                .mb_2()
                                                .justify_center()
                                                .items_center()
                                                .py_2()
                                                .rounded_sm()
                                                .bg(orange)
                                                .hover(|s| s.bg(orange_hover))
                                                .text_color(gpui_kit::white())
                                                .cursor_pointer()
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.trigger_remote_upgrade(window, cx);
                                                }))
                                                .child(Icon::new(IconName::ArrowUp)),
                                        )
                                    } else {
                                        sidebar.child(
                                            v_flex()
                                                .mb_2()
                                                .p_2p5()
                                                .gap_1p5()
                                                .rounded_md()
                                                .border_2()
                                                .border_color(orange)
                                                .bg(orange_bg)
                                                .child(
                                                    h_flex()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap_1()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_bold()
                                                                .text_color(orange)
                                                                .child(tr(
                                                                    lang,
                                                                    "upd.available_title",
                                                                )),
                                                        )
                                                        .child(
                                                            div()
                                                                .px_1p5()
                                                                .py_0p5()
                                                                .rounded_full()
                                                                .bg(orange)
                                                                .text_xs()
                                                                .font_bold()
                                                                .text_color(gpui_kit::white())
                                                                .child(new_tag),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(orange_text)
                                                        .child(tr(lang, "upd.available_body")),
                                                )
                                                .child(
                                                    h_flex()
                                                        .id("side-update-cta")
                                                        .mt_1()
                                                        .w_full()
                                                        .py_1p5()
                                                        .gap_1p5()
                                                        .items_center()
                                                        .justify_center()
                                                        .rounded_sm()
                                                        .bg(orange)
                                                        .hover(|s| s.bg(orange_hover))
                                                        .text_color(gpui_kit::white())
                                                        .text_xs()
                                                        .font_bold()
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(
                                                            |this, _, window, cx| {
                                                                this.trigger_remote_upgrade(
                                                                    window, cx,
                                                                );
                                                            },
                                                        ))
                                                        .child(Icon::new(IconName::ArrowUp))
                                                        .child(tr(lang, "upd.cta")),
                                                ),
                                        )
                                    }
                                },
                            )
                            // Patrimonio-style sidebar footer with <hr/>, Settings, Theme, User+Logout (NO Build badge!)
                            .child(
                                v_flex()
                                    .pt_3()
                                    .border_t_1()
                                    .border_color(border)
                                    .gap_1p5()
                                    .child(
                                        h_flex()
                                            .id("nav-footer-settings")
                                            .items_center()
                                            .when(side_min, |el| el.justify_center())
                                            .gap_2p5()
                                            .px_2p5()
                                            .py_2()
                                            .rounded_sm()
                                            .cursor_pointer()
                                            .bg(if cfg_active {
                                                accent_fg(dark)
                                            } else {
                                                gpui_kit::transparent_black()
                                            })
                                            .text_color(if cfg_active {
                                                if dark {
                                                    gpui_kit::black()
                                                } else {
                                                    gpui_kit::white()
                                                }
                                            } else {
                                                theme.foreground
                                            })
                                            .hover(|s| {
                                                s.bg(if cfg_active {
                                                    accent_fg(dark)
                                                } else {
                                                    indigo_soft(dark)
                                                })
                                            })
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.navigate_to(PageId::Configuracoes, window, cx);
                                            }))
                                            .child(Icon::new(IconName::Settings))
                                            .when(!side_min, |el| {
                                                el.child(
                                                    div()
                                                        .text_sm()
                                                        .font_medium()
                                                        .child(tr(lang, "nav.settings")),
                                                )
                                            }),
                                    )
                                    .child(
                                        h_flex()
                                            .id("footer-theme-toggle")
                                            .items_center()
                                            .when(side_min, |el| el.justify_center())
                                            .gap_2p5()
                                            .px_2p5()
                                            .py_2()
                                            .rounded_sm()
                                            .cursor_pointer()
                                            .hover(|s| s.bg(indigo_soft(dark)))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.toggle_theme(window, cx);
                                            }))
                                            .child(Icon::new(if dark {
                                                IconName::Sun
                                            } else {
                                                IconName::Moon
                                            }))
                                            .when(!side_min, |el| {
                                                el.child(div().text_sm().font_medium().child(
                                                    if dark {
                                                        tr(lang, "theme.light")
                                                    } else {
                                                        tr(lang, "theme.dark")
                                                    },
                                                ))
                                            }),
                                    )
                                    .when(!side_min, |footer| {
                                        footer.child(
                                            h_flex()
                                                .mt_1()
                                                .px_2p5()
                                                .py_1p5()
                                                .rounded_md()
                                                .bg(theme.background)
                                                .border_1()
                                                .border_color(border)
                                                .items_center()
                                                .justify_between()
                                                .gap_2()
                                                .child(
                                                    h_flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .child(
                                                            Icon::new(IconName::CircleUser)
                                                                .small()
                                                                .text_color(accent_fg(dark)),
                                                        )
                                                        .child(
                                                            div()
                                                                .min_w_0()
                                                                .text_xs()
                                                                .font_semibold()
                                                                .truncate()
                                                                .child(
                                                                    self.session.username.clone(),
                                                                ),
                                                        ),
                                                )
                                                .when(self.auth_enabled, |row| {
                                                    row.child(
                                                        Button::new("side-logout")
                                                            .outline()
                                                            .xsmall()
                                                            .icon(IconName::ArrowLeft)
                                                            .label(tr(lang, "auth.logout"))
                                                            .on_click(cx.listener(
                                                                |this, _, window, cx| {
                                                                    this.stop_video_player(
                                                                        window, cx,
                                                                    );
                                                                    this.preview.clear();
                                                                    cx.emit(LogoutRequested);
                                                                },
                                                            )),
                                                    )
                                                }),
                                        )
                                    })
                                    .when(side_min && self.auth_enabled, |footer| {
                                        footer.child(
                                            h_flex().justify_center().pt_1().child(
                                                Button::new("side-logout-min")
                                                    .outline()
                                                    .xsmall()
                                                    .icon(IconName::ArrowLeft)
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.stop_video_player(window, cx);
                                                            this.preview.clear();
                                                            cx.emit(LogoutRequested);
                                                        },
                                                    )),
                                            ),
                                        )
                                    })
                                    .child(
                                        div()
                                            .pt_1()
                                            .text_center()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(if side_min {
                                                format!("v{}", env!("CARGO_PKG_VERSION"))
                                            } else {
                                                format!("Build {}", env!("CARGO_PKG_VERSION"))
                                            }),
                                    ),
                            ),
                    )
                    // Main workspace area (NO fixed status/error banners — floating top-right Toasts only!)
                    .child(
                        v_flex()
                            .flex_1()
                            .h_full()
                            .min_w_0()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .px(px(dp.page_pad_px))
                                    .py(if compact { px(10.) } else { px(14.) })
                                    .border_b_1()
                                    .border_color(border)
                                    .child(
                                        v_flex()
                                            .child(
                                                div()
                                                    .when(active_page == PageId::Mcp, |d| {
                                                        d.text_size(rems(1.6875))
                                                    })
                                                    .when(active_page != PageId::Mcp, |d| {
                                                        d.text_lg()
                                                    })
                                                    .font_bold()
                                                    .child(active_page.label_for(lang)),
                                            )
                                            .when(
                                                active_page != PageId::Library
                                                    && active_page != PageId::Vault,
                                                |col| {
                                                    col.child(
                                                        div()
                                                            .when(active_page == PageId::Mcp, |d| {
                                                                d.text_size(rems(1.125))
                                                            })
                                                            .when(active_page != PageId::Mcp, |d| {
                                                                d.text_xs()
                                                            })
                                                            .text_color(muted)
                                                            .child(active_page.subtitle_for(lang)),
                                                    )
                                                },
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_wrap()
                                            .justify_end()
                                            .gap(if compact { px(6.) } else { px(8.) })
                                            .items_center()
                                            // Home & Library header actions -> Upload + Compress + Manage + Create Folder + Create Category
                                            .when(
                                                active_page == PageId::Vault
                                                    || active_page == PageId::Library,
                                                |hdr| {
                                                    let cur_vid = if active_page == PageId::Library
                                                    {
                                                        self.library_ui.selected_vault_id
                                                    } else {
                                                        self.vault_ui.selected_vault_id
                                                    };
                                                    hdr.child(
                                                        Button::new("hdr-btn-upload-media")
                                                            .outline()
                                                            .when(compact, |b| b.xsmall())
                                                            .when(!compact, |b| b.small())
                                                            .icon(IconName::ArrowUp)
                                                            .label(tr(lang, "btn.upload_media"))
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    pick_and_upload_media(
                                                                        this, cur_vid, window, cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                    .child(
                                                        Button::new("hdr-btn-compress-media")
                                                            .outline()
                                                            .when(compact, |b| b.xsmall())
                                                            .when(!compact, |b| b.small())
                                                            .icon(IconName::Check)
                                                            .label(if self.compressing_media {
                                                                "Compressing...".to_string()
                                                            } else {
                                                                tr(lang, "btn.compress_media")
                                                                    .to_string()
                                                            })
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    run_batch_compress_media(
                                                                        this, cur_vid, window, cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                    .child(
                                                        Button::new("hdr-btn-manage-library")
                                                            .outline()
                                                            .when(compact, |b| b.xsmall())
                                                            .when(!compact, |b| b.small())
                                                            .icon(IconName::Settings2)
                                                            .label(tr(lang, "lib.manage_btn"))
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    this.open_manage_library_modal(
                                                                        ManageTab::Playlists,
                                                                        cur_vid,
                                                                        None,
                                                                        window,
                                                                        cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                    .child(
                                                        Button::new("hdr-btn-create-folder")
                                                            .primary()
                                                            .when(compact, |b| b.xsmall())
                                                            .when(!compact, |b| b.small())
                                                            .icon(IconName::Plus)
                                                            .label(tr(lang, "btn.create_folder"))
                                                            .on_click(cx.listener(
                                                                |this, _, window, cx| {
                                                                    this.open_create_vault_modal(
                                                                        window, cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                    .child(
                                                        Button::new("hdr-btn-create-category")
                                                            .outline()
                                                            .when(compact, |b| b.xsmall())
                                                            .when(!compact, |b| b.small())
                                                            .icon(IconName::Plus)
                                                            .label(tr(lang, "btn.create_category"))
                                                            .on_click(cx.listener(
                                                                |this, _, window, cx| {
                                                                    this.open_create_category_modal(
                                                                        window, cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                },
                                            )
                                            .when(
                                                active_page != PageId::Vault
                                                    && active_page != PageId::Library,
                                                |hdr| {
                                                    hdr.child(
                                                        div()
                                                            .px_3()
                                                            .py_1()
                                                            .rounded_full()
                                                            .border_1()
                                                            .border_color(border)
                                                            .text_xs()
                                                            .text_color(muted)
                                                            .child(format!(
                                                                "Zoom: {}%",
                                                                self.zoom_pct
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .px_3()
                                                            .py_1()
                                                            .rounded_full()
                                                            .border_1()
                                                            .border_color(border)
                                                            .text_xs()
                                                            .text_color(muted)
                                                            .child(tr(lang, "header.limit")),
                                                    )
                                                },
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scrollbar()
                                    .p(px(dp.page_pad_px))
                                    .child(
                                        v_flex().w_full().gap_4().child(match active_page {
                                            PageId::Vault => {
                                                render_vault_page(self, cx).into_any_element()
                                            }
                                            PageId::Library => {
                                                render_library_page(self, cx).into_any_element()
                                            }
                                            PageId::YouTube => render_download_page(
                                                self,
                                                MediaPlatform::YouTube,
                                                cx,
                                            )
                                            .into_any_element(),
                                            PageId::X => {
                                                render_download_page(self, MediaPlatform::X, cx)
                                                    .into_any_element()
                                            }
                                            PageId::Reddit => render_download_page(
                                                self,
                                                MediaPlatform::Reddit,
                                                cx,
                                            )
                                            .into_any_element(),
                                            PageId::Instagram => render_download_page(
                                                self,
                                                MediaPlatform::Instagram,
                                                cx,
                                            )
                                            .into_any_element(),
                                            PageId::TikTok => render_download_page(
                                                self,
                                                MediaPlatform::TikTok,
                                                cx,
                                            )
                                            .into_any_element(),
                                            PageId::EditVideo => {
                                                render_edit_video_page(self, cx).into_any_element()
                                            }
                                            PageId::Split60 => {
                                                render_split60_page(self, cx).into_any_element()
                                            }
                                            PageId::History => {
                                                render_history_page(self, cx).into_any_element()
                                            }
                                            PageId::Mcp => {
                                                render_mcp_page(self, cx).into_any_element()
                                            }
                                            PageId::Configuracoes => {
                                                render_configuracoes_page(self, cx)
                                                    .into_any_element()
                                            }
                                        }),
                                    ),
                            ),
                    ),
            )
            .when_some(self.active_modal.clone(), |el, modal| {
                el.child(render_active_modal(self, &modal, cx))
            })
    }
}
