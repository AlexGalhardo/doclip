//! Media Convert screen: Video transcoding, Audio conversion (-16 LUFS), 2-pass Video to GIF,
//! and preset-based Video Compression.

use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::*;

use crate::convert::{
    self, AudioChannels, AudioConvertRequest, AudioOutputFormat, ConvertOutput, GifDither,
    LoudnessMode, VideoAudioCodec, VideoCodec, VideoCompressPreset, VideoConvertRequest,
    VideoOutputFormat, VideoToGifRequest,
};
use crate::design::text;
use crate::i18n::{Lang, tr};
use crate::services::backend::reveal_in_explorer;
use crate::ui::DoClipApp;
use crate::ui::common::size_label;
use crate::ui::components::{ButtonKind, Look, Tone};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConvertTab {
    #[default]
    Video,
    Audio,
    Gif,
    Compress,
}

impl ConvertTab {
    const ALL: [Self; 4] = [Self::Video, Self::Audio, Self::Gif, Self::Compress];

    const fn label_key(self) -> &'static str {
        match self {
            Self::Video => "convert.mode_video",
            Self::Audio => "convert.mode_audio",
            Self::Gif => "convert.mode_gif",
            Self::Compress => "convert.mode_compress",
        }
    }
}

pub struct ConvertUiState {
    pub tab: ConvertTab,
    pub selected_asset_id: Option<i64>,
    // Video
    pub video_format: VideoOutputFormat,
    pub video_codec: VideoCodec,
    pub video_audio_codec: VideoAudioCodec,
    pub video_max_height: Option<u32>,
    // Audio
    pub audio_format: AudioOutputFormat,
    pub audio_loudness: LoudnessMode,
    pub audio_channels: AudioChannels,
    // GIF
    pub gif_fps: u32,
    pub gif_width: u32,
    pub gif_duration_secs: f64,
    pub gif_dither: GifDither,
    // Compress
    pub compress_preset: VideoCompressPreset,
    // Status
    pub busy: bool,
    pub last_output: Option<ConvertOutput>,
}

impl Default for ConvertUiState {
    fn default() -> Self {
        Self {
            tab: ConvertTab::Video,
            selected_asset_id: None,
            video_format: VideoOutputFormat::Mp4,
            video_codec: VideoCodec::H264,
            video_audio_codec: VideoAudioCodec::Aac,
            video_max_height: None,
            audio_format: AudioOutputFormat::Mp3,
            audio_loudness: LoudnessMode::TwoPass,
            audio_channels: AudioChannels::Original,
            gif_fps: 15,
            gif_width: 480,
            gif_duration_secs: 6.0,
            gif_dither: GifDither::Sierra24a,
            compress_preset: VideoCompressPreset::Balanced,
            busy: false,
            last_output: None,
        }
    }
}

impl DoClipApp {
    pub(crate) fn run_convert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.convert_ui.busy {
            return;
        }
        let asset = self
            .convert_ui
            .selected_asset_id
            .and_then(|id| self.snapshot.assets.iter().find(|a| a.id == id))
            .or_else(|| self.snapshot.assets.first())
            .cloned();
        let Some(asset) = asset else {
            self.toast_warning(tr(self.lang, "convert.no_clips"), window, cx);
            return;
        };

        let input = PathBuf::from(&asset.file_path);
        let stem = input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("converted");
        let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let out_dir = self.backend.default_vault_root().join("converted");

