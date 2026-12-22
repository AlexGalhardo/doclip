//! The "Update to x.y.z" control: pulsing button, download progress and restart.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, Instant};

use gpui_kit::component::button::Button;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, StyledExt as _, WindowExt as _, h_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::GITHUB_LATEST_RELEASE_PAGE_URL;
use crate::i18n::tr;
use crate::services::self_update::{self, IN_APP_UPDATE_SUPPORTED, StagedUpdate};
use crate::services::updater::{self, UpdateCheckResult};
use crate::telemetry;
use crate::ui::DoClipApp;

const PULSE_PERIOD: Duration = Duration::from_millis(1200);
const CONFIRM_WINDOW: Duration = Duration::from_secs(10);
const ORANGE: u32 = 0x00f9_7316;
const ORANGE_DEEP: u32 = 0x009a_3412;
const ORANGE_LIGHT: u32 = 0x00fd_ba74;

pub enum UpdatePhase {
    Idle,
    Downloading,
    /// Downloaded while a job was running: restarting is the user's call.
    Ready(StagedUpdate),
    Installing,
    Failed(String),
}

#[derive(Default)]
struct Progress {
    received: AtomicU64,
    total: AtomicU64,
}

pub struct UpdateUiState {
    pub phase: UpdatePhase,
    progress: Arc<Progress>,
    confirm_until: Option<Instant>,
    pulse_epoch: Instant,
    download_task: Option<Task<()>>,
    pulse_task: Option<Task<()>>,
}

impl Default for UpdateUiState {
    fn default() -> Self {
        Self {
            phase: UpdatePhase::Idle,
            progress: Arc::default(),
            confirm_until: None,
            pulse_epoch: Instant::now(),
            download_task: None,
            pulse_task: None,
        }
    }
}

/// Brightness of the pulse, `0.0..=1.0`, one smooth cycle per period.
fn pulse_level(elapsed: Duration) -> f32 {
    let turns = elapsed.as_secs_f32() / PULSE_PERIOD.as_secs_f32();
    (1.0 - (turns * std::f32::consts::TAU).cos()) / 2.0
}

fn mix(from: u32, to: u32, level: f32) -> Hsla {
    let channel = |shift: u32| {
        let a = ((from >> shift) & 0xff) as f32;
        let b = ((to >> shift) & 0xff) as f32;
        ((a + (b - a) * level).round() as u32) << shift
    };
    Hsla::from(rgb(channel(16) | channel(8) | channel(0)))
}

fn progress_label(received: u64, total: u64, collapsed: bool) -> String {
    let percent = (received.min(total) * 100).checked_div(total).unwrap_or(0);
    if collapsed || total == 0 {
        return format!("{percent}%");
    }
    let megabytes = |bytes: u64| bytes as f64 / (1024.0 * 1024.0);
    format!(
        "{percent}% · {:.1} / {:.1} MB",
        megabytes(received),
        megabytes(total)
    )
}

fn download_latest(progress: &Progress) -> Result<StagedUpdate, String> {
    let exe = std::env::current_exe().map_err(|err| format!("Cannot locate the app: {err}"))?;
    let body = updater::fetch_github_latest_release_json()?;
    let kind = self_update::detect_install_kind(&exe);
    let plan = self_update::plan_update(&body, crate::VERSION, kind)?;
    progress.total.store(plan.size, Ordering::Relaxed);
    self_update::download_update(&plan, &exe, kind, &|received| {
        progress.received.store(received, Ordering::Relaxed);
    })
}

impl DoClipApp {
    /// Release number (or local build) the button offers, if there is one.
    fn update_target(&self) -> Option<String> {
        self.remote_update
            .as_ref()
            .map(|r| r.version.clone())
            .or_else(|| match &self.update_check {
                Some(UpdateCheckResult::Available(u)) => Some(u.build_display.clone()),
                _ => None,
            })
    }

    pub(crate) fn update_control_visible(&self) -> bool {
        match self.update_ui.phase {
            UpdatePhase::Idle | UpdatePhase::Failed(_) => self.update_target().is_some(),
            UpdatePhase::Downloading | UpdatePhase::Ready(_) | UpdatePhase::Installing => true,
        }
    }

