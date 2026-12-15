use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::ui::MemeVaultApp;
use crate::ui::common::{emerald_text, indigo, red_text};

const HISTORY_FILTERS: &[(&str, &str)] = &[
    ("all", "All"),
    ("download_completed", "Downloads"),
    ("video_edited", "Edits"),
    ("video_split_60s", "60s Splits"),
    ("audio_extracted_mp3", "MP3 Audio"),
    ("vault_created", "Folders"),
    ("category_created", "Categories"),
    ("asset_renamed", "Renames"),
    ("asset_moved", "Moves"),
    ("asset_deleted", "Deletions"),
];

pub fn render_history_page(app: &MemeVaultApp, cx: &mut Context<MemeVaultApp>) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let dark = app.dark;
    let active_filter = app.history_filter.clone();

    let entries: Vec<_> = app
        .history_entries
        .iter()
        .filter(|e| active_filter == "all" || e.action == active_filter)
        .cloned()
        .collect();

    v_flex()
        .w_full()
        .gap_4()
        .child(
            h_flex()
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap_2()
                .p_3()
                .rounded_xl()
                .border_1()
                .border_color(theme.border)
                .bg(theme.secondary)
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap_1p5()
                        .children(HISTORY_FILTERS.iter().map(|&(code, label)| {
                            let active = active_filter == code;
                            let code_str = code.to_string();
                            Button::new(format!("hist-filter-{code}"))
                                .small()
                                .when(active, ButtonVariants::primary)
                                .when(!active, |b| b.outline())
                                .label(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.history_filter = code_str.clone();
                                    this.refresh_history();
                                    cx.notify();
                                }))
                        })),
                )
                .child(
                    Button::new("hist-refresh")
                        .outline()
                        .small()
                        .icon(IconName::RefreshCw)
                        .label("Refresh")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.refresh_history();
                            cx.notify();
                        })),
                ),
        )
        .child(
            v_flex()
                .w_full()
                .gap_2()
                .when(entries.is_empty(), |el| {
                    el.child(
                        div()
                            .p_6()
                            .rounded_xl()
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.secondary)
                            .text_sm()
                            .text_color(muted)
                            .child("No activity recorded yet. Create a folder, download a video, edit or extract audio to see entries here."),
                    )
                })
                .children(entries.into_iter().map(|entry| {
                    let badge_color = if entry.action.contains("deleted") {
                        red_text(dark)
                    } else if entry.action.contains("created")
                        || entry.action.contains("completed")
                        || entry.action.contains("extracted")
                    {
                        emerald_text(dark)
                    } else {
                        indigo()
                    };

                    h_flex()
                        .w_full()
                        .p_3()
                        .gap_3()
                        .justify_between()
                        .items_center()
                        .rounded_xl()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.secondary)
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .px_2()
                                                .py_0p5()
                                                .rounded_full()
                                                .bg(theme.background)
                                                .border_1()
                                                .border_color(badge_color)
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(badge_color)
                                                .child(entry.action.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_bold()
                                                .truncate()
                                                .child(entry.title.clone()),
                                        ),
                                )
                                .when(!entry.details.is_empty(), |col| {
                                    col.child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .truncate()
                                            .child(entry.details.clone()),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(muted)
                                .child(entry.created_at),
                        )
                })),
        )
}
