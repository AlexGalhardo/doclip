//! Pieces shared by the Edit Video, 60 Seconds, Download and History screens: the library picker,
//! the source strip, the controls under the video and the timeline filmstrip.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::input::InputState;
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::domain::{MediaAsset, SPLIT_CHUNK_SECS, format_duration};
use crate::i18n::{Lang, tr};
use crate::media::{self, FILMSTRIP_FRAMES};
use crate::services::backend::{open_in_native_player, reveal_in_explorer};
use crate::ui::DoClipApp;
use crate::ui::common::{Highlight, PageId, category_title, highlight, size_label};
use crate::ui::components::{ButtonKind, Look};
use crate::ui::player_controls::control_chip;
use crate::ui::preview::speed_label;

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
    /// Shown although a video is already chosen, to choose another one.
    pub open: bool,
}

impl PickerState {
    pub fn new(lang: Lang, window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(tr(lang, "picker.search")));
        Self {
            search_input,
            chip: PickerChip::default(),
            open: false,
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

/// Reports the size of the box it fills, so that what is drawn over the video can be placed on it.
pub(crate) fn measured(slot: Rc<Cell<Size<Pixels>>>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            if slot.get() != bounds.size {
                slot.set(bounds.size);
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// The room beside the sidebar, inside the padding of the page.
pub(crate) fn page_width(app: &DoClipApp) -> Pixels {
    let view = app.view();
    px(((view.width - view.side - 2.0 * view.pad) * view.unit).max(0.0))
}

/// The panel on the right of a screen, where its form is.
pub(crate) fn aside_width(app: &DoClipApp) -> Pixels {
    app.look().px(app.view().aside.clamp(300.0, 420.0))
}

/// A 16:9 poster with an optional badge, such as the duration.
pub(crate) fn poster(
    look: Look,
    path: Option<PathBuf>,
    width: Pixels,
    badge: Option<String>,
) -> Div {
    div()
        .relative()
        .w(width)
        .h(width * (9.0 / 16.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(look.px(6.0))
        .overflow_hidden()
        .bg(look.ui.raised)
        .map(|tile| match path {
            Some(path) => tile.child(img(path).size_full().object_fit(ObjectFit::Cover)),
            None => tile.child(
                Icon::new(LucideIcon::Film)
                    .size(look.px(22.0))
                    .text_color(look.ui.dim),
            ),
        })
        .when_some(badge, |tile, badge| {
            tile.child(
                div()
                    .absolute()
                    .right(look.px(4.0))
                    .bottom(look.px(4.0))
                    .px(look.px(5.0))
                    .rounded(look.px(3.0))
                    .bg(hsla(0.0, 0.0, 0.0, 0.82))
                    .text_size(look.font(text::LABEL))
                    .text_color(gpui_kit::white())
                    .child(badge),
            )
        })
}

pub(crate) fn asset_poster(asset: &MediaAsset) -> Option<PathBuf> {
    (!asset.thumbnail_path.is_empty()).then(|| PathBuf::from(&asset.thumbnail_path))
}

/// "vault · 01:30 · 1080p · 212 MB".
pub(crate) fn asset_meta(asset: &MediaAsset, lang: Lang) -> String {
    let short_side = asset.width.min(asset.height);
    let mut parts = vec![
        asset.vault_name.clone(),
        format_duration(asset.duration_secs),
    ];
    if short_side > 0 {
        parts.push(format!("{short_side}p"));
    }
    parts.push(size_label(asset.size_bytes, lang));
    parts.join(" · ")
}

fn select_field(
    look: Look,
    id: &'static str,
    name: &'static str,
    current: Option<i64>,
    options: Vec<(i64, SharedString)>,
    pick: fn(&mut DoClipApp, i64),
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let view = cx.entity();
    let value = options
        .iter()
        .find(|(option, _)| Some(*option) == current)
        .map_or_else(|| SharedString::from("—"), |(_, label)| label.clone());
    look.select(id, name, value)
        .w_full()
        .dropdown_menu(move |menu, _, _| {
            options.iter().fold(
                menu.scrollable(true).max_h(look.px(360.0)),
                |menu, (option, label)| {
                    let option = *option;
                    menu.item(look.choice_item(
                        label.clone(),
                        Some(option) == current,
                        &view,
                        move |this: &mut DoClipApp, _, cx| {
                            pick(this, option);
                            cx.notify();
                        },
                    ))
                },
            )
        })
        .into_any_element()
}

/// The playlist a new file goes to.
pub(crate) fn playlist_select(
    app: &DoClipApp,
    id: &'static str,
    current: Option<i64>,
    pick: fn(&mut DoClipApp, i64),
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let options = app
        .snapshot
        .vaults
        .iter()
        .map(|v| (v.id, v.name.clone().into()))
        .collect();
    let name = tr(app.lang, "ui.form.playlist");
    select_field(app.look(), id, name, current, options, pick, cx)
}

/// The category of a new file.
pub(crate) fn category_select(
    app: &DoClipApp,
    id: &'static str,
    current: Option<i64>,
    pick: fn(&mut DoClipApp, i64),
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let options = app
        .snapshot
        .categories
        .iter()
        .map(|c| (c.id, category_title(&c.name).into()))
        .collect();
    let name = tr(app.lang, "ui.form.category");
    select_field(app.look(), id, name, current, options, pick, cx)
}

/// The video chosen in Edit or 60 Seconds, with its actions and the way to another one.
pub(crate) fn render_source_strip(
    app: &DoClipApp,
    page: PageId,
    extra: Option<String>,
    actions: Vec<Button>,
    cx: &mut Context<DoClipApp>,
) -> Div {
    let look = app.look();
    let lang = app.lang;
    let split = page == PageId::Split60;
    let (local, selected) = if split {
        (
            app.split_ui.local_preview.as_ref(),
            app.split_ui.selected_asset_id,
        )
    } else {
        (
            app.edit_ui.local_preview.as_ref(),
            app.edit_ui.selected_asset_id,
        )
    };
    let asset = selected
        .filter(|_| local.is_none())
        .and_then(|id| app.asset_by_id(id));
    let (cover, title, mut meta) = match (local, asset) {
        (Some(file), _) => (
            file.frame.clone(),
            file.title.clone(),
            format!(
                "{} · {} · {}×{}",
                tr(lang, "ui.picker.local"),
                format_duration(file.duration),
                file.width,
                file.height
            ),
        ),
        (None, Some(asset)) => (
            asset_poster(asset),
            asset.title.clone(),
            asset_meta(asset, lang),
        ),
        (None, None) => (None, String::new(), String::new()),
    };
    if let Some(extra) = extra {
        meta = format!("{meta} · {extra}");
    }

    let source = app.studio_source().map(|(path, _)| path);
    let asset_id = asset.map(|a| a.id);
    let view = cx.entity();
    let more = source.map(|path| {
        look.icon_button(
            "studio-more",
            tr(lang, "ui.studio.actions"),
            LucideIcon::Ellipsis,
        )
        .dropdown_menu_with_anchor(Anchor::TopRight, move |mut menu, _, _| {
            if let Some(id) = asset_id {
                menu = menu.item(look.menu_item(
                    tr(lang, "ui.clip.save_mp3"),
                    LucideIcon::Music,
                    &view,
                    move |this: &mut DoClipApp, window, cx| {
                        this.extract_preview_audio_mp3(id, window, cx);
                    },
                ));
            }
            let folder = path.clone();
            let external = path.clone();
            menu.item(look.menu_item(
                tr(lang, "ui.clip.open_folder"),
                LucideIcon::FolderOpen,
                &view,
                move |this: &mut DoClipApp, window, cx| {
                    if let Err(err) = reveal_in_explorer(&folder) {
                        this.toast_error(err, window, cx);
                    }
                },
            ))
            .item(look.menu_item(
                tr(lang, "ui.player.external"),
                LucideIcon::ExternalLink,
                &view,
                move |this: &mut DoClipApp, window, cx| {
                    if let Err(err) = open_in_native_player(&external) {
                        this.toast_error(err, window, cx);
                    }
                },
            ))
        })
    });

    look.panel().child(
        h_flex()
            .w_full()
            .gap(look.px(14.0))
            .p(look.px(10.0))
            .child(poster(look, cover, look.px(96.0), None))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        look.text(text::BODY, look.ui.text, title)
                            .font_semibold()
                            .truncate(),
                    )
                    .child(look.text(text::SUPPORT, look.ui.muted, meta).truncate()),
            )
            .children(actions)
            .children(more)
            .child(
                look.button(
                    "studio-change",
                    ButtonKind::Secondary,
                    Some(LucideIcon::Film),
                    tr(lang, "ui.studio.change"),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.picker_mut(page).open = true;
                    cx.notify();
                })),
            ),
    )
}

/// The first step of Edit and 60 Seconds: a large grid of the videos that can be used.
pub(crate) fn render_picker(app: &DoClipApp, page: PageId, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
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
    let can_close = app.studio_source().is_some();

    let chips = std::iter::once((PickerChip::Recent, tr(lang, "ui.picker.recent").to_string()))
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
            look.chip(SharedString::from(id), label, value == chip)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.picker_mut(page).chip = value;
                    cx.notify();
                }))
        })
        .collect::<Vec<_>>();

    let gap = f32::from(look.px(16.0));
    let room = f32::from(page_width(app));
    let columns = ((room + gap) / (f32::from(look.px(240.0)) + gap))
        .floor()
        .max(1.0);
    let card_w = px(((room - gap * (columns - 1.0)) / columns).floor() - 1.0);
    let pad = look.px(6.0);
    let poster_w = card_w - pad * 2.0 - px(2.0);

    let cards = list
        .into_iter()
        .take(PICKER_MAX_ROWS)
        .map(|asset| {
            let id = asset.id;
            let active = local.is_none() && selected == Some(id);
            let ui = look.ui;
            v_flex()
                .id(("pick-asset", id.unsigned_abs()))
                .w(card_w)
                .flex_shrink_0()
                .gap(look.px(6.0))
                .p(pad)
                .rounded(look.px(8.0))
                .border_1()
                .border_color(if active {
                    ui.accent
                } else {
                    gpui_kit::transparent_black()
                })
                .when(active, |card| card.bg(ui.soft))
                .hover(move |s| s.bg(if active { ui.soft } else { ui.raised }))
                .focus_visible(move |s| s.border_color(ui.accent))
                .tab_index(0)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.pick_library_asset(page, id, window, cx);
                }))
                .child(poster(
                    look,
                    asset_poster(asset),
                    poster_w,
                    Some(format_duration(asset.duration_secs)),
                ))
                .child(
                    look.text(text::BODY, ui.text, asset.title.clone())
                        .font_semibold()
                        .truncate(),
                )
                .child(
                    look.text(text::SUPPORT, ui.muted, asset_meta(asset, lang))
                        .truncate(),
                )
        })
        .collect::<Vec<_>>();
    let empty = cards.is_empty();

    v_flex()
        .size_full()
        .gap(look.px(16.0))
        .child(
            h_flex()
                .w_full()
                .gap(look.px(12.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(look.input(&picker.search_input, Some(LucideIcon::Search))),
                )
                .child(
                    look.button(
                        "pick-upload",
                        ButtonKind::Secondary,
                        Some(LucideIcon::Upload),
                        tr(lang, "ui.send_file"),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if page == PageId::Split60 {
                            this.pick_split60_local_video(window, cx);
                        } else {
                            this.pick_edit_local_video(window, cx);
                        }
                    })),
                )
                .when(can_close, |row| {
                    row.child(
                        look.icon_button("pick-close", tr(lang, "btn.close"), LucideIcon::X)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.picker_mut(page).open = false;
                                cx.notify();
                            })),
                    )
                }),
        )
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap(look.px(8.0))
                .children(chips),
        )
        .when(only_long, |panel| {
            panel.child(look.text(
                text::SUPPORT,
                look.ui.muted,
                tr(lang, "ui.picker.only_long"),
            ))
        })
        .child(
            v_flex()
                .w_full()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .items_start()
                        .gap(look.px(16.0))
                        .children(cards),
                )
                .when(hidden > 0, |grid| {
                    grid.child(look.text(
                        text::SUPPORT,
                        look.ui.muted,
                        tr(lang, "picker.more").replace("{n}", &hidden.to_string()),
                    ))
                })
                .when(empty, |grid| {
                    grid.child(look.text(text::BODY, look.ui.muted, tr(lang, "ui.picker.empty")))
                }),
        )
}

