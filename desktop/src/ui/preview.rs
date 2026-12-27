use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::domain::{
    DEFAULT_VOLUME_PCT, MediaAsset, PLAYBACK_SPEEDS, format_bytes, format_duration,
};
use crate::i18n::{Lang, tr};
use crate::media::RemoteProbe;
use crate::services::audio_player::LiveAudioPlayer;
use crate::services::backend::{open_in_native_player, reveal_in_explorer};
use crate::services::video_player::LiveVideoStream;
use crate::ui::DoClipApp;
use crate::ui::common::{PageId, highlight};
use crate::ui::player_controls::{PlayerSliders, control_chip};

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

/// Complete inline GPUI video & audio player state (YouTube-style overlay for `.mp4` with live audio,
/// Spotify-style controls for `.mp3`).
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
    /// Position under the pointer while the timeline is being dragged.
    pub scrub_secs: Option<f64>,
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
    /// Set once a stream has started for the loaded media; such a session survives navigation.
    pub started: bool,
    /// Screen the playback was started from.
    pub origin: Option<PageId>,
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
            scrub_secs: None,
            frame_image: None,
            live_frame: None,
            live_seq: 0,
            stream: None,
            audio_player: None,
            playing: false,
            speed: 1.0,
            volume_pct: u32::from(DEFAULT_VOLUME_PCT),
            muted: false,
            extracting_mp3: false,
            started: false,
            origin: None,
        }
    }
}

impl PreviewState {
    /// Stops active streams and clears all asset, local, and remote preview state.
    pub fn clear(&mut self) {
        self.stop_stream();
        self.asset = None;
        self.local_path = None;
        self.local_title.clear();
        self.local_duration = 0.0;
        self.local_size = 0;
        self.local_width = 0;
        self.local_height = 0;
        self.remote_preview = None;
        self.frame_image = None;
        self.live_frame = None;
        self.current_secs = 0.0;
        self.extracting_mp3 = false;
        self.started = false;
    }

    #[must_use]
    pub fn is_session(&self) -> bool {
        self.started && self.active_path().is_some()
    }

    /// An empty state for the next screen that keeps the listening preferences.
    #[must_use]
    pub fn idle_copy(&self) -> Self {
        Self {
            volume_pct: self.volume_pct,
            muted: self.muted,
            speed: self.speed,
            ..Self::default()
        }
    }

    /// Refreshes the loaded asset after a library change. Returns `false` once it no longer exists.
    pub fn reconcile(&mut self, assets: &[MediaAsset]) -> bool {
        let Some(current) = &self.asset else {
            return true;
        };
        let Some(updated) = assets.iter().find(|a| a.id == current.id) else {
            self.clear();
            return false;
        };
        if updated.file_path != current.file_path {
            self.stop_stream();
        }
        self.asset = Some(updated.clone());
        true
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
        self.scrub_secs = None;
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
        self.started = false;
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
        self.started = false;
    }

    /// Info of the loaded file when it is not in the library.
    #[must_use]
    pub fn local_info(&self) -> Option<LocalPreview> {
        let path = self.local_path.clone().filter(|_| self.asset.is_none())?;
        Some(LocalPreview {
            path,
            title: self.local_title.clone(),
            duration: self.local_duration,
            size: self.local_size,
            width: self.local_width,
            height: self.local_height,
            frame: self.frame_image.clone(),
        })
    }

