pub mod assets;
pub mod common;
pub mod configuracoes;
pub mod download;
pub mod edit_video;
pub mod login;
pub mod modals;
pub mod preview;
pub mod split60;
pub mod vault;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    AuthSession, CropRect, MediaAsset, MediaPlatform, TrimRange, VaultFolder, VaultSnapshot,
    format_bytes, format_duration, normalize_zoom_pct, parse_timestamp,
};
use crate::media::{self, MediaTools};
use crate::services::backend::DesktopBackend;
use crate::services::updater::{self, LocalUpdate, UpdateCheckResult};
use crate::services::video_player::LiveVideoStream;
use crate::ui::assets::LOGO_ASSET_PATH;
use crate::ui::common::{PageId, amber_text, emerald_text, indigo, indigo_soft};
use crate::ui::configuracoes::render_configuracoes_page;
use crate::ui::download::{DownloadStage, DownloadUiState, render_download_page};
use crate::ui::edit_video::{EditVideoUiState, render_edit_video_page};
use crate::ui::modals::{ActiveModal, ModalInputs, render_active_modal};
use crate::ui::preview::{LocalPreview, PreviewState};
use crate::ui::split60::{Split60UiState, render_split60_page};
use crate::ui::vault::{VaultUiState, render_vault_page};

const SIDEBAR_ITEMS: &[(PageId, IconName)] = &[
    (PageId::Vault, IconName::FolderOpen),
    (PageId::YouTube, IconName::Play),
    (PageId::X, IconName::Globe),
    (PageId::Reddit, IconName::Inbox),
    (PageId::Instagram, IconName::Frame),
    (PageId::TikTok, IconName::GalleryVerticalEnd),
    (PageId::EditVideo, IconName::Settings2),
    (PageId::Split60, IconName::RotateCw),
    (PageId::Configuracoes, IconName::Settings),
];

pub struct LogoutRequested;

pub(super) fn apply_ui_zoom(zoom_pct: u16, window: &mut Window, cx: &mut App) {
    let pct = normalize_zoom_pct(zoom_pct);
    let scale = f32::from(pct) / 100.0;
    let base_rem = px(16.0 * scale);
    let mono_rem = px(13.0 * scale);
    {
        let theme = Theme::global_mut(cx);
        theme.font_size = base_rem;
        theme.mono_font_size = mono_rem;
    }
    window.set_rem_size(base_rem);
    window.refresh();
}

/// Root authenticated GPUI Kit application for MemeVault Desktop.
pub struct MemeVaultApp {
    pub backend: DesktopBackend,
    pub snapshot: VaultSnapshot,
    pub tools: MediaTools,
    pub session: AuthSession,
    pub auth_enabled: bool,
    pub dark: bool,
    pub zoom_pct: u16,
    pub fullscreen: bool,
    pub auto_upgrade: bool,
    /// Session-only safety toggle (always starts `false`, matching Patrimonio).
    pub session_delete_enabled: bool,
    pub update_check: Option<UpdateCheckResult>,
    pub update_error: Option<String>,
    pub active_page: PageId,
    pub status_message: Option<String>,
    pub error_message: Option<String>,
    pub installing_yt_dlp: bool,

    pub preview: PreviewState,
    pub vault_ui: VaultUiState,
    pub download_ui: DownloadUiState,
    pub edit_ui: EditVideoUiState,
    pub split_ui: Split60UiState,
    pub active_modal: Option<ActiveModal>,
    pub modal_inputs: ModalInputs,

    _video_pump_task: Option<Task<()>>,
    _download_poll_task: Option<Task<()>>,
}

impl EventEmitter<LogoutRequested> for MemeVaultApp {}

