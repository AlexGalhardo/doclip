//! Error report settings card, the "Report" notification and playback failure capture.

use std::time::Duration;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::InputState;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::i18n::{Lang, tr};
use crate::licenses::{ECOSYSTEM_LINKS, GITHUB_ISSUES_URL};
use crate::telemetry::{self, RecentError, Reporter};
use crate::ui::DoClipApp;
use crate::ui::common::PageId;
use crate::ui::components::ButtonKind;

const SHOWN_ERRORS: usize = 50;

pub struct ReportUiState {
    pub enabled: bool,
    pub token_input: Entity<InputState>,
    has_token: bool,
    testing: bool,
    recent: Vec<RecentError>,
}

impl ReportUiState {
    pub fn new(
        enabled: bool,
        lang: Lang,
        window: &mut Window,
        cx: &mut Context<DoClipApp>,
    ) -> Self {
        let token_input = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(tr(lang, "report.token_placeholder"))
        });
        let reporter = telemetry::installed();
        Self {
            enabled,
            token_input,
            has_token: reporter.is_some_and(Reporter::has_token),
            testing: false,
            recent: reporter.map(Reporter::recent).unwrap_or_default(),
        }
    }
}

impl DoClipApp {
    /// Offers the "Report" notification and keeps the Settings list current.
    pub(crate) fn start_report_monitor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                let alive = this.update_in(cx, |app, window, cx| {
                    let Some(reporter) = telemetry::installed() else {
                        return;
                    };
                    if let Some(entry) = reporter.take_prompt() {
                        app.prompt_report(&entry, window, cx);
                    }
                    if app.active_page == PageId::ReportBug {
                        let recent = reporter.recent();
                        if recent != app.report_ui.recent {
                            app.report_ui.recent = recent;
                            cx.notify();
                        }
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// The browser only opens when the user presses the button.
    fn prompt_report(&self, entry: &RecentError, window: &mut Window, cx: &mut Context<Self>) {
        let url = entry.url.clone();
        let label = tr(self.lang, "report.action");
        let note = Notification::warning(tr(self.lang, "report.prompt"))
            .title(format!("{} · {}", entry.area, entry.summary))
            .action(move |_, _, cx| {
                let url = url.clone();
                Button::new("report-error")
                    .primary()
                    .label(label)
                    .on_click(cx.listener(move |note, _, window, cx| {
                        cx.open_url(&url);
                        note.dismiss(window, cx);
                    }))
            });
        window.push_notification(note, cx);
    }

    pub(crate) fn report_playback_failure(&self, message: &str) {
        let session = self.session();
        let title = session
            .asset
            .as_ref()
            .map_or(session.local_title.as_str(), |asset| asset.title.as_str());
        let kind = if session.is_audio() { "audio" } else { "video" };
        // The caller already shows the error; this only files the report.
        let _ = telemetry::watch_media::<()>(
            "playback",
            &self.tools,
            &[title],
            &[("media", kind)],
            Err(message.to_string()),
        );
    }

    fn toggle_error_reports(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let saved = self.backend.load_prefs().and_then(|mut prefs| {
            prefs.error_reports = !self.report_ui.enabled;
            self.backend
                .save_prefs(&prefs)
                .map(|()| prefs.error_reports)
        });
        match saved {
            Ok(enabled) => self.report_ui.enabled = enabled,
            Err(err) => self.toast_error(err, window, cx),
        }
        cx.notify();
    }

    fn save_report_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(reporter) = telemetry::installed() else {
            return;
        };
        let value = self.report_ui.token_input.read(cx).value().to_string();
        match reporter.save_token(&value) {
            Ok(()) => {
                self.report_ui
                    .token_input
                    .update(cx, |input, cx| input.set_value("", window, cx));
                self.report_ui.has_token = true;
                self.toast_success(tr(self.lang, "report.token_saved"), window, cx);
            }
            Err(err) => self.toast_error(tr(self.lang, err.label_key()), window, cx),
        }
    }

    fn remove_report_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(reporter) = telemetry::installed() else {
            return;
        };
        match reporter.remove_token() {
            Ok(()) => {
                self.report_ui.has_token = false;
                self.toast_success(tr(self.lang, "report.token_removed"), window, cx);
            }
            Err(err) => self.toast_error(tr(self.lang, err.label_key()), window, cx),
        }
    }

    fn copy_all_error_logs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let lang = self.lang;
        let recent = telemetry::installed()
            .map(Reporter::recent)
            .unwrap_or_else(|| self.report_ui.recent.clone());
        if recent.is_empty() {
            self.toast_info(tr(lang, "bug.no_logs"), window, cx);
            return;
        }
        let mut lines = Vec::with_capacity(recent.len() + 2);
        lines.push(format!(
            "DoClip v{} ({})",
            crate::VERSION,
            crate::BUILD_DISPLAY
        ));
        lines.push(format!(
            "OS: {} ({})",
            std::env::consts::OS,
            std::env::consts::ARCH
        ));
        for entry in &recent {
            lines.push(format!(
                "[{}] {} | {} (x{}) | {}",
                entry.at,
                entry.area,
                entry.summary,
                entry.count,
                tr(lang, entry.status.label_key())
            ));
        }
        cx.write_to_clipboard(ClipboardItem::new_string(lines.join("\n")));
        self.toast_success(tr(lang, "bug.logs_copied"), window, cx);
    }