    pub fn set_remote_preview(&mut self, probe: RemoteProbe) {
        self.stop_stream();
        self.frame_image = probe.local_thumbnail.clone();
        self.live_frame = None;
        self.current_secs = 0.0;
        self.remote_preview = Some(probe);
        self.started = false;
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

    /// Position the timeline and clock should show.
    #[must_use]
    pub fn position_secs(&self) -> f64 {
        self.scrub_secs.unwrap_or(self.current_secs)
    }

    /// `position_secs` as a `0..=1` fraction of the clip.
    #[must_use]
    pub fn progress(&self) -> f32 {
        let duration = self.active_duration();
        if duration > 0.0 {
            (self.position_secs() / duration).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }

    /// Volume actually sent to the audio device.
    #[must_use]
    pub const fn effective_volume(&self) -> u32 {
        if self.muted { 0 } else { self.volume_pct }
    }

    pub fn set_volume(&mut self, pct: u32) {
        self.volume_pct = pct.min(100);
        self.muted = false;
    }

    pub fn toggle_mute(&mut self) {
        if self.volume_pct == 0 {
            // Unmuting a slider dragged to zero would otherwise stay silent.
            self.set_volume(u32::from(DEFAULT_VOLUME_PCT));
        } else {
            self.muted = !self.muted;
        }
    }
}

pub fn render_preview_panel(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    // The fullscreen view owns the sliders while it is open.
    if app.video_fullscreen.is_some() {
        return div()
            .w_full()
            .h(px(app.display_profile.video_stage_h))
            .bg(gpui_kit::black())
            .into_any_element();
    }

    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let dark = app.dark;
    let preview = &app.preview;
    let lang = app.lang;

    // Stage 1 remote preview (before/during Stage 2 download)
    if let Some(remote) = &preview.remote_preview {
        let thumb = remote.local_thumbnail.clone();
        return v_flex()
            .w_full()
            .rounded_md()
            .border_1()
            .border_color(highlight(app.accent, dark).color)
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
                            .bg(highlight(app.accent, dark).color)
                            .text_xs()
                            .font_semibold()
                            .text_color(highlight(app.accent, dark).foreground)
                            .child("1/2 OK"),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .h(px(app.display_profile.video_stage_h))
                    .bg(gpui_kit::black())
                    .items_center()
                    .justify_center()
                    .child(if let Some(path) = thumb {
                        img(path)
                            .max_w_full()
                            .max_h(px((app.display_profile.video_stage_h - 10.0).max(160.0)))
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
            .rounded_md()
            .border_1()
            .border_color(theme.border)
            .bg(theme.secondary)
            .child(
                div()
                    .text_sm()
                    .font_semibold()
                    .child("DoClip Video & Audio Player"),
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
        created_at,
        duration,
        size_bytes,
    ) = if let Some(asset) = &preview.asset {
        (
            Some(asset.id),
            asset.title.clone(),
            asset.format.to_uppercase(),
            asset.vault_name.clone(),
            asset.category_name.clone(),
            asset.created_at.clone(),
            asset.duration_secs,
            asset.size_bytes,
        )
    } else {
        (
            None,
            preview.local_title.clone(),
            "MP4".into(),
            "Local".into(),
            "PREVIEW".into(),
            String::new(),
            preview.local_duration,
            preview.local_size,
        )
    };

    let is_audio = format_label == "MP3";
    let cur_secs = preview.position_secs();
    let is_playing = preview.playing;
    let cur_speed = preview.speed;
    let extracting_mp3 = preview.extracting_mp3;
    let play_path = active_path.clone();
    let reveal_path = active_path;
    let audio_title = title.clone();
    let audio_vault = vault_label.clone();

    let badge_bg = if dark {
        gpui_kit::white()
    } else {
        Hsla::from(rgb(0x1e293b))
    };
    let badge_fg = if dark {
        gpui_kit::black()
    } else {
        gpui_kit::white()
    };
    let white = gpui_kit::white();
    let on_video = highlight(app.accent, true).color;
    let themed = highlight(app.accent, dark).color;

    v_flex()
        .w_full()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .bg(theme.secondary)
        .overflow_hidden()
        // Compact header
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
                        .flex_1()
                        .child(div().text_sm().font_bold().truncate().child(title))
                        .child(div().text_xs().text_color(muted).truncate().child(format!(
                            "{vault_label} · .{format_label} · {} · {}{}",
                            format_duration(duration),
                            format_bytes(size_bytes),
                            if created_at.is_empty() {
                                String::new()
                            } else {
                                format!(" · {created_at}")
                            }
                        ))),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .px_2p5()
                        .py_0p5()
                        .rounded_full()
                        .bg(badge_bg)
                        .text_xs()
                        .font_bold()
                        .text_color(badge_fg)
                        .child(cat_name),
                ),
        )
        // Video Stage (YouTube-style player with ALL controls directly overlaid inside the player!)
        .when(!is_audio, |panel| {
            panel.child(
                div()
                    .id("yt-video-stage")
                    .relative()
                    .w_full()
                    .h(px(app.display_profile.video_stage_h))
                    .bg(gpui_kit::black())
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_video_play_pause(window, cx);
                    }))
                    .child(video_frame(preview, lang))
                    // Translucent YouTube-style Center Play Indicator when paused
                    .when(!is_playing, |stage| {
                        stage.child(
                            div()
                                .absolute()
                                .size(px(56.))
                                .rounded_full()
                                .bg(hsla(0.0, 0.0, 0.0, 0.72))
                                .border_1()
                                .border_color(white.opacity(0.65))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(Icon::new(IconName::Play).text_color(white)),
                        )
                    })
                    // YouTube-style Bottom Overlay Control Bar (Scrubber + Play/Pause + Volume + Speed + MP3 + Folder/External + Fullscreen)
                    .child(
                        v_flex()
                            .id("yt-overlay-bar")
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .bg(hsla(0.0, 0.0, 0.0, 0.86))
                            .px_3()
                            .pt_1p5()
                            .pb_2()
                            .gap_1p5()
                            .on_click(|_, _, cx| cx.stop_propagation())
                            .child(app.player_sliders.seek_bar(on_video, lang))
                            .child(
                                h_flex()
                                    .w_full()
                                    .flex_wrap()
                                    .justify_between()
                                    .items_center()
                                    .gap_2()
                                    .child(transport_controls(
                                        app,
                                        preview,
                                        &app.player_sliders,
                                        cx,
                                    ))
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap_1()
                                            .child(speed_chip(cur_speed, cx))
                                            .when_some(asset_id_opt, |row, aid| {
                                                row.child(
                                                    control_chip("yt-extract-mp3", white)
                                                        .child(if extracting_mp3 {
                                                            "..."
                                                        } else {
                                                            "MP3"
                                                        })
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                cx.stop_propagation();
                                                                this.extract_preview_audio_mp3(
                                                                    aid, window, cx,
                                                                );
                                                            },
                                                        )),
                                                )
                                            })
                                            .child(
                                                control_chip("yt-open-dir", white)
                                                    .child(Icon::new(IconName::FolderOpen))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            cx.stop_propagation();
                                                            if let Err(err) =
                                                                reveal_in_explorer(&reveal_path)
                                                            {
                                                                this.toast_error(err, window, cx);
                                                            }
                                                        },
                                                    )),
                                            )
                                            .child(
                                                control_chip("yt-ext-open", white)
                                                    .child(Icon::new(IconName::ExternalLink))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            cx.stop_propagation();
                                                            if let Err(err) =
                                                                open_in_native_player(&play_path)
                                                            {
                                                                this.toast_error(err, window, cx);
                                                            }
                                                        },
                                                    )),
                                            )
                                            .child(
                                                control_chip("yt-fullscreen", white)
                                                    .child(tr(lang, "player.fullscreen"))
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            cx.stop_propagation();
                                                            this.enter_video_fullscreen(window, cx);
                                                        },
                                                    )),
                                            ),
                                    ),
                            ),
                    ),
            )
        })
        // Monochrome Spotify-style MP3 Audio Player
        .when(is_audio, |panel| {
            let play_audio_ext = active_path_clone(&preview.active_path());
            let reveal_audio_dir = active_path_clone(&preview.active_path());
            panel
                .child(
                    v_flex()
                        .id("audio-stage")
                        .w_full()
                        .h(px(app.display_profile.audio_stage_h))
                        .p_5()
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .bg(gpui_kit::black())
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_audio_play_pause(window, cx);
                        }))
                        .child(
                            div()
                                .size(px(80.))
                                .rounded_md()
                                .bg(white)
                                .flex()
                                .items_center()
                                .justify_center()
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
                                        .text_color(white)
                                        .truncate()
                                        .child(audio_title),
                                )
                                .child(div().text_xs().text_color(white.opacity(0.75)).child(
                                    format!(
                                        "{} · {audio_vault}",
                                        if is_playing { "Now Playing" } else { "Paused" },
                                    ),
                                )),
                        ),
                )
                .child(
                    v_flex()
                        .p_3()
                        .gap_2p5()
                        .border_t_1()
                        .border_color(theme.border)
                        .child(
                            v_flex()
                                .gap_1()
                                .child(app.player_sliders.seek_bar(themed, lang))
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
                                        .child(format!(
                                            "{} {}",
                                            tr(lang, "player.speed"),
                                            speed_label(cur_speed),
                                        )),
                                ),
                        )
                        .child(
                            h_flex()
                                .flex_wrap()
                                .items_center()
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
                                .child(app.player_sliders.volume_control(
                                    preview,
                                    lang,
                                    theme.foreground,
                                    themed,
                                    cx,
                                )),
                        )
                        .child(h_flex().items_center().flex_wrap().gap_1().children(
                            PLAYBACK_SPEEDS.iter().map(|&spd| {
                                let active = (cur_speed - spd).abs() < 0.01;
                                Button::new(format!("audio-spd-{}", (spd * 100.0) as u32))
                                    .small()
                                    .when(active, |b| {
                                        b.custom(
                                            ButtonCustomVariant::new(cx)
                                                .color(themed)
                                                .foreground(themed)
                                                .hover(themed.opacity(0.3))
                                                .active(themed.opacity(0.4)),
                                        )
                                    })
                                    .when(!active, |b| b.outline())
                                    .label(speed_label(spd))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.set_audio_speed(spd, window, cx);
                                    }))
                            }),
                        ))
                        .when_some(play_audio_ext.zip(reveal_audio_dir), |el, (p1, p2)| {
                            el.child(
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
                                                if let Err(err) = open_in_native_player(&p1) {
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
                                                if let Err(err) = reveal_in_explorer(&p2) {
                                                    this.toast_error(err, window, cx);
                                                }
                                            })),
                                    ),
                            )
                        }),
                )
        })
        .into_any_element()
}