impl MemeVaultApp {
    pub fn new(
        backend: DesktopBackend,
        session: AuthSession,
        auth_enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let snapshot = backend.load_snapshot().unwrap_or_default();
        let tools = backend.discover_tools();
        let prefs = backend.load_prefs().unwrap_or_default();
        let dark = prefs.theme != "light";
        let zoom_pct = normalize_zoom_pct(prefs.zoom_pct);
        let fullscreen = prefs.fullscreen;
        let auto_upgrade = prefs.auto_upgrade;

        Theme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
        apply_ui_zoom(zoom_pct, window, cx);
        if fullscreen != window.is_fullscreen() {
            window.toggle_fullscreen();
        }

        let mut preview = PreviewState::default();
        if let Some(first) = snapshot.assets.first().cloned() {
            preview.set_asset(first);
        }

        let vault_ui = VaultUiState::new(window, cx);
        let download_ui = DownloadUiState::new(window, cx);
        let edit_ui = EditVideoUiState::new(window, cx);
        let split_ui = Split60UiState::new(window, cx);
        let modal_inputs = ModalInputs::new(window, cx);

        Self {
            backend,
            snapshot,
            tools,
            session,
            auth_enabled,
            dark,
            zoom_pct,
            fullscreen,
            auto_upgrade,
            session_delete_enabled: false,
            update_check: None,
            update_error: None,
            active_page: PageId::Vault,
            status_message: None,
            error_message: None,
            installing_yt_dlp: false,
            preview,
            vault_ui,
            download_ui,
            edit_ui,
            split_ui,
            active_modal: None,
            modal_inputs,
            _video_pump_task: None,
            _download_poll_task: None,
        }
    }

    pub fn reload_snapshot(&mut self) {
        if let Ok(snap) = self.backend.load_snapshot() {
            self.snapshot = snap;
        }
        self.tools = self.backend.discover_tools();
    }

    fn persist_prefs(&self) {
        let mut prefs = self.backend.load_prefs().unwrap_or_default();
        prefs.theme = if self.dark {
            "dark".into()
        } else {
            "light".into()
        };
        prefs.zoom_pct = normalize_zoom_pct(self.zoom_pct);
        prefs.fullscreen = self.fullscreen;
        prefs.auto_upgrade = self.auto_upgrade;
        let _ = self.backend.save_prefs(&prefs);
    }

    pub fn set_status(&mut self, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.status_message = Some(msg.into());
        self.error_message = None;
        cx.notify();
    }

    pub fn set_error(&mut self, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.error_message = Some(msg.into());
        self.status_message = None;
        cx.notify();
    }

    pub fn toggle_session_delete(&mut self, cx: &mut Context<Self>) {
        self.session_delete_enabled = !self.session_delete_enabled;
        let msg = if self.session_delete_enabled {
            "Exclusão de itens ATIVADA apenas para esta sessão."
        } else {
            "Exclusão de itens DESATIVADA nesta sessão (protegido)."
        };
        self.set_status(msg, cx);
    }

    pub fn toggle_auto_upgrade(&mut self, cx: &mut Context<Self>) {
        self.auto_upgrade = !self.auto_upgrade;
        self.persist_prefs();
        let msg = if self.auto_upgrade {
            "Auto-upgrade local ativado. Ao abrir o launcher, versões locais mais novas serão aplicadas automaticamente."
        } else {
            "Auto-upgrade automático desativado."
        };
        self.set_status(msg, cx);
    }

    pub fn check_for_updates(&mut self, cx: &mut Context<Self>) {
        match updater::check_for_update() {
            Ok(result) => {
                let cleanup = updater::cleanup_obsolete_builds_for_result(&result);
                let cleanup_note = match cleanup.removed_files.len() {
                    0 => String::new(),
                    1 => " 1 binário antigo removido.".to_string(),
                    n => format!(" {n} binários antigos removidos."),
                };
                self.update_error = None;
                let msg = match &result {
                    UpdateCheckResult::Available(u) => format!(
                        "Nova versão local encontrada: {} (Build {}).{}",
                        u.file_name, u.build_display, cleanup_note
                    ),
                    UpdateCheckResult::UpToDate {
                        current_display, ..
                    } => format!("Sistema atualizado (Build {current_display}).{cleanup_note}"),
                };
                self.update_check = Some(result);
                self.set_status(msg, cx);
            }
            Err(err) => {
                self.update_error = Some(err.clone());
                self.set_error(format!("Falha ao verificar atualizações: {err}"), cx);
            }
        }
    }

