//! Pieces shared by the Edit Video, 60 Seconds and History screens: the column layout, the library
//! picker, the timeline filmstrip and the player transport.

use std::path::{Path, PathBuf};

use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{MediaAsset, SPLIT_CHUNK_SECS, format_bytes, format_duration};
use crate::i18n::{Lang, tr};
use crate::media::{self, FILMSTRIP_FRAMES};
use crate::services::backend::{open_in_native_player, reveal_in_explorer};
use crate::ui::DoClipApp;
use crate::ui::common::{Highlight, PageId, highlight};
use crate::ui::player_controls::control_chip;

/// How many of the newest videos the "Recent" chip lists.
pub const RECENT_LIMIT: usize = 20;
/// The picker is rebuilt on every video frame, so it never builds more rows than this.
const PICKER_MAX_ROWS: usize = 100;
const COLUMN_GAP: f32 = 16.0;

/// Which part of the library the picker lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PickerChip {
    #[default]
    Recent,
    All,
    Vault(i64),
}

pub struct PickerState {
    pub search_input: Entity<InputState>,
    pub chip: PickerChip,
}

impl PickerState {
    pub fn new(lang: Lang, window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(tr(lang, "picker.search")));
        Self {
            search_input,
            chip: PickerChip::default(),
        }
    }
}

/// Videos the picker lists. `longer_than` hides shorter clips (`0.0` keeps all), and the selected
/// video stays listed even when it is older than the recent ones.
#[must_use]
pub fn filter_library<'a>(
    assets: &'a [MediaAsset],
    chip: PickerChip,
    query: &str,
    longer_than: f64,
    selected: Option<i64>,
) -> Vec<&'a MediaAsset> {
    let needle = query.trim().to_lowercase();
    let eligible = |asset: &MediaAsset| {
        asset.format.eq_ignore_ascii_case("mp4")
            && (longer_than <= 0.0 || asset.duration_secs > longer_than)
    };
    let mut list: Vec<&MediaAsset> = assets
        .iter()
        .filter(|a| eligible(a))
        .filter(|a| match chip {
            PickerChip::Vault(vault_id) => a.vault_id == vault_id,
            PickerChip::Recent | PickerChip::All => true,
        })
        .filter(|a| needle.is_empty() || a.title.to_lowercase().contains(&needle))
        .collect();

    if chip == PickerChip::All {
        list.sort_by_key(|a| a.title.to_lowercase());
    } else {
        list.sort_by_key(|a| std::cmp::Reverse(a.id));
    }
    // A search reaches the whole library, not only the newest videos.
    if chip == PickerChip::Recent && needle.is_empty() {
        list.truncate(RECENT_LIMIT);
        if let Some(id) = selected
            && list.iter().all(|a| a.id != id)
            && let Some(asset) = assets.iter().find(|a| a.id == id && eligible(a))
        {
            list.insert(0, asset);
        }
    }
    list
}

/// Column sizes of a studio screen for the room beside the sidebar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Workbench {
    pub side_w: f32,
    pub center_w: f32,
    pub panel_w: f32,
    /// The right panel goes below the center column.
    pub stacked: bool,
    pub height: f32,
    pub rem: f32,
}

impl Workbench {
    /// `side_share` is the fraction of the width the left column asks for.
    #[must_use]
    pub fn fit(content_w: f32, content_h: f32, rem: f32, side_share: f32) -> Self {
        let stacked = content_w < 920.0;
        let share = if stacked {
            side_share + 0.06
        } else {
            side_share
        };
        let max_side = (rem * 21.0).clamp(240.0, 340.0);
        let side_w = (content_w * share).clamp(192.0, max_side);
        let (center_w, panel_w) = if stacked {
            let center = (content_w - side_w - COLUMN_GAP).max(280.0);
            (center, center)
        } else {
            let max_panel = (rem * 23.0).clamp(276.0, 380.0);
            let panel = (content_w * 0.25).clamp(240.0, max_panel);
            (
                (content_w - side_w - panel - 2.0 * COLUMN_GAP).max(320.0),
                panel,
            )
        };
        Self {
            side_w,
            center_w,
            panel_w,
            stacked,
            height: content_h.max(440.0),
            rem,
        }
    }

