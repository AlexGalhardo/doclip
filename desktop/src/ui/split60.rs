use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    MediaAsset, format_bytes, format_duration, plan_60s_splits, sanitize_filename,
};
use crate::i18n::tr;
use crate::ui::DoClipApp;
use crate::ui::common::labeled_field;
use crate::ui::preview::render_preview_panel;

pub struct Split60UiState {
    pub selected_asset_id: Option<i64>,
    pub local_file: Option<PathBuf>,
    pub local_duration: f64,
    pub base_name_input: Entity<InputState>,
    pub target_vault_id: Option<i64>,
    pub target_category_id: Option<i64>,
    pub generated_clips: Vec<MediaAsset>,
    pub busy: bool,
}

impl Split60UiState {
    pub fn new(window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let base_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Base clip name (e.g. podcast_reels)")
        });
        Self {
            selected_asset_id: None,
            local_file: None,
            local_duration: 0.0,
            base_name_input,
            target_vault_id: None,
            target_category_id: None,
            generated_clips: Vec::new(),
            busy: false,
        }
    }
}

pub fn render_split60_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let border = cx.theme().border;
    let bg_secondary = cx.theme().secondary;
    let bg_primary = cx.theme().background;
    let fg = cx.theme().foreground;
    let muted = cx.theme().muted_foreground;
    let danger = cx.theme().danger;
    let lang = app.lang;
    let snap = &app.snapshot;

    let mp4_assets: Vec<_> = snap
        .assets
        .iter()
        .filter(|a| a.format.eq_ignore_ascii_case("mp4"))
        .cloned()
        .collect();
    let selected_vault = app
        .split_ui
        .target_vault_id
        .or_else(|| snap.vaults.first().map(|v| v.id));
    let selected_vault_name = selected_vault
        .and_then(|vid| snap.vaults.iter().find(|v| v.id == vid))
        .map_or_else(|| "vault".to_string(), |v| v.name.clone());
    let selected_cat = app
        .split_ui
        .target_category_id
        .or_else(|| snap.categories.first().map(|c| c.id));

    let (source_name, active_duration) = if let Some(local) = &app.split_ui.local_file {
        (
            local
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("video.mp4")
                .to_string(),
            app.split_ui.local_duration,
        )
    } else if let Some(aid) = app.split_ui.selected_asset_id
        && let Some(a) = mp4_assets.iter().find(|x| x.id == aid)
    {
        (a.file_name.clone(), a.duration_secs)
    } else {
        ("No eligible video selected".to_string(), 0.0)
    };

    let plan_result = if active_duration > 0.0 {
        Some(plan_60s_splits(active_duration))
    } else {
        None
    };

    let raw_base = app.split_ui.base_name_input.read(cx).value().to_string();
    let preview_prefix = if raw_base.trim().is_empty() {
        "clip".to_string()
    } else {
        sanitize_filename(&raw_base, "clip")
    };
    let planned_count = plan_result
        .as_ref()
        .and_then(|res| res.as_ref().ok())
        .map_or(0, Vec::len);

    v_flex()
        .w_full()
        .gap_4()
        // Top Header Bar (Clean Split60 v0.7.0)
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap_4()
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_xl()
                                .font_bold()
                                .child("60 Seconds Reels Splitter"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Automatically split videos between 1 and 10 minutes into exact 60-second parts ready for Instagram Reels."),
                        ),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            Button::new("split-pick-file")
                                .outline()
                                .icon(IconName::FolderOpen)
                                .label("Upload Video (> 1 min)")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.pick_split60_local_video(window, cx);
                                })),
                        )
                        .child(
                            Button::new("btn-header-split60")
                                .primary()
                                .disabled(app.split_ui.busy)
                                .loading(app.split_ui.busy)
                                .icon(IconName::RotateCw)
                                .label(if app.split_ui.busy {
                                    tr(lang, "proc.splitting").to_string()
                                } else if planned_count > 0 {
                                    format!("Split Into {planned_count} Reels")
                                } else {
                                    tr(lang, "split.run").to_string()
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.start_split60(window, cx);
                                })),
                        ),
                ),
        )
        // Main 2-Column Split Workbench: Left Planned 60s Parts | Right Sticky Selector & Preview
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_5()
                // Left Column: Planned 60-Second Chunks & Generated Clips
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_4()
                        .child(
                            v_flex()
                                .p_5()
                                .gap_3()
                                .rounded_md()
                                .border_1()
                                .border_color(border)
                                .bg(bg_secondary)
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .child(div().text_sm().font_bold().truncate().child(
                                            if active_duration > 0.0 {
                                                format!(
                                                    "{source_name} · {}",
                                                    format_duration(active_duration)
                                                )
                                            } else {
                                                source_name
                                            },
                                        ))
                                        .child(div().text_xs().text_color(muted).child(
                                            if planned_count > 0 {
                                                format!(
                                                    "{planned_count} parts · exports/{selected_vault_name}/video/"
                                                )
                                            } else {
                                                "Duration must be > 1 min and <= 10 min".to_string()
                                            },
                                        )),
                                )
                                .when(plan_result.is_none(), |el| {
                                    el.child(
                                        div()
                                            .p_4()
                                            .rounded_sm()
                                            .border_1()
                                            .border_color(border)
                                            .bg(bg_primary)
                                            .text_xs()
                                            .text_color(muted)
                                            .child("Choose a Vault clip on the right or upload a local video longer than 1 minute (max 10 minutes). Example: 2m25s creates 3 parts (60s + 60s + 25s)."),
                                    )
                                })
                                .when_some(plan_result, |el, res| match res {
                                    Ok(segments) => {
                                        let total_parts = segments.len();
                                        el.children(segments.into_iter().map(|seg| {
                                            let badge = format!("{}/{total_parts}", seg.index);
                                            let fname = format!(
                                                "{preview_prefix}_parte{:02}.mp4",
                                                seg.index
                                            );
                                            let range_desc = format!(
                                                "{} -> {} · {:.0}s",
                                                format_duration(seg.start_secs),
                                                format_duration(seg.end_secs),
                                                seg.duration_secs
                                            );
                                            h_flex()
                                                .p_3()
                                                .gap_3()
                                                .items_center()
                                                .justify_between()
                                                .rounded_sm()
                                                .border_1()
                                                .border_color(border)
                                                .bg(bg_primary)
                                                .child(
                                                    h_flex()
                                                        .gap_3()
                                                        .items_center()
                                                        .min_w_0()
                                                        .child(
                                                            div()
                                                                .px_2p5()
                                                                .py_1p5()
                                                                .rounded_md()
                                                                .bg(fg)
                                                                .text_color(bg_primary)
                                                                .text_xs()
                                                                .font_bold()
                                                                .child(badge),
                                                        )
                                                        .child(
                                                            v_flex()
                                                                .min_w_0()
                                                                .gap_0p5()
                                                                .child(
                                                                    div()
                                                                        .text_sm()
                                                                        .font_semibold()
                                                                        .truncate()
                                                                        .child(fname),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .text_xs()
                                                                        .text_color(muted)
                                                                        .child(range_desc),
                                                                ),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_semibold()
                                                        .text_color(muted)
                                                        .child(format!("{:.0}s", seg.duration_secs)),
                                                )
                                        }))
                                    }
                                    Err(msg) => el.child(
                                        div()
                                            .p_3()
                                            .rounded_sm()
                                            .border_1()
                                            .border_color(danger)
                                            .bg(bg_primary)
                                            .text_xs()
                                            .text_color(danger)
                                            .child(msg),
                                    ),
                                }),
                        )
                        // Generated Clips Result Panel
                        .when(!app.split_ui.generated_clips.is_empty(), |el| {
                            el.child(
                                v_flex()
                                    .p_5()
                                    .gap_2p5()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(fg)
                                    .bg(bg_secondary)
                                    .child(div().text_sm().font_bold().child(format!(
                                        "{} parts saved to Vault",
                                        app.split_ui.generated_clips.len()
                                    )))
                                    .children(app.split_ui.generated_clips.iter().map(|clip| {
                                        let id = clip.id;
                                        let c = clip.clone();
                                        h_flex()
                                            .justify_between()
                                            .items_center()
                                            .p_2p5()
                                            .rounded_sm()
                                            .border_1()
                                            .border_color(border)
                                            .bg(bg_primary)
                                            .child(
                                                v_flex()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_semibold()
                                                            .truncate()
                                                            .child(clip.file_name.clone()),
                                                    )
                                                    .child(div().text_xs().text_color(muted).child(
                                                        format!(
                                                            "{} · {} · {}",
                                                            format_duration(clip.duration_secs),
                                                            format_bytes(clip.size_bytes),
                                                            clip.created_at
                                                        ),
                                                    )),
                                            )
                                            .child(
                                                Button::new(format!("split-play-{id}"))
                                                    .outline()
                                                    .small()
                                                    .icon(IconName::Play)
                                                    .label(tr(lang, "btn.watch"))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            this.select_and_play_asset(
                                                                c.clone(),
                                                                window,
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                            )
                                    })),
                            )
                        }),
                )
                // Right Column: Sticky Clip Selector, Live Preview & Output Controls
                .child(
                    v_flex()
                        .w(px(app.display_profile.side_panel_w))
                        .flex_shrink_0()
                        .p_5()
                        .gap_4()
                        .rounded_md()
                        .border_1()
                        .border_color(border)
                        .bg(bg_secondary)
                        .when(!mp4_assets.is_empty(), |el| {
                            el.child(labeled_field(
                                "Vault Clips (.mp4)",
                                h_flex()
                                    .flex_wrap()
                                    .gap_1p5()
                                    .children(mp4_assets.iter().take(8).map(|asset| {
                                        let aid = asset.id;
                                        let active = app.split_ui.local_file.is_none()
                                            && app.split_ui.selected_asset_id == Some(aid);
                                        let asset_clone = asset.clone();
                                        Button::new(format!("split-src-{aid}"))
                                            .small()
                                            .when(active, ButtonVariants::primary)
                                            .when(!active, |b| b.outline())
                                            .label(format!(
                                                "{} ({})",
                                                asset.title,
                                                format_duration(asset.duration_secs)
                                            ))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.select_split_vault_asset(
                                                    asset_clone.clone(),
                                                    window,
                                                    cx,
                                                );
                                            }))
                                    })),
                                muted,
                            ))
                        })
                        .child(render_preview_panel(app, cx))
                        .child(labeled_field(
                            "Output Prefix (saved as <name>_parte01.mp4, ...)",
                            Input::new(&app.split_ui.base_name_input),
                            muted,
                        ))
                        .child(labeled_field(
                            tr(lang, "dl.vault_label"),
                            h_flex()
                                .flex_wrap()
                                .gap_1p5()
                                .children(snap.vaults.iter().map(|v| {
                                    let vid = v.id;
                                    let active = selected_vault == Some(vid);
                                    Button::new(format!("split-vault-{vid}"))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(v.name.clone())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.split_ui.target_vault_id = Some(vid);
                                            cx.notify();
                                        }))
                                })),
                            muted,
                        ))
                        .child(labeled_field(
                            tr(lang, "dl.category_label"),
                            h_flex()
                                .flex_wrap()
                                .gap_1p5()
                                .children(snap.categories.iter().map(|c| {
                                    let cid = c.id;
                                    let active = selected_cat == Some(cid);
                                    Button::new(format!("split-cat-{cid}"))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(c.name.clone())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.split_ui.target_category_id = Some(cid);
                                            cx.notify();
                                        }))
                                })),
                            muted,
                        ))
                        .when(app.split_ui.busy, |col| {
                            col.child(
                                h_flex()
                                    .p_3()
                                    .gap_2p5()
                                    .items_center()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(fg)
                                    .bg(bg_primary)
                                    .child(Spinner::new().small().color(fg))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .child(tr(lang, "proc.splitting")),
                                    ),
                            )
                        })
                        .child(
                            Button::new("btn-run-split60")
                                .primary()
                                .w_full()
                                .disabled(app.split_ui.busy)
                                .loading(app.split_ui.busy)
                                .icon(IconName::RotateCw)
                                .label(if app.split_ui.busy {
                                    tr(lang, "proc.splitting").to_string()
                                } else if planned_count > 0 {
                                    format!("Split Into {planned_count} Reels (60s)")
                                } else {
                                    tr(lang, "split.run").to_string()
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.start_split60(window, cx);
                                })),
                        ),
                ),
        )
}