    pub(crate) fn start_update_pulse(&mut self, cx: &mut Context<Self>) {
        self.update_ui.pulse_task = Some(cx.spawn(async move |this, cx| {
            loop {
                let pulsing = this.update(cx, |app, cx| {
                    let pulsing = app.video_fullscreen.is_none()
                        && app.update_control_visible()
                        && !matches!(
                            app.update_ui.phase,
                            UpdatePhase::Downloading | UpdatePhase::Installing
                        );
                    if pulsing {
                        cx.notify();
                    }
                    pulsing
                });
                let Ok(pulsing) = pulsing else {
                    break;
                };
                let wait = if pulsing { 60 } else { 500 };
                cx.background_executor()
                    .timer(Duration::from_millis(wait))
                    .await;
            }
        }));
    }

    fn running_job(&self) -> bool {
        self.download_ui.is_busy()
            || self.edit_ui.busy
            || self.split_ui.busy
            || self.uploading_media
            || self.compressing_media
            || self.installing_yt_dlp
            || self.preview.extracting_mp3
            || self.mini.as_ref().is_some_and(|mini| mini.extracting_mp3)
    }

    /// Restarting kills running jobs, so it takes a second click while one is active.
    fn confirm_restart(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.running_job()
            || self
                .update_ui
                .confirm_until
                .is_some_and(|until| Instant::now() < until)
        {
            return true;
        }
        self.update_ui.confirm_until = Some(Instant::now() + CONFIRM_WINDOW);
        self.toast_warning(tr(self.lang, "upd.busy_warning"), window, cx);
        false
    }

    pub fn trigger_remote_upgrade(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.update_ui.phase {
            UpdatePhase::Downloading | UpdatePhase::Installing => return,
            UpdatePhase::Ready(_) => {
                if self.confirm_restart(window, cx)
                    && let UpdatePhase::Ready(staged) =
                        std::mem::replace(&mut self.update_ui.phase, UpdatePhase::Installing)
                {
                    self.install_update(staged, window, cx);
                }
                return;
            }
            UpdatePhase::Idle | UpdatePhase::Failed(_) => {}
        }
        if self.remote_update.is_some() && IN_APP_UPDATE_SUPPORTED {
            self.start_in_app_update(window, cx);
            return;
        }
        if let Some(UpdateCheckResult::Available(local)) = self.update_check.clone() {
            if self.confirm_restart(window, cx) {
                self.apply_local_update(local, window, cx);
            }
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
            .unwrap_or_else(|| GITHUB_LATEST_RELEASE_PAGE_URL.to_string());
        match updater::open_release_upgrade_url(&url) {
            Ok(()) => self.toast_success(
                "Opening GitHub Releases to download the latest DoClip version...",
                window,
                cx,
            ),
            Err(err) => self.toast_error(err, window, cx),
        }
    }

    fn start_in_app_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.update_ui.phase = UpdatePhase::Downloading;
        self.update_ui.progress = Arc::default();
        let progress = Arc::clone(&self.update_ui.progress);
        let (sender, receiver) = mpsc::channel();
        // A dedicated thread: the transfer blocks for minutes. If this view is gone by the time
        // it ends, the unsent update is dropped, which deletes the download.
        std::thread::spawn(move || {
            let _ = sender.send(download_latest(&progress));
        });
        self.update_ui.download_task = Some(cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let result = match receiver.try_recv() {
                    Ok(result) => result,
                    Err(TryRecvError::Empty) => {
                        if this.update(cx, |_, cx| cx.notify()).is_err() {
                            break;
                        }
                        continue;
                    }
                    Err(TryRecvError::Disconnected) => Err("The download stopped.".into()),
                };
                let _ = this.update_in(cx, |app, window, cx| {
                    match telemetry::watch("update", result) {
                        Ok(staged) if app.running_job() => {
                            app.update_ui.phase = UpdatePhase::Ready(staged);
                            app.toast_warning(tr(app.lang, "upd.ready"), window, cx);
                        }
                        Ok(staged) => app.install_update(staged, window, cx),
                        Err(err) => app.fail_update(err, window, cx),
                    }
                });
                break;
            }
        }));
        cx.notify();
    }

    fn install_update(
        &mut self,
        staged: StagedUpdate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.update_ui.phase = UpdatePhase::Installing;
        self.stop_video_player(window, cx);
        self.preview.clear();
        self.mini = None;
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { self_update::install(staged, &args) })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                match telemetry::watch("update", result) {
                    Ok(()) => {
                        if let Some(server) = app.mcp_server.take() {
                            server.stop();
                        }
                        cx.quit();
                    }
                    Err(err) => app.fail_update(err, window, cx),
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn fail_update(&mut self, err: String, window: &mut Window, cx: &mut Context<Self>) {
        let release_page = tr(self.lang, "upd.release_page");
        window.push_notification(
            Notification::error(format!("{}: {err}", tr(self.lang, "upd.failed"))).action(
                move |_, _, _| {
                    Button::new("update-release-page")
                        .label(release_page)
                        .on_click(|_, _, _| {
                            let _ =
                                updater::open_release_upgrade_url(GITHUB_LATEST_RELEASE_PAGE_URL);
                        })
                },
            ),
            cx,
        );
        self.update_ui.phase = UpdatePhase::Failed(err);
        cx.notify();
    }
}