/// Panels narrower than this, in design units, get the short volume control.
const NARROW_PLAYER: f32 = 520.0;

/// The clips before and after the one on the player.
#[derive(Debug, Default)]
pub struct Stepping {
    pub previous: Option<MediaAsset>,
    pub next: Option<MediaAsset>,
}

/// A control over the picture, named by its tooltip.
fn overlay_control(id: &'static str, icon: LucideIcon, name: &'static str) -> Stateful<Div> {
    control_chip(id, gpui_kit::white())
        .child(Icon::new(icon))
        .tooltip(move |window, cx| Tooltip::new(name).build(window, cx))
}

fn step_control(
    id: &'static str,
    icon: LucideIcon,
    name: &'static str,
    target: Option<MediaAsset>,
    cx: &Context<DoClipApp>,
) -> Stateful<Div> {
    let control = overlay_control(id, icon, name);
    match target {
        Some(asset) => control.on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.step_library(asset.clone(), window, cx);
        })),
        None => control.opacity(0.4),
    }
}

/// The player of the Library, with its controls on the picture.
pub(crate) fn render_player(
    app: &DoClipApp,
    stepping: Stepping,
    width: Pixels,
    height: Pixels,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    // The fullscreen view owns the sliders while it is open.
    if app.video_fullscreen.is_some() {
        return div()
            .w(width)
            .h(height)
            .flex_shrink_0()
            .bg(gpui_kit::black())
            .into_any_element();
    }
    let preview = &app.preview;
    let lang = app.lang;
    let audio = preview.is_audio();
    let playing = preview.playing;
    let white = gpui_kit::white();
    let on_video = highlight(app.accent, true).color;
    let time = format!(
        "{} / {}",
        format_duration(preview.position_secs()),
        format_duration(preview.active_duration()),
    );
    // A narrow panel drops the volume number first, then the slider, then the clock.
    let narrow = width < app.look().px(NARROW_PLAYER);
    let slider = (width >= app.look().px(360.0)).then(|| px(if narrow { 48.0 } else { 90.0 }));
    let clock = width >= app.look().px(320.0);

    let left = h_flex()
        .min_w_0()
        .overflow_hidden()
        .items_center()
        .gap_1()
        .child(step_control(
            "lib-previous",
            LucideIcon::SkipBack,
            tr(lang, "ui.player.previous"),
            stepping.previous,
            cx,
        ))
        .child(
            overlay_control(
                "lib-play-pause",
                if playing {
                    LucideIcon::Pause
                } else {
                    LucideIcon::Play
                },
                tr(lang, if playing { "btn.pause" } else { "btn.play" }),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                if audio {
                    this.toggle_audio_play_pause(window, cx);
                } else {
                    this.toggle_video_play_pause(window, cx);
                }
            })),
        )
        .child(step_control(
            "lib-next",
            LucideIcon::SkipForward,
            tr(lang, "ui.player.next"),
            stepping.next,
            cx,
        ))
        .child(
            app.player_sliders
                .volume_parts(preview, lang, white, on_video, slider, !narrow, cx),
        )
        .when(clock, |row| {
            row.child(
                div()
                    .text_size(app.look().font(text::LABEL))
                    .whitespace_nowrap()
                    .text_color(white)
                    .child(time),
            )
        });

    let right = h_flex()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .when(audio, |row| {
            row.child(
                overlay_control(
                    "lib-restart",
                    LucideIcon::RotateCcw,
                    tr(lang, "ui.player.restart"),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.seek_audio_to(0.0, window, cx);
                })),
            )
        })
        .child(
            control_chip("lib-speed", white)
                .child(speed_label(preview.speed))
                .tooltip(move |window, cx| {
                    Tooltip::new(tr(lang, "ui.player.speed")).build(window, cx)
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    if audio {
                        this.cycle_audio_speed(window, cx);
                    } else {
                        this.cycle_video_speed(window, cx);
                    }
                })),
        )
        .when(!audio, |row| {
            row.child(
                overlay_control(
                    "lib-fullscreen",
                    LucideIcon::Maximize,
                    tr(lang, "player.fullscreen"),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.enter_video_fullscreen(window, cx);
                })),
            )
        });

    div()
        .id("lib-player")
        .relative()
        .w(width)
        .h(height)
        .flex_shrink_0()
        .bg(gpui_kit::black())
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| {
            if audio {
                this.toggle_audio_play_pause(window, cx);
            } else {
                this.toggle_video_play_pause(window, cx);
            }
        }))
        .child(if audio {
            Icon::new(LucideIcon::AudioLines)
                .size(height * 0.3)
                .text_color(white.opacity(0.7))
                .into_any_element()
        } else {
            video_frame(preview, lang)
        })
        .child(
            v_flex()
                .id("lib-player-bar")
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .bg(hsla(0.0, 0.0, 0.0, 0.8))
                .px_3()
                .pt_1p5()
                .pb_2()
                .gap_1p5()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(app.player_sliders.seek_bar(on_video, lang))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap_1()
                        .child(left)
                        .child(right),
                ),
        )
        .into_any_element()
}