        let tools = self.tools.clone();
        let tab = self.convert_ui.tab;
        let video_format = self.convert_ui.video_format;
        let mut video_codec = self.convert_ui.video_codec;
        let mut video_audio_codec = self.convert_ui.video_audio_codec;
        if video_format == VideoOutputFormat::Webm {
            if matches!(video_codec, VideoCodec::H264 | VideoCodec::H265) {
                video_codec = VideoCodec::Vp9;
            }
            if matches!(
                video_audio_codec,
                VideoAudioCodec::Aac | VideoAudioCodec::Mp3 | VideoAudioCodec::Flac
            ) {
                video_audio_codec = VideoAudioCodec::Opus;
            }
        }
        let video_max_height = self.convert_ui.video_max_height;
        let audio_format = self.convert_ui.audio_format;
        let audio_loudness = self.convert_ui.audio_loudness;
        let audio_channels = self.convert_ui.audio_channels;
        let gif_fps = self.convert_ui.gif_fps;
        let gif_width = self.convert_ui.gif_width;
        let gif_duration_secs = self.convert_ui.gif_duration_secs;
        let gif_dither = self.convert_ui.gif_dither;
        let compress_preset = self.convert_ui.compress_preset;

        let output = match tab {
            ConvertTab::Video => {
                out_dir.join(format!("{stem}_{stamp}.{}", video_format.extension()))
            }
            ConvertTab::Audio => {
                out_dir.join(format!("{stem}_{stamp}.{}", audio_format.extension()))
            }
            ConvertTab::Gif => out_dir.join(format!("{stem}_{stamp}.gif")),
            ConvertTab::Compress => out_dir.join(format!("{stem}_compressed_{stamp}.mp4")),
        };

        self.convert_ui.busy = true;
        cx.notify();

        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    match tab {
                        ConvertTab::Video => convert::convert_video(
                            &tools,
                            &VideoConvertRequest {
                                input,
                                output,
                                format: video_format,
                                video_codec,
                                audio_codec: video_audio_codec,
                                crf: None,
                                max_height: video_max_height,
                                fps: None,
                                audio_bitrate_kbps: None,
                            },
                        ),
                        ConvertTab::Audio => convert::convert_audio(
                            &tools,
                            &AudioConvertRequest {
                                input,
                                output,
                                format: audio_format,
                                bitrate_kbps: None,
                                sample_rate: None,
                                channels: audio_channels,
                                loudness: audio_loudness,
                            },
                        ),
                        ConvertTab::Gif => convert::convert_video_to_gif_advanced(
                            &tools,
                            &VideoToGifRequest {
                                input,
                                output,
                                start_secs: 0.0,
                                duration_secs: gif_duration_secs,
                                fps: gif_fps,
                                width: gif_width,
                                dither: gif_dither,
                            },
                        ),
                        ConvertTab::Compress => {
                            convert::compress_video_preset(&tools, &input, &output, compress_preset)
                        }
                    }
                    .map_err(|err| err.to_string())
                })
                .await;

            let _ = this.update_in(cx, |app, window, cx| {
                app.convert_ui.busy = false;
                match result {
                    Ok(out) => {
                        let name = out
                            .output_path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("output")
                            .to_string();
                        let size = size_label(out.output_bytes, app.lang);
                        app.convert_ui.last_output = Some(out);
                        app.reload_snapshot();
                        let msg = tr(app.lang, "convert.done")
                            .replace("{name}", &name)
                            .replace("{size}", &size);
                        app.toast_success(msg, window, cx);
                    }
                    Err(err) => app.toast_error(err, window, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn choice_select(
    look: Look,
    id: &'static str,
    name: &'static str,
    choices: Vec<SharedString>,
    current: usize,
    pick: fn(&mut DoClipApp, usize, &mut Context<DoClipApp>),
    cx: &mut Context<DoClipApp>,
) -> Div {
    let view = cx.entity();
    let value = choices.get(current).cloned().unwrap_or_default();
    let select = look.select(id, name, value).w_full();
    div().w_full().child(
        select.dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, _| {
            choices
                .iter()
                .enumerate()
                .fold(menu.scrollable(true), |menu, (index, label)| {
                    menu.item(look.choice_item(
                        label.clone(),
                        index == current,
                        &view,
                        move |this: &mut DoClipApp, _, cx| {
                            pick(this, index, cx);
                            cx.notify();
                        },
                    ))
                })
        }),
    )
}

fn video_codec_label(codec: VideoCodec) -> &'static str {
    match codec {
        VideoCodec::H264 => "H.264 (libx264)",
        VideoCodec::H265 => "H.265 / HEVC",
        VideoCodec::Vp9 => "VP9",
        VideoCodec::Av1 => "AV1 (SVT-AV1)",
        VideoCodec::Copy => "Copy (remux)",
    }
}

fn video_audio_label(codec: VideoAudioCodec) -> &'static str {
    match codec {
        VideoAudioCodec::Aac => "AAC",
        VideoAudioCodec::Opus => "Opus",
        VideoAudioCodec::Mp3 => "MP3",
        VideoAudioCodec::Flac => "FLAC",
        VideoAudioCodec::Copy => "Copy",
        VideoAudioCodec::Mute => "Mute (no audio)",
    }
}

fn loudness_label(lang: Lang, mode: LoudnessMode) -> &'static str {
    match mode {
        LoudnessMode::Off => tr(lang, "convert.loudness_off"),
        LoudnessMode::SinglePass => tr(lang, "convert.loudness_1pass"),
        LoudnessMode::TwoPass => tr(lang, "convert.loudness_2pass"),
    }
}