    pub fn apply_local_update(&mut self, update: LocalUpdate, cx: &mut Context<Self>) {
        match updater::launch_upgrade(&update, None) {
            Ok(()) => {
                cx.quit();
            }
            Err(err) => {
                self.update_error = Some(err.clone());
                self.set_error(format!("Falha ao aplicar atualização: {err}"), cx);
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
        apply_ui_zoom(normalized, window, cx);
        self.persist_prefs();
        cx.notify();
    }

    pub fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dark = !self.dark;
        Theme::change(
            if self.dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
        apply_ui_zoom(self.zoom_pct, window, cx);
        self.persist_prefs();
        cx.notify();
    }

    pub fn open_create_vault_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.vault_ui
            .vault_name_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.vault_ui
            .vault_path_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.vault_ui
            .vault_desc_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.active_modal = Some(ActiveModal::VaultForm {
            editing_vault_id: None,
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
            .vault_path_input
            .update(cx, |s, cx| s.set_value(vault.folder_path, window, cx));
        self.vault_ui
            .vault_desc_input
            .update(cx, |s, cx| s.set_value(vault.description, window, cx));
        self.active_modal = Some(ActiveModal::VaultForm {
            editing_vault_id: Some(vault.id),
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
            .asset_title_input
            .update(cx, |s, cx| s.set_value(asset.title, window, cx));
        self.modal_inputs
            .asset_filename_input
            .update(cx, |s, cx| s.set_value(stem, window, cx));
        self.active_modal = Some(ActiveModal::AssetEdit {
            asset_id: asset.id,
            selected_category_id: asset.category_id,
            selected_vault_id: asset.vault_id,
        });
        cx.notify();
    }

    /// Stops the live FFmpeg decoder stream and frees any cached GPU texture.
    pub fn stop_video_player(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self._video_pump_task = None;
        self.preview.stop_stream();
        if let Some(old_frame) = self.preview.live_frame.take() {
            let _ = window.drop_image(old_frame);
        }
        cx.notify();
    }

    /// Loads an asset into the inline player and starts smooth playback immediately.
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
            cx.notify();
        }
    }

    /// Starts streaming live BGRA video frames from `start_secs` and pumping them to GPUI.
    fn start_live_video_stream(
        &mut self,
        start_secs: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self._video_pump_task = None;
        self.preview.stop_stream();
        let Some(video_path) = self.preview.active_path() else {
            return;
        };
        if self.preview.is_audio() || !video_path.is_file() {
            cx.notify();
            return;
        }
        let Some(ffmpeg) = self.tools.ffmpeg.clone() else {
            self.set_error("FFmpeg não encontrado para reproduzir vídeo inline.", cx);
            return;
        };

        let (src_w, src_h) = self.preview.active_dimensions();
        let speed = self.preview.speed;
        let stream = LiveVideoStream::start(ffmpeg, video_path, start_secs, src_w, src_h, speed);
        self.preview.stream = Some(stream);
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
                            cx.notify();
                        }
                        if let Some(err) = err_opt {
                            app.preview.stop_stream();
                            app.set_error(err, cx);
                            return false;
                        }
                        if ended {
                            app.preview.playing = false;
                            app.preview.stream = None;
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

    pub fn set_video_speed(&mut self, speed: f32, cx: &mut Context<Self>) {
        let clamped = speed.clamp(0.5, 2.0);
        self.preview.speed = clamped;
        if let Some(stream) = &self.preview.stream {
            stream.set_speed(clamped);
        }
        cx.notify();
    }

    pub fn install_yt_dlp(&mut self, cx: &mut Context<Self>) {
        if self.installing_yt_dlp {
            return;
        }
        self.installing_yt_dlp = true;
        self.set_status("Baixando yt-dlp.exe oficial...", cx);

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { media::install_yt_dlp_windows() })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.installing_yt_dlp = false;
                app.tools = app.backend.discover_tools();
                match result {
                    Ok(path) => {
                        app.set_status(format!("yt-dlp instalado em {}", path.display()), cx)
                    }
                    Err(err) => app.set_error(err, cx),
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
            self.set_error("Crie pelo menos uma pasta (Vault) antes de baixar.", cx);
            return;
        };
        let category_id = self
            .download_ui
            .target_category_id
            .or_else(|| self.snapshot.categories.first().map(|c| c.id));

        if let Err(err) = platform.validate_url(&url) {
            self.set_error(err, cx);
            return;
        }
        if custom_name.trim().is_empty() {
            self.set_error("Informe o nome do arquivo (campo obrigatório).", cx);
            return;
        }

        self.stop_video_player(window, cx);
        self.download_ui.stage = DownloadStage::FetchingPreview;
        self.set_status(
            format!(
                "Etapa 1/2: Buscando vídeo em {} e carregando preview...",
                platform.display_name()
            ),
            cx,
        );

        let backend = self.backend.clone();
        let url_input = self.download_ui.url_input.clone();
        let name_input = self.download_ui.name_input.clone();
        let pct_x10 = Arc::new(AtomicU32::new(0));
        let pct_poll = Arc::clone(&pct_x10);
        let pct_worker = Arc::clone(&pct_x10);

        let task = cx.spawn_in(window, async move |this, cx| {
            // Stage 1: Probe URL metadata + preview thumbnail
            let backend_probe = backend.clone();
            let url_probe = url.clone();
            let probe_res = cx
                .background_executor()
                .spawn(async move { backend_probe.probe_remote_url(platform, &url_probe) })
                .await;

            let probe = match probe_res {
                Ok(p) => p,
                Err(err) => {
                    let _ = this.update(cx, |app, cx| {
                        app.download_ui.stage = DownloadStage::Idle;
                        app.set_error(err, cx);
                    });
                    return;
                }
            };

            let _ = this.update(cx, |app, cx| {
                app.preview.set_remote_preview(probe.clone());
                app.download_ui.stage = DownloadStage::Downloading { percent: 0.0 };
                app.set_status(
                    format!(
                        "Etapa 2/2: Preview carregado ({}) — iniciando download...",
                        probe.title
                    ),
                    cx,
                );
            });

            // Stage 2: Download with live progress callback polled every 80ms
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

            // Poll progress while download runs in background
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
                            "Download concluído (100%): {} ({})",
                            asset.file_name,
                            format_bytes(asset.size_bytes)
                        );
                        app.select_and_play_asset(asset, window, cx);
                        app.reload_snapshot();
                        app.set_status(msg, cx);
                        url_input.update(cx, |s, cx| s.set_value("", window, cx));
                        name_input.update(cx, |s, cx| s.set_value("", window, cx));
                    }
                    Err(err) => {
                        app.preview.remote_preview = None;
                        app.set_error(err, cx);
                    }
                }
            });
        });
        self._download_poll_task = Some(task);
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
        let end_str = format_duration(asset.duration_secs);
        let default_out = format!("{}_edit", asset.title);
        self.edit_ui
            .end_input
            .update(cx, |s, cx| s.set_value(end_str, window, cx));
        self.edit_ui
            .output_name_input
            .update(cx, |s, cx| s.set_value(default_out, window, cx));
        self.select_and_play_asset(asset, window, cx);
    }

    pub fn pick_edit_local_video(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(raw_path) = rfd::FileDialog::new()
            .add_filter("Vídeos", &["mp4", "mov", "mkv", "webm"])
            .pick_file()
        else {
            return;
        };
        let path = self.backend.archive_upload(&raw_path).unwrap_or(raw_path);
        let probe = match self.backend.probe_local(&path) {
            Ok(p) => p,
            Err(err) => {
                self.set_error(err, cx);
                return;
            }
        };
        if probe.duration_secs > 0.0
            && let Err(err) = crate::domain::validate_duration(probe.duration_secs)
        {
            self.set_error(err, cx);
            return;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("video")
            .to_string();
        let frame = self.backend.extract_preview_frame(&path, 1.0, "edit_local");
        self.edit_ui.local_file = Some(path.clone());
        self.edit_ui.selected_asset_id = None;
        self.edit_ui.local_duration = probe.duration_secs;
        self.edit_ui.local_width = probe.width;
        self.edit_ui.local_height = probe.height;
        self.edit_ui.end_input.update(cx, |s, cx| {
            s.set_value(format_duration(probe.duration_secs), window, cx);
        });
        self.edit_ui.output_name_input.update(cx, |s, cx| {
            s.set_value(format!("{stem}_edit"), window, cx);
        });
        self.stop_video_player(window, cx);
        self.preview.set_local(LocalPreview {
            path,
            title: stem,
            duration: probe.duration_secs,
            size: probe.size_bytes,
            width: probe.width,
            height: probe.height,
            frame,
        });
        self.start_live_video_stream(0.0, window, cx);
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
            self.set_error(
                "Selecione um vídeo primeiro para calcular o preset de crop.",
                cx,
            );
            return;
        }
        let mut w = sw;
        let mut h = (w * ratio_h) / ratio_w;
        if h > sh {
            h = sh;
            w = (h * ratio_w) / ratio_h;
        }
        w -= w % 2;
        h -= h % 2;
        let x = (sw.saturating_sub(w)) / 2;
        let y = (sh.saturating_sub(h)) / 2;
        self.edit_ui.enable_crop = true;
        self.edit_ui
            .crop_x_input
            .update(cx, |s, cx| s.set_value(x.to_string(), window, cx));
        self.edit_ui
            .crop_y_input
            .update(cx, |s, cx| s.set_value(y.to_string(), window, cx));
        self.edit_ui
            .crop_w_input
            .update(cx, |s, cx| s.set_value(w.max(16).to_string(), window, cx));
        self.edit_ui
            .crop_h_input
            .update(cx, |s, cx| s.set_value(h.max(16).to_string(), window, cx));
        cx.notify();
    }

    pub fn start_edit_video(&mut self, cx: &mut Context<Self>) {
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
            self.set_error("Selecione um vídeo do Vault ou faça upload primeiro.", cx);
            return;
        };

        let Some(vault_id) = self
            .edit_ui
            .target_vault_id
            .or_else(|| self.snapshot.vaults.first().map(|v| v.id))
        else {
            self.set_error("Crie uma pasta (Vault) de destino primeiro.", cx);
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
                        self.set_error(err, cx);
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
                        self.set_error(err, cx);
                        return;
                    }
                }
            };
            match TrimRange::try_new(start, end, src_dur) {
                Ok(t) => Some(t),
                Err(err) => {
                    self.set_error(err, cx);
                    return;
                }
            }
        } else {
            None
        };

        let crop = if self.edit_ui.enable_crop {
            let x = self
                .edit_ui
                .crop_x_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0);
            let y = self
                .edit_ui
                .crop_y_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0);
            let w = self
                .edit_ui
                .crop_w_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0);
            let h = self
                .edit_ui
                .crop_h_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0);
            match CropRect::try_new(
                x,
                y,
                w,
                h,
                (self.edit_ui.local_width > 0).then_some(self.edit_ui.local_width),
                (self.edit_ui.local_height > 0).then_some(self.edit_ui.local_height),
            ) {
                Ok(c) => Some(c),
                Err(err) => {
                    self.set_error(err, cx);
                    return;
                }
            }
        } else {
            None
        };

        self.edit_ui.busy = true;
        self.set_status("Processando corte/crop com FFmpeg...", cx);
        let backend = self.backend.clone();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    backend.edit_video(input_path, output_name, vault_id, category_id, trim, crop)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.edit_ui.busy = false;
                match result {
                    Ok(asset) => {
                        let msg = format!(
                            "Vídeo editado salvo: {} ({})",
                            asset.file_name,
                            format_bytes(asset.size_bytes)
                        );
                        app.preview.set_asset(asset);
                        app.reload_snapshot();
                        app.set_status(msg, cx);
                    }
                    Err(err) => app.set_error(err, cx),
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

    pub fn pick_split60_local_video(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(raw_path) = rfd::FileDialog::new()
            .add_filter("Vídeos", &["mp4", "mov", "mkv", "webm"])
            .pick_file()
        else {
            return;
        };
        let path = self.backend.archive_upload(&raw_path).unwrap_or(raw_path);
        let probe = match self.backend.probe_local(&path) {
            Ok(p) => p,
            Err(err) => {
                self.set_error(err, cx);
                return;
            }
        };
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("reels")
            .to_string();
        let frame = self
            .backend
            .extract_preview_frame(&path, 1.0, "split_local");
        self.split_ui.local_file = Some(path.clone());
        self.split_ui.selected_asset_id = None;
        self.split_ui.local_duration = probe.duration_secs;
        self.split_ui.generated_clips.clear();
        self.split_ui
            .base_name_input
            .update(cx, |s, cx| s.set_value(stem.clone(), window, cx));
        self.stop_video_player(window, cx);
        self.preview.set_local(LocalPreview {
            path,
            title: stem,
            duration: probe.duration_secs,
            size: probe.size_bytes,
            width: probe.width,
            height: probe.height,
            frame,
        });
        self.start_live_video_stream(0.0, window, cx);
    }

    pub fn start_split60(&mut self, cx: &mut Context<Self>) {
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
            self.set_error("Envie ou selecione um vídeo com mais de 1 minuto.", cx);
            return;
        };
        let Some(vault_id) = self
            .split_ui
            .target_vault_id
            .or_else(|| self.snapshot.vaults.first().map(|v| v.id))
        else {
            self.set_error("Crie uma pasta (Vault) de destino primeiro.", cx);
            return;
        };
        let category_id = self
            .split_ui
            .target_category_id
            .or_else(|| self.snapshot.categories.first().map(|c| c.id));
        let base_name = self.split_ui.base_name_input.read(cx).value().to_string();

        self.split_ui.busy = true;
        self.set_status("Gerando cortes automáticos de 60 segundos...", cx);
        let backend = self.backend.clone();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    backend.split_video_60s(input_path, base_name, vault_id, category_id)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.split_ui.busy = false;
                match result {
                    Ok(clips) => {
                        let count = clips.len();
                        if let Some(first) = clips.first().cloned() {
                            app.preview.set_asset(first);
                        }
                        app.split_ui.generated_clips = clips;
                        app.reload_snapshot();
                        app.set_status(format!("{count} partes de 60s salvas no Vault!"), cx);
                    }
                    Err(err) => app.set_error(err, cx),
                }
            });
        })
        .detach();
    }
}