/// Video-only view covering the whole app; the window itself is fullscreen while it is shown.
pub fn render_video_fullscreen(app: &DoClipApp, cx: &Context<DoClipApp>) -> Stateful<Div> {
    let lang = app.lang;
    let session = app.session();
    let sliders = app.session_sliders();
    let white = gpui_kit::white();
    v_flex()
        .id("video-fullscreen")
        .absolute()
        .inset_0()
        .occlude()
        .bg(gpui_kit::black())
        // Occlusion hides the pointer from the root view that feeds the idle auto-logout.
        .on_mouse_move(cx.listener(|this, _, _, _| {
            this.last_activity_at = Instant::now();
        }))
        .child(
            div()
                .id("video-fullscreen-stage")
                .flex_1()
                .min_h_0()
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.toggle_video_play_pause(window, cx);
                }))
                .child(video_frame(session, lang)),
        )
        .child(
            v_flex()
                .w_full()
                .px_4()
                .pt_1()
                .pb_3()
                .gap_1()
                .child(sliders.seek_bar(highlight(app.accent, true).color, lang))
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .justify_between()
                        .items_center()
                        .gap_2()
                        .child(transport_controls(app, session, sliders, cx))
                        .child(
                            h_flex()
                                .items_center()
                                .gap_1()
                                .child(speed_chip(session.speed, cx))
                                .child(
                                    control_chip("yt-exit-fullscreen", white)
                                        .child(format!(
                                            "{} (Esc)",
                                            tr(lang, "player.exit_fullscreen")
                                        ))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.exit_video_fullscreen(window, cx);
                                        })),
                                ),
                        ),
                ),
        )
}

