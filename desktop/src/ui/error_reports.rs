//! Error report settings card, the "Report" notification and playback failure capture.

use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, WindowExt as _, h_flex,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::i18n::{Lang, tr};
use crate::telemetry::{self, RecentError, Reporter};
use crate::ui::DoClipApp;
use crate::ui::common::PageId;

const SHOWN_ERRORS: usize = 5;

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
                    if app.active_page == PageId::Configuracoes {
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

pub fn render_error_reports_card(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let theme = cx.theme();
    let (card_bg, subtle_bg, border, muted) = (
        theme.secondary,
        theme.background,
        theme.border,
        theme.muted_foreground,
    );
    let lang = app.lang;
    let state = &app.report_ui;

    let toggle = Button::new("cfg-report-toggle")
        .small()
        .label(tr(
            lang,
            if state.enabled {
                "report.on"
            } else {
                "report.off"
            },
        ))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_error_reports(window, cx)));
    let toggle = if state.enabled {
        toggle.primary()
    } else {
        toggle.outline()
    };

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
            h_flex()
                .gap_3()
                .justify_between()
                .items_center()
                .child(div().flex_1().min_w_0().text_xs().child(format!(
                    "{} · {} · {}× · {} · {}",
                    entry.area,
                    entry.summary,
                    entry.count,
                    tr(lang, entry.status.label_key()),
                    entry.at
                )))
                .when(!url.is_empty(), |row| {
                    row.child(
                        Button::new(format!("cfg-report-open-{index}"))
                            .outline()
                            .small()
                            .label(tr(lang, action))
                            .on_click(move |_, _, cx| cx.open_url(&url)),
                    )
                })
        });

    v_flex()
        .p_5()
        .rounded_md()
        .bg(card_bg)
        .border_1()
        .border_color(border)
        .gap_3()
        .child(
            h_flex()
                .justify_between()
                .items_start()
                .gap_4()
                .child(
                    v_flex()
                        .flex_1()
                        .gap_0p5()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .child(tr(lang, "report.title")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(tr(lang, "report.desc")),
                        ),
                )
                .child(toggle),
        )
        .child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .child(tr(lang, "report.token_label")),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div().flex_1().child(
                                Input::new(&state.token_input)
                                    .id("cfg-report-token")
                                    .mask_toggle(),
                            ),
                        )
                        .child(
                            Button::new("cfg-report-save")
                                .outline()
                                .small()
                                .label(tr(lang, "report.token_save"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.save_report_token(window, cx);
                                })),
                        )
                        .child(
                            Button::new("cfg-report-test")
                                .outline()
                                .small()
                                .disabled(state.testing)
                                .label(tr(lang, "report.token_test"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.test_report_token(window, cx);
                                })),
                        )
                        .when(state.has_token, |row| {
                            row.child(
                                Button::new("cfg-report-remove")
                                    .outline()
                                    .small()
                                    .label(tr(lang, "report.token_remove"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.remove_report_token(window, cx);
                                    })),
                            )
                        }),
                )
                .when(state.has_token, |col| {
                    col.child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .child(tr(lang, "report.token_saved")),
                    )
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(tr(lang, "report.hint")),
        )
        .child(
            v_flex()
                .p_3()
                .gap_2()
                .rounded_md()
                .bg(subtle_bg)
                .border_1()
                .border_color(border)
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .child(tr(lang, "report.recent")),
                )
                .when(state.recent.is_empty(), |list| {
                    list.child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(tr(lang, "report.none")),
                    )
                })
                .children(errors),
        )
}