/// The update button, or the progress bar that replaces it, at the given height.
pub(crate) fn render_update_control(
    app: &DoClipApp,
    id: &'static str,
    height: f32,
    collapsed: bool,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let foreground = cx.theme().foreground;
    let orange = Hsla::from(rgb(ORANGE));
    let frame = h_flex()
        .id(id)
        .relative()
        .w_full()
        .h(px(height))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap_1p5()
        .px_1()
        .overflow_hidden()
        .rounded_sm()
        .border_2()
        .text_xs()
        .font_bold();

    let label = match app.update_ui.phase {
        UpdatePhase::Downloading => {
            let received = app.update_ui.progress.received.load(Ordering::Relaxed);
            let total = app.update_ui.progress.total.load(Ordering::Relaxed);
            let fraction = if total == 0 {
                0.0
            } else {
                (received as f32 / total as f32).min(1.0)
            };
            return frame
                .border_color(orange)
                .text_color(foreground)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .h_full()
                        .w(relative(fraction))
                        .bg(orange.opacity(0.5)),
                )
                .child(
                    div()
                        .relative()
                        .child(progress_label(received, total, collapsed)),
                )
                .into_any_element();
        }
        UpdatePhase::Installing => {
            return frame
                .border_color(orange)
                .text_color(foreground)
                .bg(orange.opacity(0.5))
                .when(!collapsed, |el| el.child(tr(app.lang, "upd.installing")))
                .when(collapsed, |el| el.child(Icon::new(IconName::RefreshCw)))
                .into_any_element();
        }
        UpdatePhase::Ready(_) => tr(app.lang, "upd.restart").to_string(),
        UpdatePhase::Idle | UpdatePhase::Failed(_) => format!(
            "{} {}",
            tr(app.lang, "upd.cta_to"),
            app.update_target().unwrap_or_default()
        ),
    };

    let level = pulse_level(app.update_ui.pulse_epoch.elapsed());
    frame
        .bg(mix(ORANGE, ORANGE_DEEP, level))
        .border_color(mix(ORANGE, ORANGE_LIGHT, level))
        .text_color(gpui_kit::white())
        .cursor_pointer()
        .on_click(cx.listener(|this, _, window, cx| {
            this.trigger_remote_upgrade(window, cx);
        }))
        .child(Icon::new(IconName::ArrowUp))
        .when(!collapsed, |el| {
            el.child(div().min_w_0().truncate().child(label))
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    // Not `super::*`, which would pull in GPUI's `test` attribute.
    use std::time::Duration;

    use super::{PULSE_PERIOD, progress_label, pulse_level};

    #[test]
    fn pulses_smoothly_once_per_period() {
        assert!(pulse_level(Duration::ZERO) < 0.001);
        assert!(pulse_level(PULSE_PERIOD / 2) > 0.999);
        assert!(pulse_level(PULSE_PERIOD) < 0.001);
        // No more than three flashes per second, the photosensitivity limit.
        assert!(PULSE_PERIOD >= Duration::from_millis(334));
    }

    #[test]
    fn progress_shows_percent_and_megabytes() {
        let total = 60 * 1024 * 1024;
        assert_eq!(
            progress_label(total / 2, total, false),
            "50% · 30.0 / 60.0 MB"
        );
        assert_eq!(progress_label(total, total, true), "100%");
        assert_eq!(progress_label(0, 0, false), "0%");
    }
}
