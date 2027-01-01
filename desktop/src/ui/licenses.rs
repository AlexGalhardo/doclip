//! Open-source Licenses screen aligned with Toolsusy's layout:
//! 1. Project license + copyleft notice card
//! 2. Divided open-source software & fonts list with SPDX badges and project site links

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::i18n::{Lang, tr};
use crate::licenses::{LicenseEntry, component_licenses, copyleft_licenses, project_license};
use crate::ui::DoClipApp;
use crate::ui::components::{ButtonKind, Look};

enum BadgeTone {
    Accent,
    Muted,
    Warn,
}

fn spdx_badge(look: Look, label: &'static str, tone: BadgeTone) -> Div {
    let (bg, border, fg) = match tone {
        BadgeTone::Accent => (look.ui.soft, look.ui.soft, look.ui.accent),
        BadgeTone::Muted => (look.ui.raised, look.ui.line, look.ui.muted),
        BadgeTone::Warn => (look.ui.warn_soft, look.ui.warn, look.ui.warn),
    };
    div()
        .px(look.px(8.0))
        .py(look.px(2.0))
        .rounded(look.px(6.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex_shrink_0()
        .child(look.text(text::LABEL, fg, label).font_semibold())
}

fn render_license_row(look: Look, lang: Lang, idx: usize, entry: &LicenseEntry) -> Div {
    let url = entry.url;
    let tone = if entry.copyleft {
        BadgeTone::Warn
    } else {
        BadgeTone::Muted
    };
    h_flex()
        .w_full()
        .px(look.px(18.0))
        .py(look.px(12.0))
        .items_center()
        .justify_between()
        .gap(look.px(14.0))
        .when(idx > 0, |row| row.border_t_1().border_color(look.ui.line))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(look.px(3.0))
                .child(
                    h_flex()
                        .gap(look.px(8.0))
                        .items_center()
                        .flex_wrap()
                        .child(
                            look.text(text::BODY, look.ui.text, entry.name)
                                .font_semibold(),
                        )
                        .child(spdx_badge(look, entry.spdx, tone)),
                )
                .child(look.text(text::SUPPORT, look.ui.muted, entry.purpose)),
        )
        .child(
            look.button(
                ("lic-open", idx),
                ButtonKind::Secondary,
                None,
                tr(lang, "licenses.website"),
            )
            .flex_shrink_0()
            .on_click(move |_, _, cx| cx.open_url(url)),
        )
}

pub(crate) fn render_licenses_page(app: &DoClipApp, _cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;

    let project = project_license();
    let copyleft = copyleft_licenses();
    let components = component_licenses();
    let project_url = project.url;

    let copyleft_names = copyleft
        .iter()
        .map(|entry| format!("{} ({})", entry.name, entry.spdx))
        .collect::<Vec<_>>()
        .join(", ");
    let copyleft_text = tr(lang, "licenses.copyleft_notice").replace("{list}", &copyleft_names);

    let project_card = look.panel().w_full().p(look.px(20.0)).child(
        v_flex()
            .w_full()
            .gap(look.px(12.0))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(look.px(10.0))
                    .child(
                        h_flex()
                            .gap(look.px(10.0))
                            .items_center()
                            .child(
                                look.text(text::SECTION, look.ui.text, project.name)
                                    .font_bold(),
                            )
                            .child(spdx_badge(look, project.spdx, BadgeTone::Accent)),
                    )
                    .child(
                        look.button(
                            "lic-open-source",
                            ButtonKind::Secondary,
                            Some(LucideIcon::Globe),
                            tr(lang, "licenses.open_source"),
                        )
                        .on_click(move |_, _, cx| cx.open_url(project_url)),
                    ),
            )
            .child(look.text(text::SUPPORT, look.ui.muted, tr(lang, "licenses.app_note")))
            .when(!copyleft.is_empty(), |card| {
                card.child(
                    h_flex()
                        .w_full()
                        .px(look.px(12.0))
                        .py(look.px(10.0))
                        .rounded(look.px(8.0))
                        .bg(look.ui.warn_soft)
                        .border_1()
                        .border_color(look.ui.warn)
                        .gap(look.px(10.0))
                        .items_start()
                        .child(
                            Icon::new(LucideIcon::TriangleAlert)
                                .size(look.px(16.0))
                                .text_color(look.ui.warn)
                                .flex_shrink_0(),
                        )
                        .child(
                            look.text(text::SUPPORT, look.ui.text, copyleft_text)
                                .flex_1(),
                        ),
                )
            }),
    );

    let count_label =
        tr(lang, "licenses.components_count").replace("{n}", &components.len().to_string());

    let components_card = look.panel().w_full().child(
        v_flex()
            .w_full()
            .child(
                h_flex()
                    .w_full()
                    .px(look.px(18.0))
                    .py(look.px(12.0))
                    .border_b_1()
                    .border_color(look.ui.line)
                    .justify_between()
                    .items_center()
                    .child(
                        look.text(
                            text::BODY,
                            look.ui.text,
                            tr(lang, "licenses.components_heading"),
                        )
                        .font_semibold(),
                    )
                    .child(look.text(text::LABEL, look.ui.dim, count_label)),
            )
            .children(
                components
                    .iter()
                    .enumerate()
                    .map(|(idx, entry)| render_license_row(look, lang, idx, entry)),
            ),
    );

    div().size_full().min_h_0().child(
        v_flex()
            .size_full()
            .overflow_y_scrollbar()
            .gap(look.px(16.0))
            .child(
                v_flex()
                    .w_full()
                    .max_w(look.px(880.0))
                    .gap(look.px(16.0))
                    .child(project_card)
                    .child(components_card),
            )
            .child(app.mini_room()),
    )
}
