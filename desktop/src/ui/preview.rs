use std::path::PathBuf;
use std::sync::Arc;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{MediaAsset, PLAYBACK_SPEEDS, format_bytes, format_duration};
use crate::media::RemoteProbe;
use crate::services::backend::{open_in_native_player, reveal_in_explorer};
use crate::services::video_player::LiveVideoStream;
use crate::ui::MemeVaultApp;
use crate::ui::common::{indigo, parse_hex_color};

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

/// Complete inline GPUI video player state (Play, Pause, Seek, 0.5x–2x speed, live BGRA frames).
pub struct PreviewState {
    pub asset: Option<MediaAsset>,
    pub local_path: Option<PathBuf>,
    pub local_title: String,
    pub local_duration: f64,
    pub local_size: u64,
    pub local_width: u32,
    pub local_height: u32,
    pub remote_preview: Option<RemoteProbe>,
    pub current_secs: f64,
    pub frame_image: Option<PathBuf>,
    pub live_frame: Option<Arc<RenderImage>>,
    pub live_seq: u64,
    pub stream: Option<LiveVideoStream>,
    pub playing: bool,
    pub speed: f32,
}

impl Default for PreviewState {
    fn default() -> Self {
        Self {
            asset: None,
            local_path: None,
            local_title: String::new(),
            local_duration: 0.0,
            local_size: 0,
            local_width: 0,
            local_height: 0,
            remote_preview: None,
            current_secs: 0.0,
            frame_image: None,
            live_frame: None,
            live_seq: 0,
            stream: None,
            playing: false,
            speed: 1.0,
        }
    }
}

impl PreviewState {
    pub fn clear(&mut self) {
        self.stop_stream();
        self.asset = None;
        self.local_path = None;
        self.remote_preview = None;
        self.frame_image = None;
        self.live_frame = None;
        self.current_secs = 0.0;
    }

    pub fn stop_stream(&mut self) {
        if let Some(s) = self.stream.take() {
            s.stop();
        }
        self.playing = false;
        self.live_seq = 0;
    }

    pub fn set_asset(&mut self, asset: MediaAsset) {
        self.stop_stream();
        let thumb =
            if !asset.thumbnail_path.is_empty() && PathBuf::from(&asset.thumbnail_path).is_file() {
                Some(PathBuf::from(&asset.thumbnail_path))
            } else {
                None
            };
        self.asset = Some(asset);
        self.local_path = None;
        self.remote_preview = None;
        self.current_secs = 0.0;
        self.frame_image = thumb;
        self.live_frame = None;
    }

    pub fn set_local(&mut self, info: LocalPreview) {
        self.stop_stream();
        self.asset = None;
        self.remote_preview = None;
        self.local_path = Some(info.path);
        self.local_title = info.title;
        self.local_duration = info.duration;
        self.local_size = info.size;
        self.local_width = info.width;
        self.local_height = info.height;
        self.current_secs = 0.0;
        self.frame_image = info.frame;
        self.live_frame = None;
    }

