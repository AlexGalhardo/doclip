use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{MediaAsset, PLAYBACK_SPEEDS, format_bytes, format_duration};
use crate::i18n::tr;
use crate::media::RemoteProbe;
use crate::services::audio_player::LiveAudioPlayer;
use crate::services::backend::{open_in_native_player, reveal_in_explorer};
use crate::services::video_player::LiveVideoStream;
use crate::ui::MemeVaultApp;
use crate::ui::common::{emerald_text, indigo, parse_hex_color};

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

/// Complete inline GPUI video player state (Play, Pause, Clickable Timeline, 0.5x–2x speed, MP3 extract).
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
    pub audio_player: Option<LiveAudioPlayer>,
    pub playing: bool,
    pub speed: f32,
    pub volume_pct: u32,
    pub muted: bool,
    pub extracting_mp3: bool,
    /// Measured screen bounds of the clickable timeline bar for exact YouTube/Spotify-style seeking.
    pub timeline_bounds: Rc<Cell<Bounds<Pixels>>>,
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
            audio_player: None,
            playing: false,
            speed: 1.0,
            volume_pct: 85,
            muted: false,
            extracting_mp3: false,
            timeline_bounds: Rc::new(Cell::new(Bounds::default())),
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
        if let Some(a) = self.audio_player.take() {
            a.stop();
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
    let lang = app.lang;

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
                                "Preview · {} · {}×{}",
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
                            .child("1/2 OK"),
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
                            .child("Preview loaded — starting download...")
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
            .child(
                div()
                    .text_sm()
                    .font_semibold()
                    .child("Video Preview Player"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(tr(lang, "player.timeline_hint")),
            )
            .into_any_element();
    };

    let (
        asset_id_opt,
        title,
        format_label,
        vault_label,
        cat_name,
        cat_color,
        created_at,
        duration,
        size_bytes,
        width,
        height,
    ) = if let Some(asset) = &preview.asset {
        (
            Some(asset.id),
            asset.title.clone(),
            asset.format.to_uppercase(),
            asset.vault_name.clone(),
            asset.category_name.clone(),
            asset.category_color.clone(),
            asset.created_at.clone(),
            asset.duration_secs,
            asset.size_bytes,
            asset.width,
            asset.height,
        )
    } else {
        (
            None,
            preview.local_title.clone(),
            "MP4".into(),
            "Local".into(),
            "Preview".into(),
            "#6366f1".into(),
            String::new(),
            preview.local_duration,
            preview.local_size,
            preview.local_width,
            preview.local_height,
        )
    };

    let is_audio = format_label == "MP3";
    let dark = app.dark;
    let live_img = preview.live_frame.clone();
    let static_img = preview.frame_image.clone();
    let cur_secs = preview.current_secs;
    let is_playing = preview.playing;
    let cur_speed = preview.speed;
    let cur_vol = preview.volume_pct;
    let is_muted = preview.muted;
    let extracting_mp3 = preview.extracting_mp3;
    let progress_pct = if duration > 0.0 {
        ((cur_secs / duration) * 100.0).clamp(0.0, 100.0) as f32
    } else {
        0.0
    };
    let play_path = active_path.clone();
    let reveal_path = active_path;
    let timeline_bounds_paint = Rc::clone(&preview.timeline_bounds);
    let timeline_bounds_click = Rc::clone(&preview.timeline_bounds);
    let audio_title = title.clone();
    let audio_vault = vault_label.clone();
    let spotify_green = rgb(0x1db954);

    v_flex()
        .w_full()
        .rounded_xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.secondary)
        .overflow_hidden()
        // Header (includes creation date!)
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
                            "{vault_label} · .{format_label} · {} · {}{}",
                            format_duration(duration),
                            format_bytes(size_bytes),
                            if created_at.is_empty() {
                                String::new()
                            } else {
                                format!(" · {}: {created_at}", tr(lang, "vault.created_at"))
                            }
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
                    if this.preview.is_audio() {
                        this.toggle_audio_play_pause(window, cx);
                    } else {
                        this.toggle_video_play_pause(window, cx);
                    }
                }))
                .child(if is_audio {
                    // Spotify-style Audio Player Visual Stage
                    v_flex()
                        .w_full()
                        .h_full()
                        .p_5()
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .bg(rgb(0x121212))
                        .child(
                            div()
                                .size(px(92.))
                                .rounded_2xl()
                                .bg(spotify_green)
                                .flex()
                                .items_center()
                                .justify_center()
                                .shadow_lg()
                                .child(
                                    div()
                                        .text_2xl()
                                        .font_bold()
                                        .text_color(gpui_kit::black())
                                        .child(if is_playing { "♫" } else { "♪" }),
                                ),
                        )
                        .child(
                            v_flex()
                                .items_center()
                                .gap_1()
                                .max_w_full()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_bold()
                                        .text_color(gpui_kit::white())
                                        .truncate()
                                        .child(audio_title),
                                )
                                .child(div().text_xs().text_color(spotify_green).child(format!(
                                    "{} · {} · {}",
                                    if is_playing { "Now Playing" } else { "Paused" },
                                    audio_vault,
                                    if is_muted {
                                        "Muted".to_string()
                                    } else {
                                        format!("Vol {cur_vol}%")
                                    }
                                ))),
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
                        .child(tr(lang, "btn.play"))
                        .into_any_element()
                }),
        )
        // Controls: Clickable YouTube-style Timeline + Play/Pause/Seek + Speed 0.5x..2x + Save Audio MP3!
        .child(
            v_flex()
                .p_3()
                .gap_2p5()
                .border_t_1()
                .border_color(theme.border)
                .when(is_audio, |el| {
                    let audio_bounds_paint = Rc::clone(&preview.timeline_bounds);
                    let audio_bounds_click = Rc::clone(&preview.timeline_bounds);
                    el
                        // Spotify-style Clickable Audio Timeline Scrubber Bar
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .id("audio-timeline-scrubber")
                                        .relative()
                                        .w_full()
                                        .h(px(16.))
                                        .flex()
                                        .items_center()
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(
                                                move |this, ev: &MouseDownEvent, window, cx| {
                                                    let bounds = audio_bounds_click.get();
                                                    let w = f32::from(bounds.size.width);
                                                    if w > 1.0 && duration > 0.0 {
                                                        let dx = f32::from(
                                                            ev.position.x - bounds.left(),
                                                        );
                                                        let ratio = (dx / w).clamp(0.0, 1.0);
                                                        this.seek_audio_to(
                                                            f64::from(ratio) * duration,
                                                            window,
                                                            cx,
                                                        );
                                                    }
                                                },
                                            ),
                                        )
                                        .child(
                                            canvas(
                                                move |bounds, _, _| {
                                                    audio_bounds_paint.set(bounds);
                                                },
                                                |_, _, _, _| {},
                                            )
                                            .absolute()
                                            .inset_0(),
                                        )
                                        .child(
                                            div()
                                                .relative()
                                                .w_full()
                                                .h(px(8.))
                                                .rounded_full()
                                                .bg(theme.background)
                                                .border_1()
                                                .border_color(theme.border)
                                                .overflow_hidden()
                                                .child(
                                                    div()
                                                        .h_full()
                                                        .w(relative(progress_pct / 100.0))
                                                        .bg(spotify_green),
                                                ),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!(
                                            "{} / {}",
                                            format_duration(cur_secs),
                                            format_duration(duration),
                                        ))
                                        .child(div().text_color(emerald_text(dark)).child(
                                            format!(
                                                "{} {cur_speed}x · {}",
                                                tr(lang, "player.speed"),
                                                if is_muted {
                                                    "Muted".to_string()
                                                } else {
                                                    format!("{cur_vol}%")
                                                }
                                            ),
                                        )),
                                ),
                        )
                        // Spotify-style Transport Controls
                        .child(
                            h_flex()
                                .flex_wrap()
                                .gap_1p5()
                                .child(
                                    Button::new("audio-play-pause")
                                        .primary()
                                        .small()
                                        .icon(if is_playing {
                                            IconName::Pause
                                        } else {
                                            IconName::Play
                                        })
                                        .label(if is_playing {
                                            tr(lang, "btn.pause")
                                        } else {
                                            tr(lang, "btn.play")
                                        })
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toggle_audio_play_pause(window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("audio-seek-0")
                                        .outline()
                                        .small()
                                        .label("0:00")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.seek_audio_to(0.0, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("audio-seek-back")
                                        .outline()
                                        .small()
                                        .label("-10s")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let next = (this.preview.current_secs - 10.0).max(0.0);
                                            this.seek_audio_to(next, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("audio-seek-fwd")
                                        .outline()
                                        .small()
                                        .label("+10s")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let max = this.preview.active_duration();
                                            let next = (this.preview.current_secs + 10.0).min(max);
                                            this.seek_audio_to(next, window, cx);
                                        })),
                                ),
                        )
                        // Volume + Mute Controls
                        .child(
                            h_flex()
                                .items_center()
                                .flex_wrap()
                                .gap_1()
                                .child(
                                    Button::new("audio-mute-toggle")
                                        .small()
                                        .when(is_muted, ButtonVariants::primary)
                                        .when(!is_muted, |b| b.outline())
                                        .label(if is_muted { "Unmute" } else { "Mute" })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_audio_mute(cx);
                                        })),
                                )
                                .children([25u32, 50, 75, 100].into_iter().map(|vol| {
                                    let active = !is_muted && cur_vol == vol;
                                    Button::new(format!("audio-vol-{vol}"))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(format!("{vol}%"))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.set_audio_volume(vol, cx);
                                        }))
                                })),
                        )
                        // Audio Playback Speed (0.5x .. 2x)
                        .child(
                            h_flex()
                                .items_center()
                                .flex_wrap()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "player.speed")),
                                )
                                .children(PLAYBACK_SPEEDS.iter().map(|&spd| {
                                    let active = (cur_speed - spd).abs() < 0.01;
                                    let label = if (spd - spd.round()).abs() < 0.01 {
                                        format!("{}x", spd as u32)
                                    } else {
                                        format!("{spd}x")
                                    };
                                    Button::new(format!("audio-spd-{}", (spd * 100.0) as u32))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(label)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.set_audio_speed(spd, window, cx);
                                        }))
                                })),
                        )
                })
                .when(!is_audio, |el| {
                    el
                        // Interactive Clickable Timeline Scrubber Bar
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .id("video-timeline-scrubber")
                                        .relative()
                                        .w_full()
                                        .h(px(16.))
                                        .flex()
                                        .items_center()
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(
                                                move |this, ev: &MouseDownEvent, window, cx| {
                                                    let bounds = timeline_bounds_click.get();
                                                    let w = f32::from(bounds.size.width);
                                                    if w > 1.0 && duration > 0.0 {
                                                        let dx = f32::from(
                                                            ev.position.x - bounds.left(),
                                                        );
                                                        let ratio = (dx / w).clamp(0.0, 1.0);
                                                        this.seek_video_to(
                                                            f64::from(ratio) * duration,
                                                            window,
                                                            cx,
                                                        );
                                                    }
                                                },
                                            ),
                                        )
                                        // Bounds tracker canvas
                                        .child(
                                            canvas(
                                                move |bounds, _, _| {
                                                    timeline_bounds_paint.set(bounds);
                                                },
                                                |_, _, _, _| {},
                                            )
                                            .absolute()
                                            .inset_0(),
                                        )
                                        // Track + filled progress + playhead thumb
                                        .child(
                                            div()
                                                .relative()
                                                .w_full()
                                                .h(px(8.))
                                                .rounded_full()
                                                .bg(theme.background)
                                                .border_1()
                                                .border_color(theme.border)
                                                .overflow_hidden()
                                                .child(
                                                    div()
                                                        .h_full()
                                                        .w(relative(progress_pct / 100.0))
                                                        .bg(indigo()),
                                                ),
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
                                        .child(format!(
                                            "{} {cur_speed}x",
                                            tr(lang, "player.speed")
                                        )),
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
                                        .label(if is_playing {
                                            tr(lang, "btn.pause")
                                        } else {
                                            tr(lang, "btn.play")
                                        })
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
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "player.speed")),
                                )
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
                        // Task 4c: Extract Audio (.mp3) directly into <vault>/audio/!
                        .when_some(asset_id_opt, |el, aid| {
                            el.child(
                                Button::new("prev-extract-mp3")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .icon(IconName::ArrowDown)
                                    .label(if extracting_mp3 {
                                        "Extracting .mp3 → audio/..."
                                    } else {
                                        tr(lang, "btn.extract_mp3")
                                    })
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.extract_preview_audio_mp3(aid, window, cx);
                                    })),
                            )
                        })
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
                                .label(tr(lang, "btn.external_player"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if let Err(err) = open_in_native_player(&play_path) {
                                        this.toast_error(err, window, cx);
                                    }
                                })),
                        )
                        .child(
                            Button::new("prev-reveal")
                                .outline()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label(tr(lang, "btn.open_folder"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if let Err(err) = reveal_in_explorer(&reveal_path) {
                                        this.toast_error(err, window, cx);
                                    }
                                })),
                        ),
                ),
        )
        .into_any_element()
}
