//! In-app Changelog screen: loads official GitHub Releases live (falling back to the embedded
//! `CHANGELOG.md` when offline).

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::changelog::{self, ChangelogRelease, ChangelogSection};
use crate::design::text;
use crate::i18n::{Lang, tr};
use crate::services::updater;
use crate::ui::DoClipApp;
use crate::ui::components::{ButtonKind, Look};

/// Live Changelog state: starts with embedded `CHANGELOG.md` and refreshes from GitHub Releases.
#[derive(Debug, Clone)]
pub struct ChangelogUiState {
    pub releases: Vec<ChangelogRelease>,
    pub loading: bool,
    pub from_github: bool,
    pub fetched_once: bool,
}

impl Default for ChangelogUiState {
    fn default() -> Self {
        Self {
            releases: changelog::all_releases(),
            loading: false,
            from_github: false,
            fetched_once: false,
        }
    }
}

fn localized_section_heading(lang: Lang, heading: &str) -> String {
    match heading.trim().to_ascii_lowercase().as_str() {
        "added" => tr(lang, "ui.changelog.added").to_string(),
        "changed" => tr(lang, "ui.changelog.changed").to_string(),
        "fixed" => tr(lang, "ui.changelog.fixed").to_string(),
        "removed" => tr(lang, "ui.changelog.removed").to_string(),
        "security" => tr(lang, "ui.changelog.security").to_string(),
        _ => heading.to_string(),
    }
}

fn section_tone_color(look: Look, heading: &str) -> Hsla {
    match heading.trim().to_ascii_lowercase().as_str() {
        "added" => look.ui.ok,
        "changed" => look.ui.info,
        "fixed" => look.ui.accent,
        "removed" => look.ui.warn,
        "security" => look.ui.danger,
        _ => look.ui.muted,
    }
}

fn render_section(look: Look, lang: Lang, section: &ChangelogSection) -> Div {
    let color = section_tone_color(look, &section.heading);
    let label = localized_section_heading(lang, &section.heading);

    v_flex()
        .w_full()
        .gap(look.px(6.0))
        .child(
            h_flex()
                .items_center()
                .gap(look.px(8.0))
                .child(div().size(look.px(8.0)).rounded_full().bg(color))
                .child(look.text(text::LABEL, color, label).font_semibold()),
        )
        .children(section.items.iter().map(|item| {
            h_flex()
                .w_full()
                .items_start()
                .gap(look.px(8.0))
                .pl(look.px(12.0))
                .child(look.text(text::SUPPORT, look.ui.dim, "•"))
                .child(
                    look.text(text::SUPPORT, look.ui.text, item.clone())
                        .flex_1(),
                )
        }))
}

fn render_release_card(
    look: Look,
    lang: Lang,
    idx: usize,
    release: &ChangelogRelease,
    cx: &mut Context<DoClipApp>,
) -> Div {
    let is_current = release.version == crate::VERSION;
    let version_label = format!("v{}", release.version);
    let url = release.html_url.clone();

    look.panel()
        .w_full()
        .p(look.px(20.0))
        .flex()
        .flex_col()
        .gap(look.px(14.0))
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap(look.px(12.0))
                .child(
                    h_flex()
                        .items_center()
                        .gap(look.px(10.0))
                        .child(
                            look.text(text::SECTION, look.ui.text, version_label)
                                .font_bold(),
                        )
                        .when(is_current, |row| {
                            row.child(
                                div()
                                    .px(look.px(10.0))
                                    .py(look.px(2.0))
                                    .rounded(look.px(12.0))
                                    .bg(look.ui.soft)
                                    .child(
                                        look.text(
                                            text::LABEL,
                                            look.ui.accent,
                                            tr(lang, "ui.changelog.current"),
                                        )
                                        .font_semibold(),
                                    ),
                            )
                        }),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap(look.px(10.0))
                        .when(!release.date.is_empty(), |row| {
                            row.child(look.text(text::LABEL, look.ui.dim, release.date.clone()))
                        })
                        .when(!url.is_empty(), |row| {
                            row.child(
                                look.icon_button(
                                    ("changelog-open", idx),
                                    tr(lang, "ui.changelog.open_github"),
                                    LucideIcon::ExternalLink,
                                )
                                .w(look.px(32.0))
                                .h(look.px(32.0))
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        if let Err(err) = updater::open_release_upgrade_url(&url) {
                                            this.toast_error(err, window, cx);
                                        }
                                    },
                                )),
                            )
                        }),
                ),
        )
        .children(
            release
                .sections
                .iter()
                .map(|sec| render_section(look, lang, sec)),
        )
}

pub(crate) fn render_changelog_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let state = &app.changelog_ui;
    let count_badge =
        tr(lang, "ui.changelog.releases_count").replace("{n}", &state.releases.len().to_string());

    div().size_full().min_h_0().child(
        v_flex()
            .size_full()
            .overflow_y_scrollbar()
            .gap(look.px(16.0))
            .pb(look.px(24.0))
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(look.px(12.0))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(look.px(10.0))
                            .child(look.text(text::SUPPORT, look.ui.muted, count_badge))
                            .when(state.from_github, |row| {
                                row.child(
                                    div()
                                        .px(look.px(10.0))
                                        .py(look.px(2.0))
                                        .rounded(look.px(12.0))
                                        .bg(look.ui.raised)
                                        .child(look.text(
                                            text::LABEL,
                                            look.ui.muted,
                                            tr(lang, "ui.changelog.source_github"),
                                        )),
                                )
                            }),
                    )
                    .child(
                        look.button(
                            "changelog-refresh",
                            ButtonKind::Secondary,
                            Some(LucideIcon::RefreshCw),
                            tr(lang, "ui.changelog.refresh"),
                        )
                        .loading(state.loading)
                        .disabled(state.loading)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.refresh_changelog_from_github(cx);
                        })),
                    ),
            )
            .children(
                state
                    .releases
                    .iter()
                    .enumerate()
                    .map(|(idx, release)| render_release_card(look, lang, idx, release, cx)),
            ),
    )
}