    pub fn set_remote_preview(&mut self, probe: RemoteProbe) {
        self.stop_stream();
        self.frame_image = probe.local_thumbnail.clone();
        self.live_frame = None;
        self.current_secs = 0.0;
        self.remote_preview = Some(probe);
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
    pub fn active_dimensions(&self) -> (u32, u32) {
        if let Some(asset) = &self.asset {
            (asset.width, asset.height)
        } else {
            (self.local_width, self.local_height)
        }
    }

    #[must_use]
    pub fn is_audio(&self) -> bool {
        self.asset
            .as_ref()
            .is_some_and(|a| a.format.eq_ignore_ascii_case("mp3"))
    }
}

pub fn render_preview_panel(
    app: &MemeVaultApp,
    cx: &mut Context<MemeVaultApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let preview = &app.preview;

    // Stage 1 remote preview (before/during Stage 2 download)
    if let Some(remote) = &preview.remote_preview {
        let thumb = remote.local_thumbnail.clone();
        return v_flex()
            .w_full()
            .rounded_xl()
            .border_1()
            .border_color(indigo())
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
                    .child(
                        v_flex()
                            .min_w_0()
                            .child(
                                div()
                                    .text_sm()
                                    .font_bold()
                                    .truncate()
                                    .child(remote.title.clone()),
                            )
                            .child(div().text_xs().text_color(muted).child(format!(
                                "Preview da URL · {} · {}×{}",
                                format_duration(remote.duration_secs),
                                remote.width,
                                remote.height
                            ))),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded_full()
                            .bg(indigo())
                            .text_xs()
                            .font_semibold()
                            .text_color(gpui_kit::white())
                            .child("Etapa 1 OK"),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .h(px(260.))
                    .bg(gpui_kit::black())
                    .items_center()
                    .justify_center()
                    .child(if let Some(path) = thumb {
                        img(path)
                            .max_w_full()
                            .max_h(px(250.))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    } else {
                        div()
                            .text_xs()
                            .text_color(gpui_kit::white())
                            .child("Preview carregado — iniciando download...")
                            .into_any_element()
                    }),
            )
            .into_any_element();
    }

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
            .child(div().text_sm().font_semibold().child("Player de Vídeo Preview"))
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child("Clique em 'Assistir' em qualquer vídeo para reproduzir aqui com Play, Pause e velocidade até 2x."),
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
    let live_img = preview.live_frame.clone();
    let static_img = preview.frame_image.clone();
    let cur_secs = preview.current_secs;
    let is_playing = preview.playing;
    let cur_speed = preview.speed;
    let progress_pct = if duration > 0.0 {
        ((cur_secs / duration) * 100.0).clamp(0.0, 100.0) as f32
    } else {
        0.0
    };
    let play_path = active_path.clone();
    let reveal_path = active_path;

    v_flex()
        .w_full()
        .rounded_xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.secondary)
        .overflow_hidden()
        // Header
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
                        .child(div().text_xs().text_color(muted).child(format!(
                            "{vault_label} · .{format_label} · {} · {}",
                            format_duration(duration),
                            format_bytes(size_bytes)
                        ))),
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
        // Video canvas (live RenderImage frames -> thumbnail fallback)
        .child(
            div()
                .id("video-canvas")
                .w_full()
                .h(px(270.))
                .bg(gpui_kit::black())
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, window, cx| {
                    if !this.preview.is_audio() {
                        this.toggle_video_play_pause(window, cx);
                    }
                }))
                .child(if is_audio {
                    v_flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_lg()
                                .font_bold()
                                .text_color(gpui_kit::white())
                                .child("Áudio MP3"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Clique em 'Player Externo (Áudio)' abaixo para ouvir."),
                        )
                        .into_any_element()
                } else if let Some(render_img) = live_img {
                    img(render_img)
                        .max_w_full()
                        .max_h(px(266.))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else if let Some(img_path) = static_img {
                    img(img_path)
                        .max_w_full()
                        .max_h(px(266.))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else {
                    div()
                        .text_xs()
                        .text_color(gpui_kit::white())
                        .child("Clique em ▶ Reproduzir para iniciar o vídeo")
                        .into_any_element()
                }),
        )
        // Controls: Progress bar + Play/Pause/Seek + YouTube-style 0.5x..2x speed!
        .child(
            v_flex()
                .p_3()
                .gap_2p5()
                .border_t_1()
                .border_color(theme.border)
                .when(!is_audio, |el| {
                    el
                        // Visual progress bar
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(7.))
                                        .rounded_full()
                                        .bg(theme.background)
                                        .overflow_hidden()
                                        .child(
                                            div()
                                                .h_full()
                                                .w(relative(progress_pct / 100.0))
                                                .bg(indigo()),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!(
                                            "{} / {}{}",
                                            format_duration(cur_secs),
                                            format_duration(duration),
                                            if width > 0 && height > 0 {
                                                format!(" · {width}×{height}")
                                            } else {
                                                String::new()
                                            }
                                        ))
                                        .child(format!("Velocidade: {cur_speed}x")),
                                ),
                        )
                        // Play / Pause + Seek controls
                        .child(
                            h_flex()
                                .flex_wrap()
                                .gap_1p5()
                                .child(
                                    Button::new("player-play-pause")
                                        .primary()
                                        .small()
                                        .icon(if is_playing {
                                            IconName::Pause
                                        } else {
                                            IconName::Play
                                        })
                                        .label(if is_playing { "Pausar" } else { "Reproduzir" })
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toggle_video_play_pause(window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("player-seek-0")
                                        .outline()
                                        .small()
                                        .label("0:00")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.seek_video_to(0.0, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("player-seek-back")
                                        .outline()
                                        .small()
                                        .label("-5s")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let next = (this.preview.current_secs - 5.0).max(0.0);
                                            this.seek_video_to(next, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("player-seek-fwd")
                                        .outline()
                                        .small()
                                        .label("+5s")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let max = this.preview.active_duration();
                                            let next = (this.preview.current_secs + 5.0).min(max);
                                            this.seek_video_to(next, window, cx);
                                        })),
                                ),
                        )
                        // YouTube-style Playback Speed controls (0.5x .. 2x)
                        .child(
                            h_flex()
                                .items_center()
                                .flex_wrap()
                                .gap_1()
                                .child(div().text_xs().text_color(muted).child("Velocidade:"))
                                .children(PLAYBACK_SPEEDS.iter().map(|&spd| {
                                    let active = (cur_speed - spd).abs() < 0.01;
                                    let label = if (spd - spd.round()).abs() < 0.01 {
                                        format!("{}x", spd as u32)
                                    } else {
                                        format!("{spd}x")
                                    };
                                    Button::new(format!("player-spd-{}", (spd * 100.0) as u32))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(label)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.set_video_speed(spd, cx);
                                        }))
                                })),
                        )
                })
                // External player with audio & Explorer
                .child(
                    h_flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            Button::new("prev-open-full")
                                .outline()
                                .small()
                                .flex_1()
                                .icon(IconName::ExternalLink)
                                .label("Player Externo (Áudio)")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(err) = open_in_native_player(&play_path) {
                                        this.set_error(err, cx);
                                    }
                                })),
                        )
                        .child(
                            Button::new("prev-reveal")
                                .outline()
                                .small()
                                .icon(IconName::FolderOpen)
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