fn channels_label(lang: Lang, ch: AudioChannels) -> &'static str {
    match ch {
        AudioChannels::Original => tr(lang, "convert.original"),
        AudioChannels::Mono => tr(lang, "convert.channels_mono"),
        AudioChannels::Stereo => tr(lang, "convert.channels_stereo"),
    }
}

fn preset_label(lang: Lang, preset: VideoCompressPreset) -> &'static str {
    match preset {
        VideoCompressPreset::Balanced => tr(lang, "convert.preset_balanced"),
        VideoCompressPreset::Compact => tr(lang, "convert.preset_compact"),
        VideoCompressPreset::HighQuality => tr(lang, "convert.preset_hq"),
    }
}

pub(crate) fn render_convert_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let state = &app.convert_ui;

    let tabs: Vec<SharedString> = ConvertTab::ALL
        .iter()
        .map(|tab| tr(lang, tab.label_key()).into())
        .collect();
    let active_tab = ConvertTab::ALL
        .iter()
        .position(|&t| t == state.tab)
        .unwrap_or(0);
    let view = cx.entity();
    let mode_switcher = look.segmented("conv-mode", &tabs, active_tab, move |idx, _, cx| {
        view.update(cx, |this, cx| {
            if let Some(&next) = ConvertTab::ALL.get(idx) {
                this.convert_ui.tab = next;
                cx.notify();
            }
        });
    });

    let assets = &app.snapshot.assets;
    let selected_idx = state
        .selected_asset_id
        .and_then(|id| assets.iter().position(|a| a.id == id))
        .unwrap_or(0);
    let asset_choices: Vec<SharedString> = assets
        .iter()
        .map(|a| format!("{} ({})", a.title, a.format.to_ascii_uppercase()).into())
        .collect();

    let clip_picker = if assets.is_empty() {
        look.status_bar(Tone::Warning, tr(lang, "convert.no_clips"), None)
    } else {
        look.field(
            tr(lang, "convert.source_clip"),
            choice_select(
                look,
                "conv-source-clip",
                tr(lang, "convert.source_clip"),
                asset_choices,
                selected_idx,
                |this, idx, _| {
                    if let Some(asset) = this.snapshot.assets.get(idx) {
                        this.convert_ui.selected_asset_id = Some(asset.id);
                    }
                },
                cx,
            ),
            None,
        )
    };

    let options = match state.tab {
        ConvertTab::Video => {
            const FORMATS: [VideoOutputFormat; 4] = [
                VideoOutputFormat::Mp4,
                VideoOutputFormat::Webm,
                VideoOutputFormat::Mkv,
                VideoOutputFormat::Mov,
            ];
            const CODECS: [VideoCodec; 5] = [
                VideoCodec::H264,
                VideoCodec::H265,
                VideoCodec::Vp9,
                VideoCodec::Av1,
                VideoCodec::Copy,
            ];
            const AUDIOS: [VideoAudioCodec; 6] = [
                VideoAudioCodec::Aac,
                VideoAudioCodec::Opus,
                VideoAudioCodec::Mp3,
                VideoAudioCodec::Flac,
                VideoAudioCodec::Copy,
                VideoAudioCodec::Mute,
            ];
            const HEIGHTS: [Option<u32>; 5] = [None, Some(2160), Some(1080), Some(720), Some(480)];

            let fmt_idx = FORMATS
                .iter()
                .position(|&f| f == state.video_format)
                .unwrap_or(0);
            let codec_idx = CODECS
                .iter()
                .position(|&c| c == state.video_codec)
                .unwrap_or(0);
            let audio_idx = AUDIOS
                .iter()
                .position(|&a| a == state.video_audio_codec)
                .unwrap_or(0);
            let height_idx = HEIGHTS
                .iter()
                .position(|&h| h == state.video_max_height)
                .unwrap_or(0);

            v_flex()
                .w_full()
                .gap(look.px(14.0))
                .child(
                    h_flex()
                        .w_full()
                        .gap(look.px(14.0))
                        .child(
                            div().flex_1().child(
                                look.field(
                                    tr(lang, "convert.format"),
                                    choice_select(
                                        look,
                                        "conv-v-fmt",
                                        tr(lang, "convert.format"),
                                        FORMATS
                                            .iter()
                                            .map(|f| f.extension().to_ascii_uppercase().into())
                                            .collect(),
                                        fmt_idx,
                                        |this, idx, _| {
                                            const LIST: [VideoOutputFormat; 4] = [
                                                VideoOutputFormat::Mp4,
                                                VideoOutputFormat::Webm,
                                                VideoOutputFormat::Mkv,
                                                VideoOutputFormat::Mov,
                                            ];
                                            if let Some(&f) = LIST.get(idx) {
                                                this.convert_ui.video_format = f;
                                                if f == VideoOutputFormat::Webm {
                                                    this.convert_ui.video_codec = VideoCodec::Vp9;
                                                    this.convert_ui.video_audio_codec =
                                                        VideoAudioCodec::Opus;
                                                }
                                            }
                                        },
                                        cx,
                                    ),
                                    None,
                                ),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                look.field(
                                    tr(lang, "convert.video_codec"),
                                    choice_select(
                                        look,
                                        "conv-v-codec",
                                        tr(lang, "convert.video_codec"),
                                        CODECS
                                            .iter()
                                            .map(|&c| video_codec_label(c).into())
                                            .collect(),
                                        codec_idx,
                                        |this, idx, _| {
                                            const LIST: [VideoCodec; 5] = [
                                                VideoCodec::H264,
                                                VideoCodec::H265,
                                                VideoCodec::Vp9,
                                                VideoCodec::Av1,
                                                VideoCodec::Copy,
                                            ];
                                            if let Some(&c) = LIST.get(idx) {
                                                this.convert_ui.video_codec = c;
                                            }
                                        },
                                        cx,
                                    ),
                                    None,
                                ),
                            ),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap(look.px(14.0))
                        .child(
                            div().flex_1().child(
                                look.field(
                                    tr(lang, "convert.audio_codec"),
                                    choice_select(
                                        look,
                                        "conv-v-audio",
                                        tr(lang, "convert.audio_codec"),
                                        AUDIOS
                                            .iter()
                                            .map(|&a| video_audio_label(a).into())
                                            .collect(),
                                        audio_idx,
                                        |this, idx, _| {
                                            const LIST: [VideoAudioCodec; 6] = [
                                                VideoAudioCodec::Aac,
                                                VideoAudioCodec::Opus,
                                                VideoAudioCodec::Mp3,
                                                VideoAudioCodec::Flac,
                                                VideoAudioCodec::Copy,
                                                VideoAudioCodec::Mute,
                                            ];
                                            if let Some(&a) = LIST.get(idx) {
                                                this.convert_ui.video_audio_codec = a;
                                            }
                                        },
                                        cx,
                                    ),
                                    None,
                                ),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                look.field(
                                    tr(lang, "convert.resolution"),
                                    choice_select(
                                        look,
                                        "conv-v-res",
                                        tr(lang, "convert.resolution"),
                                        HEIGHTS
                                            .iter()
                                            .map(|h| match h {
                                                None => tr(lang, "convert.original").into(),
                                                Some(p) => format!("{p}p").into(),
                                            })
                                            .collect(),
                                        height_idx,
                                        |this, idx, _| {
                                            const LIST: [Option<u32>; 5] = [
                                                None,
                                                Some(2160),
                                                Some(1080),
                                                Some(720),
                                                Some(480),
                                            ];
                                            if let Some(&h) = LIST.get(idx) {
                                                this.convert_ui.video_max_height = h;
                                            }
                                        },
                                        cx,
                                    ),
                                    None,
                                ),
                            ),
                        ),
                )
        }
        ConvertTab::Audio => {
            const FORMATS: [AudioOutputFormat; 5] = [
                AudioOutputFormat::Mp3,
                AudioOutputFormat::Wav,
                AudioOutputFormat::Flac,
                AudioOutputFormat::Opus,
                AudioOutputFormat::Aac,
            ];
            const LOUDNESS: [LoudnessMode; 3] = [
                LoudnessMode::Off,
                LoudnessMode::SinglePass,
                LoudnessMode::TwoPass,
            ];
            const CHANNELS: [AudioChannels; 3] = [
                AudioChannels::Original,
                AudioChannels::Stereo,
                AudioChannels::Mono,
            ];

            let fmt_idx = FORMATS
                .iter()
                .position(|&f| f == state.audio_format)
                .unwrap_or(0);
            let loud_idx = LOUDNESS
                .iter()
                .position(|&l| l == state.audio_loudness)
                .unwrap_or(2);
            let ch_idx = CHANNELS
                .iter()
                .position(|&c| c == state.audio_channels)
                .unwrap_or(0);

            v_flex()
                .w_full()
                .gap(look.px(14.0))
                .child(
                    h_flex()
                        .w_full()
                        .gap(look.px(14.0))
                        .child(
                            div().flex_1().child(
                                look.field(
                                    tr(lang, "convert.format"),
                                    choice_select(
                                        look,
                                        "conv-a-fmt",
                                        tr(lang, "convert.format"),
                                        FORMATS
                                            .iter()
                                            .map(|f| f.extension().to_ascii_uppercase().into())
                                            .collect(),
                                        fmt_idx,
                                        |this, idx, _| {
                                            const LIST: [AudioOutputFormat; 5] = [
                                                AudioOutputFormat::Mp3,
                                                AudioOutputFormat::Wav,
                                                AudioOutputFormat::Flac,
                                                AudioOutputFormat::Opus,
                                                AudioOutputFormat::Aac,
                                            ];
                                            if let Some(&f) = LIST.get(idx) {
                                                this.convert_ui.audio_format = f;
                                            }
                                        },
                                        cx,
                                    ),
                                    None,
                                ),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                look.field(
                                    tr(lang, "convert.loudness"),
                                    choice_select(
                                        look,
                                        "conv-a-loud",
                                        tr(lang, "convert.loudness"),
                                        LOUDNESS
                                            .iter()
                                            .map(|&l| loudness_label(lang, l).into())
                                            .collect(),
                                        loud_idx,
                                        |this, idx, _| {
                                            const LIST: [LoudnessMode; 3] = [
                                                LoudnessMode::Off,
                                                LoudnessMode::SinglePass,
                                                LoudnessMode::TwoPass,
                                            ];
                                            if let Some(&l) = LIST.get(idx) {
                                                this.convert_ui.audio_loudness = l;
                                            }
                                        },
                                        cx,
                                    ),
                                    None,
                                ),
                            ),
                        ),
                )
                .child(
                    look.field(
                        tr(lang, "convert.channels"),
                        choice_select(
                            look,
                            "conv-a-ch",
                            tr(lang, "convert.channels"),
                            CHANNELS
                                .iter()
                                .map(|&c| channels_label(lang, c).into())
                                .collect(),
                            ch_idx,
                            |this, idx, _| {
                                const LIST: [AudioChannels; 3] = [
                                    AudioChannels::Original,
                                    AudioChannels::Stereo,
                                    AudioChannels::Mono,
                                ];
                                if let Some(&c) = LIST.get(idx) {
                                    this.convert_ui.audio_channels = c;
                                }
                            },
                            cx,
                        ),
                        None,
                    ),
                )
        }
        ConvertTab::Gif => {
            const FPS: [u32; 4] = [10, 12, 15, 24];
            const WIDTHS: [u32; 4] = [320, 480, 640, 800];
            const DURS: [f64; 4] = [3.0, 6.0, 10.0, 15.0];
            const DITHERS: [GifDither; 4] = [
                GifDither::Sierra24a,
                GifDither::Bayer,
                GifDither::FloydSteinberg,
                GifDither::None,
            ];

            let fps_idx = FPS.iter().position(|&f| f == state.gif_fps).unwrap_or(2);
            let width_idx = WIDTHS
                .iter()
                .position(|&w| w == state.gif_width)
                .unwrap_or(1);
            let dur_idx = DURS
                .iter()
                .position(|&d| (d - state.gif_duration_secs).abs() < 0.1)
                .unwrap_or(1);
            let dither_idx = DITHERS
                .iter()
                .position(|&d| d == state.gif_dither)
                .unwrap_or(0);

            v_flex()
                .w_full()
                .gap(look.px(14.0))
                .child(
                    h_flex()
                        .w_full()
                        .gap(look.px(14.0))
                        .child(div().flex_1().child(look.field(
                            tr(lang, "convert.gif_fps"),
                            choice_select(
                                look,
                                "conv-g-fps",
                                tr(lang, "convert.gif_fps"),
                                FPS.iter().map(|f| format!("{f} fps").into()).collect(),
                                fps_idx,
                                |this, idx, _| {
                                    const LIST: [u32; 4] = [10, 12, 15, 24];
                                    if let Some(&f) = LIST.get(idx) {
                                        this.convert_ui.gif_fps = f;
                                    }
                                },
                                cx,
                            ),
                            None,
                        )))
                        .child(div().flex_1().child(look.field(
                            tr(lang, "convert.gif_width"),
                            choice_select(
                                look,
                                "conv-g-width",
                                tr(lang, "convert.gif_width"),
                                WIDTHS.iter().map(|w| format!("{w} px").into()).collect(),
                                width_idx,
                                |this, idx, _| {
                                    const LIST: [u32; 4] = [320, 480, 640, 800];
                                    if let Some(&w) = LIST.get(idx) {
                                        this.convert_ui.gif_width = w;
                                    }
                                },
                                cx,
                            ),
                            None,
                        ))),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap(look.px(14.0))
                        .child(div().flex_1().child(look.field(
                            tr(lang, "convert.gif_duration"),
                            choice_select(
                                look,
                                "conv-g-dur",
                                tr(lang, "convert.gif_duration"),
                                DURS.iter().map(|d| format!("{d:.0} s").into()).collect(),
                                dur_idx,
                                |this, idx, _| {
                                    const LIST: [f64; 4] = [3.0, 6.0, 10.0, 15.0];
                                    if let Some(&d) = LIST.get(idx) {
                                        this.convert_ui.gif_duration_secs = d;
                                    }
                                },
                                cx,
                            ),
                            None,
                        )))
                        .child(div().flex_1().child(look.field(
                            tr(lang, "convert.gif_dither"),
                            choice_select(
                                look,
                                "conv-g-dither",
                                tr(lang, "convert.gif_dither"),
                                vec![
                                    "Sierra2 4A".into(),
                                    "Bayer".into(),
                                    "Floyd-Steinberg".into(),
                                    "None".into(),
                                ],
                                dither_idx,
                                |this, idx, _| {
                                    const LIST: [GifDither; 4] = [
                                        GifDither::Sierra24a,
                                        GifDither::Bayer,
                                        GifDither::FloydSteinberg,
                                        GifDither::None,
                                    ];
                                    if let Some(&d) = LIST.get(idx) {
                                        this.convert_ui.gif_dither = d;
                                    }
                                },
                                cx,
                            ),
                            None,
                        ))),
                )
        }
        ConvertTab::Compress => {
            const PRESETS: [VideoCompressPreset; 3] = [
                VideoCompressPreset::Balanced,
                VideoCompressPreset::Compact,
                VideoCompressPreset::HighQuality,
            ];
            let preset_idx = PRESETS
                .iter()
                .position(|&p| p == state.compress_preset)
                .unwrap_or(0);
            v_flex().w_full().child(
                look.field(
                    tr(lang, "convert.preset"),
                    choice_select(
                        look,
                        "conv-c-preset",
                        tr(lang, "convert.preset"),
                        PRESETS
                            .iter()
                            .map(|&p| preset_label(lang, p).into())
                            .collect(),
                        preset_idx,
                        |this, idx, _| {
                            const LIST: [VideoCompressPreset; 3] = [
                                VideoCompressPreset::Balanced,
                                VideoCompressPreset::Compact,
                                VideoCompressPreset::HighQuality,
                            ];
                            if let Some(&p) = LIST.get(idx) {
                                this.convert_ui.compress_preset = p;
                            }
                        },
                        cx,
                    ),
                    None,
                ),
            )
        }
    };

    let run_label = if state.busy {
        tr(lang, "convert.running")
    } else {
        tr(lang, "convert.run")
    };

    let last_card = state.last_output.as_ref().map(|out| {
        let out_path = out.output_path.clone();
        let summary = format!(
            "{} · {} → {}",
            out.output_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("output"),
            size_label(out.input_bytes, lang),
            size_label(out.output_bytes, lang),
        );
        look.panel().w_full().p(look.px(16.0)).child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap(look.px(12.0))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(look.px(2.0))
                        .child(
                            look.text(text::LABEL, look.ui.ok, tr(lang, "convert.last_output"))
                                .font_semibold(),
                        )
                        .child(look.text(text::BODY, look.ui.text, summary).truncate()),
                )
                .child(
                    look.button(
                        "conv-open-output",
                        ButtonKind::Secondary,
                        Some(LucideIcon::FolderOpen),
                        tr(lang, "convert.open_output"),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if let Err(err) = reveal_in_explorer(&out_path) {
                            this.toast_error(err, window, cx);
                        }
                    })),
                ),
        )
    });

    div().size_full().min_h_0().child(
        v_flex()
            .size_full()
            .overflow_y_scrollbar()
            .gap(look.px(16.0))
            .child(
                v_flex()
                    .w_full()
                    .max_w(look.px(920.0))
                    .gap(look.px(16.0))
                    .child(h_flex().child(mode_switcher))
                    .child(
                        look.panel().w_full().p(look.px(20.0)).child(
                            v_flex()
                                .w_full()
                                .gap(look.px(16.0))
                                .child(clip_picker)
                                .child(options)
                                .child(
                                    h_flex().w_full().justify_end().child(
                                        look.button(
                                            "conv-run",
                                            ButtonKind::Primary,
                                            Some(LucideIcon::Repeat),
                                            run_label,
                                        )
                                        .loading(state.busy)
                                        .disabled(state.busy || assets.is_empty())
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                this.run_convert(window, cx);
                                            }),
                                        ),
                                    ),
                                ),
                        ),
                    )
                    .children(last_card),
            )
            .child(app.mini_room()),
    )
}
