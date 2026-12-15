use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{MediaAsset, format_bytes, format_duration, plan_60s_splits};
use crate::i18n::tr;
use crate::ui::MemeVaultApp;
use crate::ui::common::{emerald_text, labeled_field};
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
    pub fn new(window: &mut Window, cx: &mut Context<MemeVaultApp>) -> Self {
        let base_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Nome base dos clipes (ex.: reels_meme)")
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

pub fn render_split60_page(app: &MemeVaultApp, cx: &mut Context<MemeVaultApp>) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let danger = theme.danger;
    let dark = app.dark;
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
    let selected_cat = app
        .split_ui
        .target_category_id
        .or_else(|| snap.categories.first().map(|c| c.id));

    let active_duration = if app.split_ui.local_file.is_some() {
        app.split_ui.local_duration
    } else if let Some(aid) = app.split_ui.selected_asset_id {
        mp4_assets
            .iter()
            .find(|a| a.id == aid)
            .map_or(0.0, |a| a.duration_secs)
    } else {
        0.0
    };

    let plan_result = if active_duration > 0.0 {
        Some(plan_60s_splits(active_duration))
    } else {
        None
    };

    h_flex()
        .w_full()
        .items_start()
        .gap_5()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_4()
                .child(
                    v_flex()
                        .p_5()
                        .gap_4()
                        .rounded_xl()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.secondary)
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .text_base()
                                        .font_bold()
                                        .child("Corte Automático 60 Segundos (Instagram Reels)"),
                                )
                                .child(
                                    Button::new("split-pick-file")
                                        .outline()
                                        .icon(IconName::FolderOpen)
                                        .label("Upload de Vídeo (> 1 min)")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.pick_split60_local_video(window, cx);
                                        })),
                                ),
                        )
                        .child(
                            div().text_xs().text_color(muted).child(
                                if let Some(local) = &app.split_ui.local_file {
                                    format!(
                                        "Selecionado: {} (Duração: {})",
                                        local
                                            .file_name()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("video.mp4"),
                                        format_duration(active_duration)
                                    )
                                } else if let Some(aid) = app.split_ui.selected_asset_id
                                    && let Some(a) = mp4_assets.iter().find(|x| x.id == aid)
                                {
                                    format!(
                                        "Do Vault: {} (Duração: {}, {})",
                                        a.title,
                                        format_duration(a.duration_secs),
                                        format_bytes(a.size_bytes)
                                    )
                                } else {
                                    "Envie um vídeo com mais de 1 minuto (até 10 minutos). Ex.: 2m25s gera 3 vídeos (60s + 60s + 25s).".into()
                                },
                            ),
                        )
                        .when(!mp4_assets.is_empty(), |el| {
                            el.child(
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
                                                this.select_split_vault_asset(asset_clone.clone(), window, cx);
                                            }))
                                    })),
                            )
                        })
                        // Live split plan preview
                        .when_some(plan_result, |el, res| match res {
                            Ok(segments) => el.child(
                                v_flex()
                                    .p_3()
                                    .gap_1()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(emerald_text(dark))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_bold()
                                            .text_color(emerald_text(dark))
                                            .child(format!(
                                                "Prévia do corte: serão gerados {} vídeos automaticamente:",
                                                segments.len()
                                            )),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_wrap()
                                            .gap_2()
                                            .children(segments.into_iter().map(|seg| {
                                                div()
                                                    .px_2()
                                                    .py_1()
                                                    .rounded_md()
                                                    .bg(theme.background)
                                                    .text_xs()
                                                    .child(format!(
                                                        "Parte {}: {} → {} ({:.0}s)",
                                                        seg.index,
                                                        format_duration(seg.start_secs),
                                                        format_duration(seg.end_secs),
                                                        seg.duration_secs
                                                    ))
                                            })),
                                    ),
                            ),
                            Err(msg) => el.child(
                                div()
                                    .p_3()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(danger)
                                    .text_xs()
                                    .text_color(danger)
                                    .child(msg),
                            ),
                        })
                        .child(labeled_field(
                            "Base file name * (4–128 chars — clips saved as <name>_parte01.mp4, ...)",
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
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(crate::ui::common::indigo())
                                    .bg(theme.background)
                                    .child(
                                        Spinner::new()
                                            .small()
                                            .color(crate::ui::common::indigo()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(crate::ui::common::indigo())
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
                                    tr(lang, "proc.splitting")
                                } else {
                                    tr(lang, "split.run")
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.start_split60(window, cx);
                                })),
                        ),
                )
                // Generated clips list
                .when(!app.split_ui.generated_clips.is_empty(), |el| {
                    el.child(
                        v_flex()
                            .p_4()
                            .gap_2()
                            .rounded_xl()
                            .border_1()
                            .border_color(emerald_text(dark))
                            .bg(theme.secondary)
                            .child(
                                div()
                                    .text_sm()
                                    .font_bold()
                                    .text_color(emerald_text(dark))
                                    .child(format!(
                                        "{} partes geradas e salvas no Vault:",
                                        app.split_ui.generated_clips.len()
                                    )),
                            )
                            .children(app.split_ui.generated_clips.iter().map(|clip| {
                                let id = clip.id;
                                let c = clip.clone();
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .p_2()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(theme.border)
                                    .child(
                                        div().text_xs().child(format!(
                                            "{} · {} · {} · {}",
                                            clip.file_name,
                                            format_duration(clip.duration_secs),
                                            format_bytes(clip.size_bytes),
                                            clip.created_at
                                        )),
                                    )
                                    .child(
                                        Button::new(format!("split-play-{id}"))
                                            .outline()
                                            .small()
                                            .icon(IconName::Play)
                                            .label("Assistir")
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.select_and_play_asset(
                                                    c.clone(),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                            })),
                    )
                }),
        )
        .child(v_flex().w(px(450.)).flex_shrink_0().child(render_preview_panel(app, cx)))
}