impl Render for MemeVaultApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let dark = self.dark;
        let active_page = self.active_page;
        let has_yt_dlp = self.tools.yt_dlp.is_some();
        let has_ffmpeg = self.tools.ffmpeg.is_some();

        div()
            .relative()
            .size_full()
            .child(
                h_flex()
                    .size_full()
                    .bg(theme.background)
                    .text_color(theme.foreground)
                    // Sidebar with all 9 links (8 core + Configurações)
                    .child(
                        v_flex()
                            .w(px(236.))
                            .h_full()
                            .flex_shrink_0()
                            .border_r_1()
                            .border_color(theme.border)
                            .bg(theme.secondary)
                            .p_3()
                            .justify_between()
                            .child(
                                v_flex()
                                    .gap_4()
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap_2p5()
                                            .px_2()
                                            .py_1()
                                            .child(
                                                img(LOGO_ASSET_PATH)
                                                    .size(px(36.))
                                                    .rounded_lg()
                                                    .object_fit(ObjectFit::Contain),
                                            )
                                            .child(
                                                v_flex()
                                                    .child(
                                                        div()
                                                            .text_base()
                                                            .font_bold()
                                                            .child("MemeVault"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(muted)
                                                            .child(crate::BUILD_DISPLAY),
                                                    ),
                                            ),
                                    )
                                    .child(v_flex().gap_1().children(SIDEBAR_ITEMS.iter().map(
                                        |(page, icon)| {
                                            let p = *page;
                                            let is_active = active_page == p;
                                            h_flex()
                                                .id(format!("nav-{p:?}"))
                                                .items_center()
                                                .gap_2p5()
                                                .px_3()
                                                .py_2()
                                                .rounded_lg()
                                                .cursor_pointer()
                                                .bg(if is_active {
                                                    indigo()
                                                } else {
                                                    gpui_kit::transparent_black()
                                                })
                                                .text_color(if is_active {
                                                    gpui_kit::white()
                                                } else {
                                                    theme.foreground
                                                })
                                                .hover(|s| {
                                                    s.bg(if is_active {
                                                        indigo()
                                                    } else {
                                                        indigo_soft(dark)
                                                    })
                                                })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.active_page = p;
                                                    this.status_message = None;
                                                    this.error_message = None;
                                                    cx.notify();
                                                }))
                                                .child(gpui_kit::component::Icon::new(icon.clone()))
                                                .child(
                                                    div().text_sm().font_medium().child(p.label()),
                                                )
                                        },
                                    ))),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .pt_3()
                                    .border_t_1()
                                    .border_color(theme.border)
                                    .child(
                                        v_flex()
                                            .p_2p5()
                                            .gap_1()
                                            .rounded_lg()
                                            .bg(theme.background)
                                            .border_1()
                                            .border_color(theme.border)
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .text_xs()
                                                    .child(
                                                        div()
                                                            .text_color(muted)
                                                            .child("Espaço Total"),
                                                    )
                                                    .child(div().font_bold().child(format_bytes(
                                                        self.snapshot.total_size_bytes,
                                                    ))),
                                            )
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .items_center()
                                                    .text_xs()
                                                    .child(div().text_color(muted).child("yt-dlp"))
                                                    .child(if has_yt_dlp {
                                                        div()
                                                            .font_semibold()
                                                            .text_color(emerald_text(dark))
                                                            .child("OK")
                                                            .into_any_element()
                                                    } else {
                                                        Button::new("side-install-ytdlp")
                                                            .ghost()
                                                            .small()
                                                            .label(if self.installing_yt_dlp {
                                                                "Baixando..."
                                                            } else {
                                                                "Instalar"
                                                            })
                                                            .on_click(cx.listener(
                                                                |this, _, _, cx| {
                                                                    this.install_yt_dlp(cx);
                                                                },
                                                            ))
                                                            .into_any_element()
                                                    }),
                                            )
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .text_xs()
                                                    .child(div().text_color(muted).child("FFmpeg"))
                                                    .child(
                                                        div()
                                                            .font_semibold()
                                                            .text_color(if has_ffmpeg {
                                                                emerald_text(dark)
                                                            } else {
                                                                amber_text(dark)
                                                            })
                                                            .child(if has_ffmpeg {
                                                                "OK"
                                                            } else {
                                                                "Ausente"
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .items_center()
                                            .child(
                                                Button::new("side-theme-toggle")
                                                    .ghost()
                                                    .small()
                                                    .icon(if dark {
                                                        IconName::Sun
                                                    } else {
                                                        IconName::Moon
                                                    })
                                                    .label(if dark { "Claro" } else { "Escuro" })
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.toggle_theme(window, cx);
                                                        },
                                                    )),
                                            )
                                            .when(self.auth_enabled, |el| {
                                                el.child(
                                                    Button::new("side-logout")
                                                        .ghost()
                                                        .small()
                                                        .label(format!(
                                                            "Sair (@{})",
                                                            self.session.username
                                                        ))
                                                        .on_click(cx.listener(|_, _, _, cx| {
                                                            cx.emit(LogoutRequested);
                                                        })),
                                                )
                                            }),
                                    ),
                            ),
                    )
                    // Main workspace area
                    .child(
                        v_flex()
                            .flex_1()
                            .h_full()
                            .min_w_0()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .px_6()
                                    .py_4()
                                    .border_b_1()
                                    .border_color(theme.border)
                                    .child(
                                        v_flex()
                                            .child(
                                                div()
                                                    .text_lg()
                                                    .font_bold()
                                                    .child(active_page.label()),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(active_page.subtitle()),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .child(
                                                div()
                                                    .px_3()
                                                    .py_1()
                                                    .rounded_full()
                                                    .border_1()
                                                    .border_color(theme.border)
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(format!("Zoom: {}%", self.zoom_pct)),
                                            )
                                            .child(
                                                div()
                                                    .px_3()
                                                    .py_1()
                                                    .rounded_full()
                                                    .border_1()
                                                    .border_color(theme.border)
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child("Limite por vídeo: 10 minutos"),
                                            ),
                                    ),
                            )
                            .child(
                                div().flex_1().min_h_0().overflow_y_scrollbar().p_6().child(
                                    v_flex()
                                        .w_full()
                                        .gap_4()
                                        .when_some(self.status_message.clone(), |el, msg| {
                                            el.child(
                                                div()
                                                    .px_4()
                                                    .py_2p5()
                                                    .rounded_lg()
                                                    .border_1()
                                                    .border_color(emerald_text(dark))
                                                    .text_sm()
                                                    .text_color(emerald_text(dark))
                                                    .child(msg),
                                            )
                                        })
                                        .when_some(self.error_message.clone(), |el, msg| {
                                            el.child(
                                                div()
                                                    .px_4()
                                                    .py_2p5()
                                                    .rounded_lg()
                                                    .border_1()
                                                    .border_color(theme.danger)
                                                    .text_sm()
                                                    .text_color(theme.danger)
                                                    .child(msg),
                                            )
                                        })
                                        .child(match active_page {
                                            PageId::Vault => {
                                                render_vault_page(self, cx).into_any_element()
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