/// The controls under the video of Edit and 60 Seconds.
pub(crate) fn render_controls(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let preview = &app.preview;
    // The fullscreen view owns the sliders while it is open.
    if preview.active_path().is_none() || app.video_fullscreen.is_some() {
        return div();
    }
    let lang = app.lang;
    let white = gpui_kit::white();
    let accent = highlight(app.accent, true).color;
    let time = format!(
        "{} / {}",
        format_duration(preview.position_secs()),
        format_duration(preview.active_duration()),
    );
    let (play_icon, play_name) = if preview.playing {
        (LucideIcon::Pause, "btn.pause")
    } else {
        (LucideIcon::Play, "btn.play")
    };
    let name = tr(lang, play_name);
    let speed = tr(lang, "ui.player.speed");
    let fullscreen = tr(lang, "player.fullscreen");

    v_flex()
        .w_full()
        .flex_shrink_0()
        .px(look.px(12.0))
        .py(look.px(8.0))
        .gap(look.px(6.0))
        .child(app.player_sliders.seek_bar(accent, lang))
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .gap(look.px(8.0))
                .child(
                    h_flex()
                        .min_w_0()
                        .gap(look.px(6.0))
                        .child(
                            control_chip("studio-play-pause", white)
                                .child(Icon::new(play_icon))
                                .tooltip(move |window, cx| Tooltip::new(name).build(window, cx))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.toggle_video_play_pause(window, cx);
                                })),
                        )
                        .child(app.player_sliders.volume_parts(
                            preview,
                            lang,
                            white,
                            accent,
                            Some(look.px(90.0)),
                            true,
                            cx,
                        ))
                        .child(look.text(text::LABEL, white, time).whitespace_nowrap()),
                )
                .child(
                    h_flex()
                        .gap(look.px(6.0))
                        .child(
                            control_chip("studio-speed", white)
                                .child(speed_label(preview.speed))
                                .tooltip(move |window, cx| Tooltip::new(speed).build(window, cx))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.cycle_video_speed(window, cx);
                                })),
                        )
                        .child(
                            control_chip("studio-fullscreen", white)
                                .child(Icon::new(LucideIcon::Maximize))
                                .tooltip(move |window, cx| {
                                    Tooltip::new(fullscreen).build(window, cx)
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.enter_video_fullscreen(window, cx);
                                })),
                        ),
                ),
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
        self.picker_mut(page).open = false;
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
            self.toast_warning(tr(self.lang, "ui.msg.file_gone"), window, cx);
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