    #[must_use]
    pub fn of(app: &DoClipApp, side_share: f32) -> Self {
        let dp = app.display_profile;
        let rem = dp.base_font_px * f32::from(app.zoom_pct) / 100.0;
        let sidebar = app.sidebar_width();
        let audio_bar = if app.mini.as_ref().is_some_and(|mini| mini.is_audio()) {
            80.0
        } else {
            0.0
        };
        let width = dp.width as f32 - sidebar - 2.0 * dp.page_pad_px - 12.0;
        let height = dp.height as f32 - (32.0 + 3.0 * rem) - 2.0 * dp.page_pad_px - audio_bar;
        Self::fit(width, height, rem, side_share)
    }

    /// Height of the video stage, leaving room for the transport and `below` pixels under it.
    #[must_use]
    pub fn stage_height(self, below: f32) -> f32 {
        (self.height - below - self.rem * 2.5 - 40.0).clamp(180.0, 900.0)
    }
}

/// Lays out the three columns, moving the right panel under the center one when space is short.
pub(crate) fn studio_columns(bench: Workbench, left: Div, center: Div, right: Div) -> Div {
    let row = h_flex().w_full().items_start().gap(px(COLUMN_GAP));
    let center = center.flex_1().min_w_0();
    if bench.stacked {
        row.child(left).child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(COLUMN_GAP))
                .child(center.w_full())
                .child(right.w_full()),
        )
    } else {
        row.child(left)
            .child(center)
            .child(right.w(px(bench.panel_w)).flex_shrink_0())
    }
}

pub(crate) fn studio_card(app: &DoClipApp, cx: &Context<DoClipApp>) -> Div {
    let theme = cx.theme();
    let bg = if app.dark {
        theme.secondary
    } else {
        theme.background
    };
    v_flex()
        .p_3()
        .gap_2p5()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .bg(bg)
}

/// Solid button in the accent chosen in Settings.
pub(crate) fn accent_button(id: impl Into<ElementId>, accent: Highlight, cx: &App) -> Button {
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .color(accent.color)
                .foreground(accent.foreground)
                .hover(accent.color.opacity(0.85))
                .active(accent.color.opacity(0.7)),
        )
        .bg(accent.color)
}

/// Poster tile with an optional duration badge.
pub(crate) fn thumbnail(path: Option<PathBuf>, width: f32, badge: Option<String>) -> Div {
    div()
        .relative()
        .w(px(width))
        .h(px(width * 9.0 / 16.0))
        .flex_shrink_0()
        .rounded_sm()
        .overflow_hidden()
        .bg(hsla(0.0, 0.0, 0.5, 0.18))
        .when_some(path, |tile, path| {
            tile.child(img(path).size_full().object_fit(ObjectFit::Cover))
        })
        .when_some(badge, |tile, badge| {
            tile.child(
                div()
                    .absolute()
                    .right_1()
                    .bottom_1()
                    .px_1()
                    .rounded_sm()
                    .bg(hsla(0.0, 0.0, 0.0, 0.82))
                    .text_xs()
                    .text_color(gpui_kit::white())
                    .child(badge),
            )
        })
}

pub(crate) fn asset_poster(asset: &MediaAsset) -> Option<PathBuf> {
    (!asset.thumbnail_path.is_empty()).then(|| PathBuf::from(&asset.thumbnail_path))
}

/// "vault · 1080p · 212 MB".
fn asset_meta(asset: &MediaAsset) -> String {
    let short_side = asset.width.min(asset.height);
    let resolution = if short_side > 0 {
        format!(" · {short_side}p")
    } else {
        String::new()
    };
    format!(
        "{}{resolution} · {}",
        asset.vault_name,
        format_bytes(asset.size_bytes)
    )
}