    fn test_report_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(reporter) = telemetry::installed() else {
            return;
        };
        let candidate = self.report_ui.token_input.read(cx).value().to_string();
        self.report_ui.testing = true;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { reporter.test_token(&candidate) })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                app.report_ui.testing = false;
                match result {
                    Ok(()) => app.toast_success(tr(app.lang, "report.token_ok"), window, cx),
                    Err(err) => app.toast_error(tr(app.lang, err.label_key()), window, cx),
                }
            });
        })
        .detach();
    }
}

/// Dedicated Report Bug page: GitHub Issues CTA, automatic reporting, optional PAT, and sanitized logs.
pub(crate) fn render_report_bug_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let state = &app.report_ui;

    let toggle = look
        .switch("bug-report-toggle", tr(lang, "report.title"), state.enabled)
        .on_click(cx.listener(|this, _, window, cx| this.toggle_error_reports(window, cx)));

    let errors = state
        .recent
        .iter()
        .take(SHOWN_ERRORS)
        .enumerate()
        .map(|(index, entry)| {
            let url = entry.url.clone();
            let action = if entry.status.needs_user() {
                "report.action"
            } else {
                "report.view"
            };
            let line = format!(
                "{} · {} · {}× · {} · {}",
                entry.area,
                entry.summary,
                entry.count,
                tr(lang, entry.status.label_key()),
                entry.at
            );
            h_flex()
                .w_full()
                .justify_between()
                .gap(look.px(10.0))
                .py(look.px(6.0))
                .border_t_1()
                .border_color(look.ui.line)
                .child(look.text(text::LABEL, look.ui.muted, line).flex_1())
                .when(!url.is_empty(), |row| {
                    row.child(
                        look.button(
                            ("bug-report-open", index),
                            ButtonKind::Quiet,
                            Some(LucideIcon::ExternalLink),
                            tr(lang, action),
                        )
                        .on_click(move |_, _, cx| cx.open_url(&url)),
                    )
                })
        })
        .collect::<Vec<_>>();
    let none = errors.is_empty();

    let token_actions = h_flex()
        .flex_wrap()
        .gap(look.px(8.0))
        .child(
            look.button(
                "bug-report-save",
                ButtonKind::Secondary,
                None,
                tr(lang, "report.token_save"),
            )
            .on_click(cx.listener(|this, _, window, cx| this.save_report_token(window, cx))),
        )
        .child(
            look.button(
                "bug-report-test",
                ButtonKind::Secondary,
                None,
                tr(lang, "report.token_test"),
            )
            .disabled(state.testing)
            .on_click(cx.listener(|this, _, window, cx| this.test_report_token(window, cx))),
        )
        .when(state.has_token, |row| {
            row.child(
                look.button(
                    "bug-report-remove",
                    ButtonKind::Quiet,
                    None,
                    tr(lang, "report.token_remove"),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.remove_report_token(window, cx);
                })),
            )
        });

    let github_card = look.panel().w_full().p(look.px(20.0)).child(
        v_flex()
            .w_full()
            .gap(look.px(12.0))
            .child(
                look.text(text::SECTION, look.ui.text, tr(lang, "bug.github_section"))
                    .font_bold(),
            )
            .child(look.text(text::SUPPORT, look.ui.muted, tr(lang, "bug.github_desc")))
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(look.px(10.0))
                    .child(
                        look.button(
                            "bug-open-github",
                            ButtonKind::Primary,
                            Some(LucideIcon::ExternalLink),
                            tr(lang, "bug.open_github"),
                        )
                        .on_click(|_, _, cx| cx.open_url(GITHUB_ISSUES_URL)),
                    )
                    .child(
                        look.button(
                            "bug-copy-all-logs",
                            ButtonKind::Secondary,
                            Some(LucideIcon::Copy),
                            tr(lang, "bug.copy_all_logs"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.copy_all_error_logs(window, cx);
                        })),
                    ),
            ),
    );

    let settings_card = look.panel().w_full().p(look.px(20.0)).child(
        v_flex()
            .w_full()
            .gap(look.px(12.0))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_start()
                    .gap(look.px(16.0))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(look.px(4.0))
                            .child(
                                look.text(text::SECTION, look.ui.text, tr(lang, "report.title"))
                                    .font_bold(),
                            )
                            .child(look.text(
                                text::SUPPORT,
                                look.ui.muted,
                                tr(lang, "report.desc"),
                            )),
                    )
                    .child(toggle),
            )
            .child(
                look.field(
                    tr(lang, "report.token_label"),
                    look.input(&state.token_input, None).mask_toggle(),
                    state
                        .has_token
                        .then(|| tr(lang, "report.token_saved").into()),
                ),
            )
            .child(token_actions)
            .child(look.text(text::LABEL, look.ui.dim, tr(lang, "report.hint"))),
    );

    let logs_card = look.panel().w_full().p(look.px(20.0)).child(
        v_flex()
            .w_full()
            .gap(look.px(8.0))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        look.text(text::SECTION, look.ui.text, tr(lang, "report.recent"))
                            .font_bold(),
                    )
                    .child(
                        look.button(
                            "bug-copy-logs-inline",
                            ButtonKind::Quiet,
                            Some(LucideIcon::Copy),
                            tr(lang, "bug.copy_all_logs"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.copy_all_error_logs(window, cx);
                        })),
                    ),
            )
            .when(none, |list| {
                list.child(look.text(text::SUPPORT, look.ui.muted, tr(lang, "bug.no_logs")))
            })
            .children(errors),
    );

    let eco_card =
        look.panel().w_full().p(look.px(20.0)).child(
            h_flex()
                .w_full()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(look.px(12.0))
                .child(
                    look.text(text::BODY, look.ui.text, tr(lang, "bug.ecosystem"))
                        .font_semibold(),
                )
                .child(h_flex().gap(look.px(8.0)).children(
                    ECOSYSTEM_LINKS.iter().enumerate().map(|(idx, link)| {
                        let url = link.url;
                        look.button(
                            ("bug-eco", idx),
                            ButtonKind::Secondary,
                            Some(LucideIcon::ExternalLink),
                            link.label,
                        )
                        .on_click(move |_, _, cx| cx.open_url(url))
                    }),
                )),
        );

    div().size_full().min_h_0().child(
        v_flex()
            .size_full()
            .overflow_y_scrollbar()
            .gap(look.px(16.0))
            .child(
                v_flex()
                    .w_full()
                    .max_w(look.px(920.0))
                    .gap(look.px(16.0))
                    .child(github_card)
                    .child(settings_card)
                    .child(logs_card)
                    .child(eco_card),
            )
            .child(app.mini_room()),
    )
}
