use std::path::Path;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::i18n::tr;
use crate::services::backend::reveal_in_explorer;
use crate::ui::DoClipApp;
use crate::ui::common::{emerald_text, indigo, red_text};
use crate::ui::preview::render_preview_panel;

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

pub fn render_history_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let border = theme.border;
    let bg_secondary = theme.secondary;
    let bg_primary = theme.background;
    let fg = theme.foreground;
    let dark = app.dark;
    let lang = app.lang;
    let active_filter = app.history_filter.clone();
    let playing_asset_id = app.preview.asset.as_ref().map(|a| a.id);

    let entries: Vec<_> = app
        .history_entries
        .iter()
        .filter(|e| active_filter == "all" || e.action == active_filter)
        .cloned()
        .collect();

    v_flex()
        .w_full()
        .gap_4()
        // Filter Bar
        .child(
            h_flex()
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap_2()
                .p_3()
                .rounded_md()
                .border_1()
                .border_color(border)
                .bg(bg_secondary)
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
                            this.reload_snapshot();
                            cx.notify();
                        })),
                ),
        )
        // Inline Video/Audio Preview when user clicks Play on a History entry
        .when(app.preview.asset.is_some(), |col| {
            col.child(
                v_flex()
                    .w_full()
                    .p_4()
                    .gap_3()
                    .rounded_md()
                    .border_1()
                    .border_color(border)
                    .bg(bg_secondary)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_sm()
                                    .font_bold()
                                    .child(tr(lang, "vault.col_preview")),
                            )
                            .child(
                                Button::new("hist-close-preview")
                                    .outline()
                                    .xsmall()
                                    .icon(IconName::Close)
                                    .label(tr(lang, "btn.close"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.stop_video_player(window, cx);
                                        this.preview.clear();
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(render_preview_panel(app, cx)),
            )
        })
        // Activity Log Entries
        .child(
            v_flex()
                .w_full()
                .gap_2()
                .when(entries.is_empty(), |el| {
                    el.child(
                        div()
                            .p_6()
                            .rounded_md()
                            .border_1()
                            .border_color(border)
                            .bg(bg_secondary)
                            .text_sm()
                            .text_color(muted)
                            .child("No activity recorded yet. Create a folder, download a video, edit or extract audio to see entries here."),
                    )
                })
                .children(entries.into_iter().map(|entry| {
                    let entry_id = entry.id;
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
                    let has_link = !entry.source_url.trim().is_empty();
                    let link_for_copy = entry.source_url.clone();
                    let asset_exists = entry.asset_exists;
                    let asset_id_opt = entry.asset_id;
                    let file_path_for_os = entry.file_path.clone();
                    let is_playing =
                        asset_exists && asset_id_opt.is_some() && playing_asset_id == asset_id_opt;

                    v_flex()
                        .w_full()
                        .p_3()
                        .gap_2()
                        .rounded_md()
                        .border_1()
                        .border_color(if is_playing { fg } else { border })
                        .bg(bg_secondary)
                        .child(
                            h_flex()
                                .w_full()
                                .gap_3()
                                .justify_between()
                                .items_center()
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
                                                        .bg(bg_primary)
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
                                    h_flex()
                                        .flex_shrink_0()
                                        .items_center()
                                        .gap_2()
                                        // Play & View in Folder actions ONLY when asset still exists on disk and was not deleted
                                        .when(asset_exists, |actions| {
                                            let path_os = file_path_for_os.clone();
                                            actions
                                                .when_some(asset_id_opt, |row, aid| {
                                                    row.child(
                                                        Button::new(format!("hist-play-{entry_id}"))
                                                            .small()
                                                            .when(
                                                                is_playing,
                                                                ButtonVariants::primary,
                                                            )
                                                            .when(!is_playing, |b| b.outline())
                                                            .icon(IconName::Play)
                                                            .label(tr(lang, "btn.play"))
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    this.play_history_asset(
                                                                        aid, window, cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                    .child(
                                                        Button::new(format!(
                                                            "hist-view-folder-{entry_id}"
                                                        ))
                                                        .small()
                                                        .outline()
                                                        .icon(IconName::FolderOpen)
                                                        .label(tr(lang, "btn.view_in_folder"))
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                this.view_history_asset_in_folder(
                                                                    aid, window, cx,
                                                                );
                                                            },
                                                        )),
                                                    )
                                                })
                                                .when(!path_os.is_empty(), |row| {
                                                    row.child(
                                                        Button::new(format!(
                                                            "hist-reveal-os-{entry_id}"
                                                        ))
                                                        .small()
                                                        .ghost()
                                                        .icon(IconName::ExternalLink)
                                                        .label(tr(lang, "btn.open_folder"))
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                if let Err(err) =
                                                                    reveal_in_explorer(Path::new(
                                                                        &path_os,
                                                                    ))
                                                                {
                                                                    this.toast_error(
                                                                        err, window, cx,
                                                                    );
                                                                }
                                                            },
                                                        )),
                                                    )
                                                })
                                        })
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .text_xs()
                                                .text_color(muted)
                                                .child(entry.created_at.clone()),
                                        ),
                                ),
                        )
                        // Saved Download Link + Copy Link button
                        .when(has_link, |card| {
                            let copied_msg = tr(lang, "history.link_copied").to_string();
                            card.child(
                                h_flex()
                                    .w_full()
                                    .px_2p5()
                                    .py_1p5()
                                    .gap_2()
                                    .justify_between()
                                    .items_center()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(border)
                                    .bg(bg_primary)
                                    .child(
                                        h_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                Icon::new(IconName::Globe)
                                                    .xsmall()
                                                    .text_color(muted),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(fg)
                                                    .truncate()
                                                    .child(entry.source_url.clone()),
                                            ),
                                    )
                                    .child(
                                        Button::new(format!("hist-copy-link-{entry_id}"))
                                            .outline()
                                            .xsmall()
                                            .icon(IconName::Copy)
                                            .label(tr(lang, "btn.copy_link"))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    link_for_copy.clone(),
                                                ));
                                                this.toast_success(copied_msg.clone(), window, cx);
                                            })),
                                    ),
                            )
                        })
                })),
        )
}