pub(crate) fn render_library_picker(
    app: &DoClipApp,
    page: PageId,
    bench: Workbench,
    cx: &mut Context<DoClipApp>,
) -> Div {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let border = cx.theme().border;
    let hover = cx.theme().foreground.opacity(0.06);
    let accent = highlight(app.accent, app.dark);
    let only_long = page == PageId::Split60;
    let (picker, selected, local) = if only_long {
        (
            &app.split_ui.picker,
            app.split_ui.selected_asset_id,
            app.split_ui.local_preview.as_ref(),
        )
    } else {
        (
            &app.edit_ui.picker,
            app.edit_ui.selected_asset_id,
            app.edit_ui.local_preview.as_ref(),
        )
    };
    let chip = picker.chip;
    let query = picker.search_input.read(cx).value().to_string();
    let longer_than = if only_long { SPLIT_CHUNK_SECS } else { 0.0 };
    let assets = &app.snapshot.assets;
    let list = filter_library(assets, chip, &query, longer_than, selected);
    let hidden = list.len().saturating_sub(PICKER_MAX_ROWS);
    let with_videos = filter_library(assets, PickerChip::All, "", longer_than, None);
    let thumb_w = (bench.side_w * 0.28).clamp(72.0, 142.0);

    let chips = std::iter::once((PickerChip::Recent, tr(lang, "picker.recent").to_string()))
        .chain(
            app.snapshot
                .vaults
                .iter()
                .filter(|v| with_videos.iter().any(|a| a.vault_id == v.id))
                .map(|v| (PickerChip::Vault(v.id), v.name.clone())),
        )
        .chain(std::iter::once((
            PickerChip::All,
            tr(lang, "picker.all").to_string(),
        )))
        .map(|(value, label)| {
            let id = match value {
                PickerChip::Recent => "pick-chip-recent".to_string(),
                PickerChip::All => "pick-chip-all".to_string(),
                PickerChip::Vault(vault_id) => format!("pick-chip-{vault_id}"),
            };
            let button = if value == chip {
                accent_button(id, accent, cx)
            } else {
                Button::new(id).outline()
            };
            button
                .small()
                .label(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.picker_mut(page).chip = value;
                    cx.notify();
                }))
        })
        .collect::<Vec<_>>();

    let rows = list
        .into_iter()
        .take(PICKER_MAX_ROWS)
        .map(|asset| {
            let id = asset.id;
            let active = local.is_none() && selected == Some(id);
            h_flex()
                .id(format!("pick-asset-{id}"))
                .w_full()
                .gap_2p5()
                .p_1p5()
                .rounded_md()
                .border_1()
                .border_color(if active {
                    accent.color
                } else {
                    gpui_kit::transparent_black()
                })
                .when(active, |row| row.bg(accent.soft))
                .hover(move |s| if active { s } else { s.bg(hover) })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.pick_library_asset(page, id, window, cx);
                }))
                .child(thumbnail(
                    asset_poster(asset),
                    thumb_w,
                    Some(format_duration(asset.duration_secs)),
                ))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .truncate()
                                .child(asset.title.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .truncate()
                                .child(asset_meta(asset)),
                        )
                        .when(active, |info| {
                            info.child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(accent.color)
                                    .child(tr(lang, "picker.selected")),
                            )
                        }),
                )
        })
        .collect::<Vec<_>>();
    let empty = rows.is_empty() && local.is_none();

    studio_card(app, cx)
        .w(px(bench.side_w))
        .h(px(bench.height))
        .flex_shrink_0()
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_base()
                        .font_bold()
                        .child(tr(lang, "picker.title")),
                )
                .child(
                    Button::new("pick-upload")
                        .outline()
                        .small()
                        .label(tr(lang, "picker.upload"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if page == PageId::Split60 {
                                this.pick_split60_local_video(window, cx);
                            } else {
                                this.pick_edit_local_video(window, cx);
                            }
                        })),
                ),
        )
        .child(Input::new(&picker.search_input))
        .child(h_flex().w_full().flex_wrap().gap_1p5().children(chips))
        .when(only_long, |panel| {
            panel.child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(tr(lang, "picker.only_long")),
            )
        })
        .child(
            v_flex()
                .w_full()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .gap_1()
                .when_some(local, |rows_box, file| {
                    rows_box.child(
                        v_flex()
                            .w_full()
                            .p_2()
                            .rounded_md()
                            .border_1()
                            .border_color(accent.color)
                            .bg(accent.soft)
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .truncate()
                                    .child(file.title.clone()),
                            )
                            .child(div().text_xs().text_color(muted).child(format!(
                                "{} · {} · {}×{}",
                                tr(lang, "picker.local"),
                                format_duration(file.duration),
                                file.width,
                                file.height
                            ))),
                    )
                })
                .children(rows)
                .when(hidden > 0, |rows_box| {
                    rows_box.child(
                        div()
                            .p_2()
                            .text_xs()
                            .text_color(muted)
                            .child(tr(lang, "picker.more").replace("{n}", &hidden.to_string())),
                    )
                })
                .when(empty, |rows_box| {
                    rows_box.child(
                        div()
                            .p_3()
                            .rounded_md()
                            .border_1()
                            .border_color(border)
                            .text_xs()
                            .text_color(muted)
                            .child(tr(lang, "picker.empty")),
                    )
                }),
        )
}

