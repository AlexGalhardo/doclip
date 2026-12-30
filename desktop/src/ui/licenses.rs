//! Open-source Licenses screen: copyleft notice banner and scrollable 2-column grid of credits.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{StyledExt as _, h_flex, v_flex};
use gpui_kit::*;

use crate::design::text;
use crate::i18n::tr;
use crate::licenses::{COPYLEFT_NOTICE, LicenseEntry, all_licenses};
use crate::ui::DoClipApp;
use crate::ui::components::{ButtonKind, Look, Tone};

fn render_license_card(
    look: Look,
    lang: crate::i18n::Lang,
    idx: usize,
    entry: &LicenseEntry,
) -> Div {
    let url = entry.url;
    look.panel()
        .flex_1()
        .min_w(look.px(320.0))
        .p(look.px(18.0))
        .child(
            v_flex()
                .w_full()
                .gap(look.px(10.0))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap(look.px(10.0))
                        .child(
                            look.text(text::SECTION, look.ui.text, entry.name)
                                .font_bold()
                                .flex_1(),
                        )
                        .child(
                            div()
                                .px(look.px(10.0))
                                .py(look.px(3.0))
                                .rounded(look.px(12.0))
                                .bg(look.ui.soft)
                                .child(
                                    look.text(text::LABEL, look.ui.accent, entry.spdx)
                                        .font_semibold(),
                                ),
                        ),
                )
                .child(look.text(text::SUPPORT, look.ui.muted, entry.purpose))
                .child(
                    h_flex().w_full().justify_end().child(
                        look.button(
                            ("lic-open", idx),
                            ButtonKind::Quiet,
                            Some(LucideIcon::ExternalLink),
                            tr(lang, "licenses.open_project"),
                        )
                        .on_click(move |_, _, cx| cx.open_url(url)),
                    ),
                ),
        )
}

pub(crate) fn render_licenses_page(app: &DoClipApp, _cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;

    let notice = look.status_bar(
        Tone::Info,
        format!("{}: {}", tr(lang, "licenses.notice_title"), COPYLEFT_NOTICE),
        None,
    );

    let cards = all_licenses()
        .iter()
        .enumerate()
        .map(|(idx, entry)| render_license_card(look, lang, idx, entry));

    div().size_full().min_h_0().child(
        v_flex()
            .size_full()
            .overflow_y_scrollbar()
            .gap(look.px(16.0))
            .child(
                v_flex()
                    .w_full()
                    .max_w(look.px(1100.0))
                    .gap(look.px(16.0))
                    .child(notice)
                    .child(
                        h_flex()
                            .w_full()
                            .flex_wrap()
                            .items_stretch()
                            .gap(look.px(14.0))
                            .children(cards),
                    ),
            )
            .child(app.mini_room()),
    )
}
