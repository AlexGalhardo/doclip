use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{MediaAsset, format_bytes, format_duration};
use crate::services::backend::{open_in_native_player, reveal_in_explorer};
use crate::ui::MemeVaultApp;
use crate::ui::common::parse_hex_color;

/// Metadata for a locally selected (unsaved) video preview.
#[derive(Debug, Clone)]
pub struct LocalPreview {
    pub path: PathBuf,
    pub title: String,
    pub duration: f64,
    pub size: u64,
    pub width: u32,
    pub height: u32,
    pub frame: Option<PathBuf>,
}

/// State for the inline GPUI video preview scrubber + full native player launcher.
#[derive(Debug, Clone, Default)]
pub struct PreviewState {
    pub asset: Option<MediaAsset>,
    pub local_path: Option<PathBuf>,
    pub local_title: String,
    pub local_duration: f64,
    pub local_size: u64,
    pub local_width: u32,
    pub local_height: u32,
    pub scrub_secs: f64,
    pub frame_image: Option<PathBuf>,
}

impl PreviewState {
    pub fn set_asset(&mut self, asset: MediaAsset) {
        let thumb =
            if !asset.thumbnail_path.is_empty() && PathBuf::from(&asset.thumbnail_path).is_file() {
                Some(PathBuf::from(&asset.thumbnail_path))
            } else {
                None
            };
        self.asset = Some(asset);
        self.local_path = None;
        self.scrub_secs = 0.0;
        self.frame_image = thumb;
    }

    pub fn set_local(&mut self, info: LocalPreview) {
        self.asset = None;
        self.local_path = Some(info.path);
        self.local_title = info.title;
        self.local_duration = info.duration;
        self.local_size = info.size;
        self.local_width = info.width;
        self.local_height = info.height;
        self.scrub_secs = 0.0;
        self.frame_image = info.frame;
    }

    #[must_use]
    pub fn active_path(&self) -> Option<PathBuf> {
        if let Some(asset) = &self.asset {
            Some(PathBuf::from(&asset.file_path))
        } else {
            self.local_path.clone()
        }
    }

    #[must_use]
    pub fn active_duration(&self) -> f64 {
        if let Some(asset) = &self.asset {
            asset.duration_secs
        } else {
            self.local_duration
        }
    }

    #[must_use]
    pub fn cache_key(&self) -> String {
        if let Some(asset) = &self.asset {
            format!("asset_{}", asset.id)
        } else {
            "local_preview".into()
        }
    }
}

pub fn render_preview_panel(
    app: &MemeVaultApp,
    cx: &mut Context<MemeVaultApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let preview = &app.preview;

    let Some(active_path) = preview.active_path() else {
        return v_flex()
            .w_full()
            .p_6()
            .gap_2()
            .items_center()
            .justify_center()
            .rounded_xl()
            .border_1()
            .border_color(theme.border)
            .bg(theme.secondary)
            .child(div().text_sm().font_semibold().child("Preview do Vídeo"))
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child("Selecione um vídeo no Vault, baixe um link ou escolha um arquivo para assistir aqui."),
            )
            .into_any_element();
    };

    let (
        title,
        format_label,
        vault_label,
        cat_name,
        cat_color,
        duration,
        size_bytes,
        width,
        height,
    ) = if let Some(asset) = &preview.asset {
        (
            asset.title.clone(),
            asset.format.to_uppercase(),
            asset.vault_name.clone(),
            asset.category_name.clone(),
            asset.category_color.clone(),
            asset.duration_secs,
            asset.size_bytes,
            asset.width,
            asset.height,
        )
    } else {
        (
            preview.local_title.clone(),
            "MP4".into(),
            "Arquivo Local".into(),
            "Preview".into(),
            "#6366f1".into(),
            preview.local_duration,
            preview.local_size,
            preview.local_width,
            preview.local_height,
        )
    };

    let is_audio = format_label == "MP3";
    let frame_img = preview.frame_image.clone();
    let scrub_secs = preview.scrub_secs;
    let play_path = active_path.clone();
    let reveal_path = active_path;

    v_flex()
        .w_full()
        .rounded_xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.secondary)
        .overflow_hidden()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .px_4()
                .py_3()
                .border_b_1()
                .border_color(theme.border)
                .gap_2()
                .child(
                    v_flex()
                        .min_w_0()
                        .child(div().text_sm().font_bold().truncate().child(title))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(format!(
                                    "{vault_label} · .{format_label} · {} · {}",
                                    format_duration(duration),
                                    format_bytes(size_bytes)
                                )),
                        ),
                )
                .child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_full()
                        .bg(parse_hex_color(&cat_color))
                        .text_xs()
                        .font_semibold()
                        .text_color(gpui_kit::white())
                        .child(cat_name),
                ),
        )
        .child(
            v_flex()
                .w_full()
                .h(px(260.))
                .bg(gpui_kit::black())
                .items_center()
                .justify_center()
                .child(if is_audio {
                    v_flex()
                        .items_center()
                        .gap_2()
                        .child(div().text_lg().font_bold().text_color(gpui_kit::white()).child("Áudio MP3"))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Clique em 'Assistir / Ouvir Completo' abaixo para reproduzir."),
                        )
                        .into_any_element()
                } else if let Some(img_path) = frame_img {
                    img(img_path)
                        .max_w_full()
                        .max_h(px(250.))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else {
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("Clique nos botões de timeline abaixo para pré-visualizar quadros ou abra o player completo.")
                        .into_any_element()
                }),
        )
        .child(
            v_flex()
                .p_3()
                .gap_2()
                .border_t_1()
                .border_color(theme.border)
                .when(!is_audio && duration > 0.0, |el| {
                    el.child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .gap_1()
                            .child(
                                div().text_xs().text_color(muted).child(format!(
                                    "Quadro: {} / {}{}",
                                    format_duration(scrub_secs),
                                    format_duration(duration),
                                    if width > 0 && height > 0 {
                                        format!(" · {width}×{height}")
                                    } else {
                                        String::new()
                                    }
                                )),
                            )
                            .child(
                                h_flex()
                                    .gap_1()
                                    .child(
                                        Button::new("prev-scrub-start")
                                            .ghost()
                                            .small()
                                            .label("0:00")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.scrub_preview_to(0.0, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("prev-scrub-back")
                                            .ghost()
                                            .small()
                                            .label("-5s")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let next = (this.preview.scrub_secs - 5.0).max(0.0);
                                                this.scrub_preview_to(next, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("prev-scrub-fwd")
                                            .ghost()
                                            .small()
                                            .label("+5s")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let max = this.preview.active_duration();
                                                let next = (this.preview.scrub_secs + 5.0).min(max);
                                                this.scrub_preview_to(next, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("prev-scrub-mid")
                                            .ghost()
                                            .small()
                                            .label("50%")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let mid = this.preview.active_duration() * 0.5;
                                                this.scrub_preview_to(mid, cx);
                                            })),
                                    ),
                            ),
                    )
                })
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("prev-open-full")
                                .primary()
                                .flex_1()
                                .icon(IconName::Play)
                                .label("Assistir Vídeo Completo (Áudio)")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(err) = open_in_native_player(&play_path) {
                                        this.set_error(err, cx);
                                    }
                                })),
                        )
                        .child(
                            Button::new("prev-reveal")
                                .outline()
                                .icon(IconName::ExternalLink)
                                .label("Abrir Pasta")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(err) = reveal_in_explorer(&reveal_path) {
                                        this.set_error(err, cx);
                                    }
                                })),
                        ),
                ),
        )
        .into_any_element()
}