/// One choice of a [`dropdown`].
pub(crate) struct Choice {
    pub id: i64,
    pub label: String,
}

/// Single-choice popover that looks like a form field.
pub(crate) fn dropdown(
    id: &'static str,
    choices: Vec<Choice>,
    selected: Option<i64>,
    open: bool,
    set_open: fn(&mut DoClipApp, bool),
    pick: fn(&mut DoClipApp, i64),
    cx: &mut Context<DoClipApp>,
) -> impl IntoElement + use<> {
    let view = cx.entity();
    let hover = cx.theme().foreground.opacity(0.08);
    let current = choices
        .iter()
        .find(|c| selected == Some(c.id))
        .map_or_else(|| "—".to_string(), |c| c.label.clone());
    let mut full_width = StyleRefinement::default();
    full_width.size.width = Some(relative(1.0).into());

    let rows = choices.into_iter().map(|choice| {
        let value = choice.id;
        h_flex()
            .id(format!("{id}-{value}"))
            .w_full()
            .justify_between()
            .items_center()
            .gap_2()
            .px_2p5()
            .py_1p5()
            .rounded_md()
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                pick(this, value);
                set_open(this, false);
                cx.notify();
            }))
            .child(div().text_xs().truncate().child(choice.label))
            .when(selected == Some(value), |row| {
                row.child(Icon::new(IconName::Check).xsmall())
            })
    });
    let rows = rows.collect::<Vec<_>>();

    Popover::new(id)
        .anchor(Anchor::TopLeft)
        .trigger_style(full_width)
        .open(open)
        .on_open_change(move |open, _, cx| {
            let open = *open;
            view.update(cx, |this, cx| {
                set_open(this, open);
                cx.notify();
            });
        })
        .trigger(
            Button::new(format!("{id}-trigger"))
                .outline()
                .w_full()
                .dropdown_caret(true)
                .label(current),
        )
        .p_1p5()
        .w(px(280.))
        .child(
            v_flex()
                .w_full()
                .max_h(px(260.))
                .overflow_y_scrollbar()
                .gap_0p5()
                .children(rows),
        )
}

/// Controls under a studio video stage, with the same actions as the inline player.
pub(crate) fn render_transport(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let preview = &app.preview;
    // The fullscreen view owns the sliders while it is open.
    let Some(path) = preview
        .active_path()
        .filter(|_| app.video_fullscreen.is_none())
    else {
        return div();
    };
    let lang = app.lang;
    let white = gpui_kit::white();
    let accent = highlight(app.accent, true).color;
    let asset_id = preview.asset.as_ref().map(|a| a.id);
    let extracting = preview.extracting_mp3;
    let reveal_path = path.clone();

    h_flex()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap_2()
        .px_3()
        .py_1p5()
        .child(
            control_chip("studio-play-pause", white)
                .child(Icon::new(if preview.playing {
                    IconName::Pause
                } else {
                    IconName::Play
                }))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.toggle_video_play_pause(window, cx);
                })),
        )
        .child(div().text_xs().text_color(white).child(format!(
            "{} / {}",
            format_duration(preview.position_secs()),
            format_duration(preview.active_duration()),
        )))
        .child(
            app.player_sliders
                .seek_bar(accent, lang)
                .flex_1()
                .min_w(px(160.)),
        )
        .child(
            app.player_sliders
                .volume_control(preview, lang, white, accent, cx),
        )
        .child(
            control_chip("studio-speed", white)
                .child(format!("{}x", preview.speed))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.cycle_video_speed(window, cx);
                })),
        )
        .when_some(asset_id, |row, id| {
            row.child(
                control_chip("studio-mp3", white)
                    .child(if extracting { "..." } else { "MP3" })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.extract_preview_audio_mp3(id, window, cx);
                    })),
            )
        })
        .child(
            control_chip("studio-folder", white)
                .child(Icon::new(IconName::FolderOpen))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Err(err) = reveal_in_explorer(&reveal_path) {
                        this.toast_error(err, window, cx);
                    }
                })),
        )
        .child(
            control_chip("studio-external", white)
                .child(Icon::new(IconName::ExternalLink))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Err(err) = open_in_native_player(&path) {
                        this.toast_error(err, window, cx);
                    }
                })),
        )
        .child(
            control_chip("studio-fullscreen", white)
                .child(tr(lang, "player.fullscreen"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.enter_video_fullscreen(window, cx);
                })),
        )
}