pub(crate) fn video_frame(preview: &PreviewState, lang: Lang) -> AnyElement {
    if let Some(render_img) = preview.live_frame.clone() {
        img(render_img)
            .w_full()
            .h_full()
            .object_fit(ObjectFit::Contain)
            .into_any_element()
    } else if let Some(img_path) = preview.frame_image.clone() {
        img(img_path)
            .w_full()
            .h_full()
            .object_fit(ObjectFit::Contain)
            .into_any_element()
    } else {
        div()
            .text_xs()
            .text_color(gpui_kit::white())
            .child(tr(lang, "btn.play"))
            .into_any_element()
    }
}

/// Play/pause, volume and clock shown over black video.
fn transport_controls(
    app: &DoClipApp,
    preview: &PreviewState,
    sliders: &PlayerSliders,
    cx: &Context<DoClipApp>,
) -> Div {
    let white = gpui_kit::white();
    h_flex()
        .items_center()
        .gap_1p5()
        .child(
            control_chip("yt-play-pause", white)
                .child(Icon::new(if preview.playing {
                    IconName::Pause
                } else {
                    IconName::Play
                }))
                .on_click(cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.toggle_video_play_pause(window, cx);
                })),
        )
        .child(sliders.volume_control(
            preview,
            app.lang,
            white,
            highlight(app.accent, true).color,
            cx,
        ))
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(white)
                .child(format!(
                    "{} / {}",
                    format_duration(preview.position_secs()),
                    format_duration(preview.active_duration()),
                )),
        )
}