/// Timeline thumbnails of the video open in Edit Video or 60 Seconds.
#[derive(Debug, Default)]
pub struct Filmstrip {
    source: Option<PathBuf>,
    frames: Vec<Option<PathBuf>>,
}

impl Filmstrip {
    /// Frame `index` of `source`, when it has been extracted already.
    #[must_use]
    pub fn frame(&self, source: Option<&Path>, index: usize) -> Option<PathBuf> {
        if source.is_none() || self.source.as_deref() != source {
            return None;
        }
        self.frames.get(index).cloned().flatten()
    }

    /// The whole strip as equal cells, for use behind the trim window.
    pub(crate) fn cells(&self, source: Option<&Path>) -> Div {
        h_flex()
            .size_full()
            .gap(px(2.))
            .children((0..FILMSTRIP_FRAMES).map(|index| {
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .bg(hsla(0.0, 0.0, 0.5, 0.18))
                    .when_some(self.frame(source, index), |cell, path| {
                        cell.child(img(path).size_full().object_fit(ObjectFit::Cover))
                    })
            }))
    }
}

impl DoClipApp {
    pub(crate) fn picker_mut(&mut self, page: PageId) -> &mut PickerState {
        if page == PageId::Split60 {
            &mut self.split_ui.picker
        } else {
            &mut self.edit_ui.picker
        }
    }

    pub(crate) fn asset_by_id(&self, asset_id: i64) -> Option<&MediaAsset> {
        self.snapshot.assets.iter().find(|a| a.id == asset_id)
    }

    fn source_of(&self, local: Option<&PathBuf>, asset_id: Option<i64>) -> Option<(PathBuf, f64)> {
        if let Some(local) = local {
            let duration = if self.active_page == PageId::Split60 {
                self.split_ui.local_duration
            } else {
                self.edit_ui.local_duration
            };
            return Some((local.clone(), duration));
        }
        let asset = self.asset_by_id(asset_id?)?;
        Some((PathBuf::from(&asset.file_path), asset.duration_secs))
    }

    /// Video chosen in the current studio screen and its duration.
    pub(crate) fn studio_source(&self) -> Option<(PathBuf, f64)> {
        match self.active_page {
            PageId::EditVideo => self.source_of(
                self.edit_ui.local_file.as_ref(),
                self.edit_ui.selected_asset_id,
            ),
            PageId::Split60 => self.source_of(
                self.split_ui.local_file.as_ref(),
                self.split_ui.selected_asset_id,
            ),
            _ => None,
        }
    }

    /// Whether the player shows the chosen video, not an exported result or a generated part.
    pub(crate) fn previewing_source(&self) -> bool {
        self.studio_source()
            .is_some_and(|(path, _)| self.preview.active_path() == Some(path))
    }

    /// Starts extracting the timeline thumbnails whenever another video is chosen.
    pub(crate) fn sync_filmstrip(&mut self, cx: &mut Context<Self>) {
        let Some((path, duration)) = self.studio_source() else {
            return;
        };
        if self.filmstrip.source.as_ref() == Some(&path) {
            return;
        }
        self.filmstrip = Filmstrip {
            source: Some(path.clone()),
            frames: Vec::new(),
        };
        let tools = self.tools.clone();
        let cache = self.backend.thumb_dir().to_path_buf();
        cx.spawn(async move |this, cx| {
            let video = path.clone();
            let frames = cx
                .background_executor()
                .spawn(async move { media::extract_filmstrip(&tools, &video, &cache, duration) })
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.filmstrip.source.as_ref() == Some(&path) {
                    app.filmstrip.frames = frames;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn pick_library_asset(
        &mut self,
        page: PageId,
        asset_id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(asset) = self.asset_by_id(asset_id).cloned() else {
            return;
        };
        if page == PageId::Split60 {
            self.select_split_vault_asset(asset, window, cx);
        } else {
            self.select_edit_vault_asset(asset, window, cx);
        }
    }

    /// Plays the chosen video from `start_secs`, loading it again if something else replaced it.
    pub(crate) fn play_source_at(
        &mut self,
        start_secs: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.previewing_source() {
            if !self.claim_preview(window, cx) {
                return;
            }
        } else {
            let (local, asset_id) = if self.active_page == PageId::Split60 {
                (
                    self.split_ui.local_preview.clone(),
                    self.split_ui.selected_asset_id,
                )
            } else {
                (
                    self.edit_ui.local_preview.clone(),
                    self.edit_ui.selected_asset_id,
                )
            };
            let asset = asset_id.and_then(|id| self.asset_by_id(id)).cloned();
            self.stop_video_player(window, cx);
            if let Some(local) = local {
                self.preview.set_local(local);
            } else if let Some(asset) = asset {
                self.preview.set_asset(asset);
            } else {
                return;
            }
        }
        self.start_live_video_stream(start_secs, window, cx);
    }

    /// Opens Edit Video or 60 Seconds with a library video already chosen.
    pub(crate) fn open_asset_in_editor(
        &mut self,
        asset_id: i64,
        page: PageId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(asset) = self
            .asset_by_id(asset_id)
            .filter(|a| Path::new(&a.file_path).is_file())
            .cloned()
        else {
            self.reload_snapshot();
            self.toast_warning("Media file no longer exists on disk.", window, cx);
            return;
        };
        self.navigate_to(page, window, cx);
        self.pick_library_asset(page, asset.id, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{PickerChip, RECENT_LIMIT, Workbench, filter_library};
    use crate::domain::MediaAsset;

    fn asset(id: i64, vault_id: i64, title: &str, format: &str, secs: f64) -> MediaAsset {
        MediaAsset {
            id,
            vault_id,
            vault_name: "games".into(),
            category_id: None,
            category_name: String::new(),
            category_color: String::new(),
            title: title.into(),
            file_name: format!("{title}.{format}"),
            file_path: format!("{title}.{format}"),
            format: format.into(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: secs,
            width: 1920,
            height: 1080,
            size_bytes: 1,
            thumbnail_path: String::new(),
            compressed: false,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    fn ids(list: &[&MediaAsset]) -> Vec<i64> {
        list.iter().map(|a| a.id).collect()
    }

    #[test]
    fn picker_lists_videos_by_chip_search_and_minimum_length() {
        let assets = [
            asset(1, 1, "zebra_run", "mp4", 30.0),
            asset(2, 2, "boss_fight", "mp4", 90.0),
            asset(3, 1, "lofi_track", "mp3", 200.0),
            asset(4, 1, "alpha_boss", "mp4", 60.0),
        ];
        let list = |chip, query: &str, longer_than| {
            ids(&filter_library(&assets, chip, query, longer_than, None))
        };

        assert_eq!(list(PickerChip::Recent, "", 0.0), [4, 2, 1]);
        assert_eq!(list(PickerChip::All, "", 0.0), [4, 2, 1]);
        assert_eq!(list(PickerChip::Vault(1), "", 0.0), [4, 1]);
        assert_eq!(list(PickerChip::All, " BOSS ", 0.0), [4, 2]);
        // Exactly one minute is not enough to split.
        assert_eq!(list(PickerChip::All, "", 60.0), [2]);
    }

    #[test]
    fn recent_keeps_the_selected_video_and_search_reaches_older_ones() {
        let assets: Vec<MediaAsset> = (1..=RECENT_LIMIT as i64 + 5)
            .map(|id| asset(id, 1, &format!("clip_{id:03}"), "mp4", 90.0))
            .collect();

        let recent = filter_library(&assets, PickerChip::Recent, "", 0.0, Some(1));
        assert_eq!(recent.len(), RECENT_LIMIT + 1);
        assert_eq!(recent[0].id, 1);

        let found = filter_library(&assets, PickerChip::Recent, "clip_002", 0.0, None);
        assert_eq!(ids(&found), [2]);
    }

    #[test]
    fn columns_fit_the_width_and_stack_on_small_windows() {
        let ultrawide = Workbench::fit(2220.0, 900.0, 19.8, 0.22);
        assert!(!ultrawide.stacked);
        assert!(ultrawide.side_w + ultrawide.center_w + ultrawide.panel_w <= 2220.0);
        assert!(ultrawide.center_w > ultrawide.panel_w);

        let smallest = Workbench::fit(820.0, 480.0, 13.0, 0.22);
        assert!(smallest.stacked);
        assert!(smallest.side_w + smallest.center_w <= 820.0);
        assert!(smallest.center_w >= 500.0);

        let laptop = Workbench::fit(1158.0, 650.0, 13.5, 0.22);
        assert!(!laptop.stacked);
        assert!(laptop.center_w >= 500.0);
    }
}