fn speed_chip(speed: f32, cx: &Context<DoClipApp>) -> Stateful<Div> {
    control_chip("yt-speed-cycle", gpui_kit::white())
        .child(speed_label(speed))
        .on_click(cx.listener(|this, _, window, cx| {
            cx.stop_propagation();
            this.cycle_video_speed(window, cx);
        }))
}

pub(crate) fn speed_label(speed: f32) -> String {
    if (speed - speed.round()).abs() < 0.01 {
        format!("{}x", speed as u32)
    } else {
        format!("{speed}x")
    }
}

fn active_path_clone(opt: &Option<PathBuf>) -> Option<PathBuf> {
    opt.clone()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{LocalPreview, PreviewState};
    use crate::domain::MediaAsset;

    fn asset(id: i64, file_path: &str) -> MediaAsset {
        MediaAsset {
            id,
            vault_id: 1,
            vault_name: "musicas".into(),
            category_id: None,
            category_name: "MUSICAS".into(),
            category_color: String::new(),
            title: format!("track_{id}"),
            file_name: format!("track_{id}.mp3"),
            file_path: file_path.into(),
            format: "mp3".into(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: 60.0,
            width: 0,
            height: 0,
            size_bytes: 1,
            thumbnail_path: String::new(),
            compressed: false,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn only_media_that_started_playing_survives_navigation() {
        let mut preview = PreviewState::default();
        preview.set_asset(asset(1, "a.mp3"));
        assert!(!preview.is_session());

        preview.started = true;
        preview.stop_stream();
        assert!(preview.is_session(), "a finished track stays available");

        preview.set_asset(asset(2, "b.mp3"));
        assert!(!preview.is_session());
    }

    #[test]
    fn the_next_screen_keeps_listening_preferences_but_not_the_media() {
        let mut preview = PreviewState::default();
        preview.set_asset(asset(1, "a.mp3"));
        preview.started = true;
        preview.set_volume(30);
        preview.speed = 1.5;

        let next = preview.idle_copy();

        assert_eq!(next.effective_volume(), 30);
        assert_eq!(next.speed, 1.5);
        assert!(next.active_path().is_none());
        assert!(!next.is_session());
    }

    #[test]
    fn reconcile_follows_renames_and_drops_deleted_assets() {
        let mut preview = PreviewState::default();
        preview.set_asset(asset(1, "old.mp3"));
        preview.started = true;

        assert!(preview.reconcile(&[asset(1, "new.mp3")]));
        assert_eq!(preview.active_path(), Some(PathBuf::from("new.mp3")));
        assert!(preview.is_session());

        assert!(!preview.reconcile(&[asset(2, "other.mp3")]));
        assert!(preview.active_path().is_none());
        assert!(!preview.is_session());
    }

    #[test]
    fn clear_resets_all_preview_context_fields() {
        let mut preview = PreviewState::default();
        preview.set_local(LocalPreview {
            path: PathBuf::from("sample.mp4"),
            title: "Sample Clip".into(),
            duration: 42.5,
            size: 12_345,
            width: 1920,
            height: 1080,
            frame: Some(PathBuf::from("thumb.jpg")),
        });
        let info = preview.local_info().expect("a local file is loaded");
        assert_eq!((info.title.as_str(), info.duration), ("Sample Clip", 42.5));
        preview.current_secs = 15.0;
        preview.playing = true;
        preview.extracting_mp3 = true;

        preview.clear();

        assert!(preview.asset.is_none());
        assert!(preview.local_path.is_none());
        assert!(preview.local_info().is_none());
        assert!(preview.local_title.is_empty());
        assert_eq!(preview.local_duration, 0.0);
        assert_eq!(preview.local_size, 0);
        assert_eq!(preview.local_width, 0);
        assert_eq!(preview.local_height, 0);
        assert!(preview.remote_preview.is_none());
        assert!(preview.frame_image.is_none());
        assert!(preview.live_frame.is_none());
        assert_eq!(preview.current_secs, 0.0);
        assert!(!preview.playing);
        assert!(!preview.extracting_mp3);
        assert!(preview.active_path().is_none());
    }

    #[test]
    fn mute_keeps_the_chosen_volume_and_survives_clip_changes() {
        let mut preview = PreviewState::default();
        preview.set_volume(140);
        assert_eq!(preview.effective_volume(), 100);

        preview.set_volume(40);
        preview.toggle_mute();
        assert_eq!(preview.effective_volume(), 0);
        preview.clear();
        preview.toggle_mute();
        assert_eq!(preview.effective_volume(), 40);

        preview.set_volume(0);
        preview.toggle_mute();
        assert_eq!(preview.effective_volume(), 85);
    }

    #[test]
    fn timeline_follows_the_drag_position_until_released() {
        let mut preview = PreviewState {
            local_duration: 200.0,
            current_secs: 50.0,
            ..PreviewState::default()
        };
        assert_eq!(preview.progress(), 0.25);
        preview.scrub_secs = Some(150.0);
        assert_eq!(preview.progress(), 0.75);
        preview.stop_stream();
        assert_eq!(preview.progress(), 0.25);
    }
}
