//! The Learn screen: video, audio and subtitle formats explained to anyone. Every text, table and
//! size comes from `shared/learn.rs`; this module only draws them.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::domain::ViewLayout;
use crate::learn::{
    self, Audio, Bar, Basics, Choose, Kind, Note, SubtitleKind, Subtitles, Tutorial, Video,
    VideoFormat,
};
use crate::ui::DoClipApp;
use crate::ui::assets::{LEARN_COPIES, LEARN_FRAMES};
use crate::ui::common::PageId;
use crate::ui::components::{ButtonKind, Look, Tone};

/// The tabs of the screen, in the order of `learn::Content::tabs`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LearnTab {
    #[default]
    Basics,
    Video,
    Audio,
    Choose,
    Subtitles,
    Tutorial,
}

impl LearnTab {
    const ALL: [Self; 6] = [
        Self::Basics,
        Self::Video,
        Self::Audio,
        Self::Choose,
        Self::Subtitles,
        Self::Tutorial,
    ];
}

// Lengths are in design units.

/// Room kept on the right for the scrollbar, which is drawn over the content.
const SCROLLBAR_GUTTER: f32 = 14.0;
const PANEL_PAD: f32 = 24.0;
/// What a panel takes from its width: the padding and the border on both sides.
const PANEL_FRAME: f32 = PANEL_PAD * 2.0 + 2.0;
/// Column of notes beside the drawing of the box, and the narrowest panel that holds both.
const BOX_NOTES_W: f32 = 420.0;
const BOX_BESIDE_FROM: f32 = 860.0;
/// Content this wide shows the four video formats in one row.
const FOUR_CARDS_FROM: f32 = 1400.0;
/// Label of a track in the drawing of the box.
const TRACK_LABEL_W: f32 = 100.0;
/// Widest picture of a track.
const TRACK_PICTURE_W: f32 = 170.0;
/// Heights of the drawing of a sound, as fractions.
const WAVE: [f32; 20] = [
    0.3, 0.5, 0.8, 0.55, 0.35, 0.65, 1.0, 0.7, 0.4, 0.25, 0.6, 0.9, 0.75, 0.45, 0.3, 0.5, 0.85,
    0.6, 0.35, 0.55,
];

/// When two panels of a tab go side by side, and how they share the width.
#[derive(Debug, Clone, Copy)]
struct Split {
    from: f32,
    left_share: f32,
}

const BASICS_SPLIT: Split = Split {
    from: 1500.0,
    left_share: 0.59,
};
const CHART_SPLIT: Split = Split {
    from: 1400.0,
    left_share: 0.59,
};
const AUDIO_SPLIT: Split = Split {
    from: 1500.0,
    left_share: 0.62,
};
const CHOOSE_SPLIT: Split = Split {
    from: 1600.0,
    left_share: 0.55,
};
const GUIDE_SPLIT: Split = Split {
    from: 1400.0,
    left_share: 0.58,
};

impl Split {
    /// Widths of the left and right panels, or `None` when they are stacked.
    fn widths(self, width: f32, gap: f32) -> Option<(f32, f32)> {
        (width >= self.from).then(|| {
            let left = ((width - gap) * self.left_share).floor();
            (left, width - gap - left)
        })
    }
}

/// The width the content of the screen has.
fn content_width(view: ViewLayout) -> f32 {
    (view.width - view.side - view.pad * 2.0 - SCROLLBAR_GUTTER).max(0.0)
}

/// What every tab needs to lay itself out.
#[derive(Debug, Clone, Copy)]
struct Page {
    look: Look,
    width: f32,
    gap: f32,
}

impl Page {
    /// Two panels side by side or stacked. `left` and `right` get the width each one has.
    fn panes(
        self,
        split: Split,
        left: impl FnOnce(f32) -> Div,
        right: impl FnOnce(f32) -> Div,
    ) -> Div {
        let gap = self.look.px(self.gap);
        match split.widths(self.width, self.gap) {
            Some((left_w, right_w)) => h_flex()
                .w_full()
                .flex_shrink_0()
                .items_stretch()
                .gap(gap)
                .child(left(left_w).w(self.look.px(left_w)).flex_shrink_0())
                .child(right(right_w).flex_1().min_w_0()),
            None => v_flex()
                .w_full()
                .flex_shrink_0()
                .gap(gap)
                .child(left(self.width))
                .child(right(self.width)),
        }
    }
}

/// The Lucide icon behind a name written in the content.
fn lucide(name: &str) -> Option<LucideIcon> {
    Some(match name {
        "package" => LucideIcon::Package,
        "minimize-2" => LucideIcon::Minimize2,
        "monitor" => LucideIcon::Monitor,
        "audio-lines" => LucideIcon::AudioLines,
        "film" => LucideIcon::Film,
        "message-circle" => LucideIcon::MessageCircle,
        "headphones" => LucideIcon::Headphones,
        "hard-drive" => LucideIcon::HardDrive,
        "captions" => LucideIcon::Captions,
        "scissors" => LucideIcon::Scissors,
        "globe" => LucideIcon::Globe,
        "archive" => LucideIcon::Archive,
        "file-text" => LucideIcon::FileText,
        "image" => LucideIcon::Image,
        "user" => LucideIcon::User,
        "bot" => LucideIcon::Bot,
        "link" => LucideIcon::Link,
        "download" => LucideIcon::Download,
        "refresh-cw" => LucideIcon::RefreshCw,
        "upload" => LucideIcon::Upload,
        _ => return None,
    })
}

fn icon(look: Look, icon: LucideIcon, size: f32, color: Hsla) -> Icon {
    Icon::new(icon).size(look.px(size)).text_color(color)
}

fn note_icon(look: Look, note: Note) -> Icon {
    let found = lucide(note.icon).unwrap_or(LucideIcon::Info);
    icon(look, found, 22.0, look.ui.accent)
}

fn panel(look: Look) -> Div {
    look.panel()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .p(look.px(PANEL_PAD))
        .gap(look.px(14.0))
}

/// A bordered box inside a panel.
fn inset(look: Look) -> Div {
    div()
        .rounded(look.px(8.0))
        .border_1()
        .border_color(look.ui.line)
        .bg(look.ui.bg)
        .p(look.px(14.0))
}

fn heading(look: Look, title: &'static str) -> Div {
    look.text(text::SECTION, look.ui.text, title).font_bold()
}

fn subheading(look: Look, title: &'static str) -> Div {
    look.text(text::BODY, look.ui.text, title).font_bold()
}

fn paragraph(look: Look, content: &'static str) -> Div {
    look.text(text::BODY, look.ui.muted, content)
}

/// A tag that is only as wide as its words.
fn tag(look: Look, tone: Tone, label: &'static str) -> Div {
    h_flex().flex_shrink_0().child(look.tag(tone, label))
}

fn quality_tone(lossless: bool) -> Tone {
    if lossless { Tone::Done } else { Tone::Info }
}

/// `cells` in rows of `columns`, the cells of a row equally wide and tall.
fn grid(gap: Pixels, columns: usize, cells: impl IntoIterator<Item = Div>) -> Div {
    let mut cells = cells.into_iter().peekable();
    let mut rows = v_flex().w_full().flex_shrink_0().gap(gap);
    while cells.peek().is_some() {
        let row = cells
            .by_ref()
            .take(columns)
            .map(|cell| cell.flex_1().min_w_0());
        rows = rows.child(h_flex().w_full().items_stretch().gap(gap).children(row));
    }
    rows
}

/// A note in a box: its icon, title and body, with an optional tag.
fn note_card(look: Look, note: Note, mark: Option<Div>) -> Div {
    inset(look)
        .flex()
        .flex_row()
        .items_start()
        .gap(look.px(12.0))
        .child(note_icon(look, note))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(look.px(4.0))
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .justify_between()
                        .gap(look.px(8.0))
                        .child(subheading(look, note.title))
                        .children(mark),
                )
                .child(look.text(text::SUPPORT, look.ui.muted, note.body)),
        )
}

/// A message on a status background, with its icon and title.
fn callout(
    look: Look,
    mark: LucideIcon,
    (color, background): (Hsla, Hsla),
    title: &'static str,
    body: &'static str,
) -> Div {
    h_flex()
        .w_full()
        .flex_shrink_0()
        .items_start()
        .gap(look.px(14.0))
        .p(look.px(18.0))
        .rounded(look.px(8.0))
        .bg(background)
        .child(icon(look, mark, 22.0, color))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(look.px(6.0))
                .child(look.text(text::BODY, color, title).font_bold())
                .child(look.text(text::SUPPORT, look.ui.text, body)),
        )
}

/// A tip in its own panel.
fn tip(look: Look, content: &'static str) -> Div {
    look.panel()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .items_start()
        .gap(look.px(14.0))
        .p(look.px(18.0))
        .child(icon(look, LucideIcon::Lightbulb, 22.0, look.ui.warn))
        .child(
            look.text(text::SUPPORT, look.ui.text, content)
                .flex_1()
                .min_w_0(),
        )
}

/// Bars of one scale in a single color, the value written at the end of each.
fn chart(
    look: Look,
    title: &'static str,
    note: &'static str,
    bars: &[Bar],
    width: f32,
    label_w: f32,
) -> Div {
    const VALUE_W: f32 = 80.0;
    const GAP: f32 = 10.0;
    let top = bars.iter().map(|bar| bar.mb).max().unwrap_or(1).max(1);
    let room = (width - PANEL_FRAME - label_w - VALUE_W - GAP * 2.0).max(0.0);
    panel(look)
        .child(heading(look, title))
        .child(look.text(text::SUPPORT, look.ui.muted, note))
        .children(bars.iter().map(|bar| {
            let length = (room * bar.mb as f32 / top as f32).max(8.0);
            h_flex()
                .w_full()
                .h(look.px(34.0))
                .gap(look.px(GAP))
                .child(
                    look.text(text::SUPPORT, look.ui.muted, bar.label)
                        .w(look.px(label_w))
                        .flex_shrink_0(),
                )
                .child(
                    div()
                        .w(look.px(length))
                        .h(look.px(18.0))
                        .flex_shrink_0()
                        .rounded(look.px(4.0))
                        .bg(look.ui.accent),
                )
                .child(
                    look.text(text::SUPPORT, look.ui.text, bar.shown)
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .font_semibold(),
                )
        }))
}

fn picture(look: Look, path: &'static str, width: f32) -> impl IntoElement {
    img(path)
        .w(look.px(width))
        .h(look.px(width * 9.0 / 16.0))
        .flex_shrink_0()
        .rounded(look.px(4.0))
        .object_fit(ObjectFit::Cover)
}

/// One track of the drawing of the box.
fn track(look: Look, name: &'static str, content: impl IntoElement) -> Div {
    h_flex()
        .w_full()
        .gap(look.px(12.0))
        .p(look.px(12.0))
        .rounded(look.px(6.0))
        .bg(look.ui.card)
        .child(
            look.text(text::SUPPORT, look.ui.muted, name)
                .w(look.px(TRACK_LABEL_W))
                .flex_shrink_0()
                .font_semibold(),
        )
        .child(div().flex_1().min_w_0().overflow_hidden().child(content))
}

/// The drawing of a file as a box that holds pictures, sound and subtitles.
fn media_box(look: Look, basics: &Basics, width: f32) -> Div {
    // The border of the box, its padding, the padding of a track and the label of the track.
    let room = (width - 4.0 - 24.0 - 24.0 - TRACK_LABEL_W - 12.0).max(0.0);
    let frame_w = ((room - 16.0) / 3.0).clamp(0.0, TRACK_PICTURE_W).floor();
    let pictures = h_flex()
        .gap(look.px(8.0))
        .children(LEARN_FRAMES.map(|path| picture(look, path, frame_w)));
    let wave = h_flex().h(look.px(56.0)).gap(look.px(6.0)).children(
        WAVE.iter()
            .cycle()
            .take((room / 11.0) as usize)
            .map(|&level| {
                div()
                    .w(look.px(5.0))
                    .h(look.px(56.0 * level))
                    .flex_shrink_0()
                    .rounded(look.px(2.5))
                    .bg(look.ui.accent)
            }),
    );
    let subtitle = look
        .text(text::SUPPORT, look.ui.text, basics.subtitle_sample)
        .p(look.px(12.0))
        .rounded(look.px(4.0))
        .bg(look.ui.raised);

    v_flex()
        .w_full()
        .gap(look.px(8.0))
        .p(look.px(12.0))
        .rounded(look.px(10.0))
        .border_2()
        .border_color(look.ui.accent)
        .bg(look.ui.bg)
        .child(
            h_flex()
                .gap(look.px(10.0))
                .p(look.px(8.0))
                .child(icon(look, LucideIcon::Package, 24.0, look.ui.accent))
                .child(subheading(look, basics.file_name).truncate()),
        )
        .child(track(look, basics.track_picture, pictures))
        .child(track(look, basics.track_sound, wave))
        .child(track(look, basics.track_subtitle, subtitle))
}

fn box_panel(page: Page, basics: &Basics, width: f32) -> Div {
    let look = page.look;
    let inner = width - PANEL_FRAME;
    let beside = inner >= BOX_BESIDE_FROM;
    let box_w = if beside {
        inner - BOX_NOTES_W - page.gap
    } else {
        inner
    };
    let notes = v_flex()
        .gap(look.px(12.0))
        .children(basics.notes.iter().map(|&note| note_card(look, note, None)));
    let drawing = media_box(look, basics, box_w);
    let explained = if beside {
        h_flex()
            .w_full()
            .items_start()
            .gap(look.px(page.gap))
            .child(drawing.w(look.px(box_w)).flex_shrink_0())
            .child(notes.flex_1().min_w_0())
    } else {
        v_flex()
            .w_full()
            .gap(look.px(12.0))
            .child(drawing)
            .child(notes)
    };

    panel(look)
        .child(heading(look, basics.heading))
        .child(paragraph(look, basics.intro))
        .child(explained)
        .child(subheading(look, basics.examples_heading))
        .child(grid(
            look.px(page.gap),
            2,
            basics
                .examples
                .iter()
                .map(|&example| note_card(look, example, None)),
        ))
}

fn loss_kind(look: Look, kind: Kind, (color, background): (Hsla, Hsla)) -> Div {
    v_flex()
        .gap(look.px(8.0))
        .p(look.px(16.0))
        .rounded(look.px(8.0))
        .bg(background)
        .child(look.text(text::BODY, color, kind.title).font_bold())
        .child(look.text(text::SUPPORT, look.ui.text, kind.formats))
        .child(look.text(text::LABEL, look.ui.muted, kind.note))
}

fn loss_panel(page: Page, basics: &Basics, width: f32) -> Div {
    const BETWEEN: f32 = 12.0;
    let look = page.look;
    let ui = look.ui;
    let copy_w = ((width - PANEL_FRAME - BETWEEN * 3.0) / 4.0)
        .max(0.0)
        .floor();
    let copies = h_flex()
        .w_full()
        .items_start()
        .gap(look.px(BETWEEN))
        .children(LEARN_COPIES.iter().zip(basics.copies).map(|(&path, name)| {
            v_flex()
                .items_center()
                .gap(look.px(6.0))
                .child(picture(look, path, copy_w))
                .child(look.text(text::LABEL, ui.muted, name))
        }));

    panel(look)
        .child(heading(look, basics.loss_heading))
        .child(paragraph(look, basics.loss_intro))
        .child(subheading(look, basics.copies_heading))
        .child(copies)
        .child(look.text(text::LABEL, ui.dim, basics.copies_note))
        .child(grid(
            look.px(BETWEEN),
            2,
            [
                loss_kind(look, basics.lossy, (ui.info, ui.info_soft)),
                loss_kind(look, basics.lossless, (ui.ok, ui.ok_soft)),
            ],
        ))
        .child(callout(
            look,
            LucideIcon::TriangleAlert,
            (ui.warn, ui.warn_soft),
            basics.warning_title,
            basics.warning_body,
        ))
}

fn basics_tab(page: Page, basics: &Basics) -> Div {
    let look = page.look;
    v_flex()
        .w_full()
        .gap(look.px(page.gap))
        .child(page.panes(
            BASICS_SPLIT,
            |width| box_panel(page, basics, width),
            |width| loss_panel(page, basics, width),
        ))
        .child(look.text(text::LABEL, look.ui.dim, basics.credit))
}

fn video_card(look: Look, video: &Video, format: &VideoFormat) -> Div {
    let ui = look.ui;
    let ext_color = if format.recommended {
        ui.accent
    } else {
        ui.text
    };
    panel(look)
        .when(format.recommended, |card| {
            card.border_2().border_color(ui.accent)
        })
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(look.px(8.0))
                .child(
                    look.text(text::TITLE, ext_color, format!(".{}", format.ext))
                        .font_bold(),
                )
                .when(format.recommended, |row| {
                    row.child(tag(look, Tone::Done, video.recommended))
                }),
        )
        .child(subheading(look, format.headline))
        .child(look.text(text::SUPPORT, ui.muted, format.body))
        .child(
            look.text(text::LABEL, ui.muted, video.use_for)
                .font_semibold(),
        )
        .children(format.uses.map(|wanted| {
            h_flex()
                .w_full()
                .items_start()
                .gap(look.px(10.0))
                .child(icon(look, LucideIcon::Check, 20.0, ui.accent))
                .child(look.text(text::SUPPORT, ui.text, wanted).flex_1())
        }))
        // Keeps the two blocks below on one line across the cards.
        .child(div().flex_grow(1.0))
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap(look.px(10.0))
                .pt(look.px(14.0))
                .border_t_1()
                .border_color(ui.line)
                .child(icon(look, LucideIcon::TriangleAlert, 20.0, ui.warn))
                .child(look.text(text::SUPPORT, ui.muted, format.caution).flex_1()),
        )
        .child(
            inset(look)
                .flex()
                .flex_row()
                .items_center()
                .gap(look.px(12.0))
                .child(icon(look, LucideIcon::MonitorSmartphone, 22.0, ui.muted))
                .child(
                    look.text(text::SUPPORT, ui.text, format.opens)
                        .flex_1()
                        .font_semibold(),
                ),
        )
}

fn video_tab(page: Page, video: &Video) -> Div {
    let look = page.look;
    let ui = look.ui;
    let columns = if page.width >= FOUR_CARDS_FROM { 4 } else { 2 };
    let cards = video
        .formats
        .iter()
        .map(|format| video_card(look, video, format));

    v_flex()
        .w_full()
        .gap(look.px(page.gap))
        .child(grid(look.px(page.gap), columns, cards))
        .child(page.panes(
            CHART_SPLIT,
            |width| {
                chart(
                    look,
                    video.chart_title,
                    video.chart_note,
                    &video.sizes,
                    width,
                    150.0,
                )
            },
            |_| {
                v_flex()
                    .gap(look.px(page.gap))
                    .child(callout(
                        look,
                        LucideIcon::Scissors,
                        (ui.info, ui.info_soft),
                        video.cut_title,
                        video.cut_body,
                    ))
                    .child(tip(look, video.rename_tip))
            },
        ))
}

/// Widths of the first and last columns of the audio table.
const AUDIO_EXT_W: f32 = 90.0;
const QUALITY_W: f32 = 130.0;

fn column_title(look: Look, title: &'static str) -> Div {
    look.text(text::LABEL, look.ui.dim, title).font_semibold()
}

fn audio_table(look: Look, audio: &Audio) -> Div {
    let ui = look.ui;
    let [ext, what, when, quality] = audio.columns;
    let line = || h_flex().w_full().gap(look.px(16.0));

    panel(look)
        .gap_0()
        .child(
            line()
                .pb(look.px(10.0))
                .child(column_title(look, ext).w(look.px(AUDIO_EXT_W)))
                .child(column_title(look, what).flex_1())
                .child(column_title(look, when).flex_1())
                .child(column_title(look, quality).w(look.px(QUALITY_W))),
        )
        .children(audio.formats.iter().map(|format| {
            let name = if format.lossless {
                audio.lossless
            } else {
                audio.lossy
            };
            line()
                // Grows from its content: a basis of zero could collapse it in a stacked panel.
                .flex_grow(1.0)
                .py(look.px(12.0))
                .border_t_1()
                .border_color(ui.line)
                .child(
                    inset(look)
                        .w(look.px(AUDIO_EXT_W))
                        .flex_shrink_0()
                        .flex()
                        .justify_center()
                        .child(
                            look.text(text::BODY, ui.text, format!(".{}", format.ext))
                                .font_bold(),
                        ),
                )
                .child(look.text(text::SUPPORT, ui.text, format.what).flex_1())
                .child(look.text(text::SUPPORT, ui.muted, format.when).flex_1())
                .child(tag(look, quality_tone(format.lossless), name).w(look.px(QUALITY_W)))
        }))
}

fn audio_tab(page: Page, audio: &Audio) -> Div {
    let look = page.look;
    let ui = look.ui;
    v_flex().w_full().child(page.panes(
        AUDIO_SPLIT,
        |_| audio_table(look, audio),
        |width| {
            v_flex()
                .gap(look.px(page.gap))
                .child(chart(
                    look,
                    audio.chart_title,
                    audio.chart_note,
                    &audio.sizes,
                    width,
                    60.0,
                ))
                .child(callout(
                    look,
                    LucideIcon::TriangleAlert,
                    (ui.warn, ui.warn_soft),
                    audio.warning_title,
                    audio.warning_body,
                ))
                .child(tip(look, audio.tip))
        },
    ))
}

/// The one primary button of a tab: it opens the Download screen.
fn download_button(
    look: Look,
    id: &'static str,
    label: &'static str,
    cx: &mut Context<DoClipApp>,
) -> impl IntoElement {
    look.button(id, ButtonKind::Primary, Some(LucideIcon::Download), label)
        .w_full()
        .flex_shrink_0()
        .on_click(cx.listener(|this, _, window, cx| {
            this.navigate_to(PageId::Download, window, cx);
        }))
}

fn wishes_panel(look: Look, choose: &Choose, cx: &mut Context<DoClipApp>) -> Div {
    let ui = look.ui;
    panel(look)
        .gap(look.px(10.0))
        .child(heading(look, choose.heading))
        .children(choose.wishes.iter().map(|wish| {
            let mark = lucide(wish.icon).unwrap_or(LucideIcon::Info);
            inset(look)
                .flex()
                .flex_row()
                .items_center()
                .gap(look.px(14.0))
                .child(icon(look, mark, 26.0, ui.accent))
                .child(
                    look.text(text::BODY, ui.text, wish.text)
                        .flex_1()
                        .font_semibold(),
                )
                .child(icon(look, LucideIcon::ArrowRight, 22.0, ui.dim))
                .child(
                    div()
                        .w(look.px(90.0))
                        .py(look.px(8.0))
                        .flex()
                        .flex_shrink_0()
                        .justify_center()
                        .rounded(look.px(22.0))
                        .border_1()
                        .border_color(ui.accent)
                        .bg(ui.soft)
                        .child(look.text(text::BODY, ui.accent, wish.format).font_bold()),
                )
                .child(
                    look.text(text::SUPPORT, ui.muted, wish.reason)
                        .w(look.px(200.0))
                        .flex_shrink_0(),
                )
        }))
        .child(download_button(
            look,
            "learn-choose-download",
            choose.button,
            cx,
        ))
}

fn comparison_panel(look: Look, choose: &Choose) -> Div {
    const EXT_W: f32 = 80.0;
    const SIZE_W: f32 = 140.0;
    let ui = look.ui;
    let [ext, opens, size, quality] = choose.columns;
    let line = || h_flex().w_full().gap(look.px(14.0));

    panel(look)
        .gap_0()
        .child(heading(look, choose.table_title).pb(look.px(14.0)))
        .child(
            line()
                .pb(look.px(10.0))
                .child(column_title(look, ext).w(look.px(EXT_W)))
                .child(column_title(look, opens).flex_1())
                .child(column_title(look, size).w(look.px(SIZE_W)))
                .child(column_title(look, quality).w(look.px(QUALITY_W))),
        )
        .children(choose.rows.iter().map(|row| {
            line()
                // Grows from its content: a basis of zero could collapse it in a stacked panel.
                .flex_grow(1.0)
                .py(look.px(10.0))
                .border_t_1()
                .border_color(ui.line)
                .child(
                    look.text(text::BODY, ui.text, format!(".{}", row.ext))
                        .w(look.px(EXT_W))
                        .flex_shrink_0()
                        .font_bold(),
                )
                .child(look.text(text::SUPPORT, ui.text, row.opens).flex_1())
                .child(
                    look.text(text::SUPPORT, ui.muted, row.size)
                        .w(look.px(SIZE_W))
                        .flex_shrink_0(),
                )
                .child(tag(look, quality_tone(row.lossless), row.quality).w(look.px(QUALITY_W)))
        }))
}

fn choose_tab(page: Page, choose: &Choose, cx: &mut Context<DoClipApp>) -> Div {
    let look = page.look;
    v_flex().w_full().child(page.panes(
        CHOOSE_SPLIT,
        |_| wishes_panel(look, choose, cx),
        |_| comparison_panel(look, choose),
    ))
}

fn subtitle_card(look: Look, subtitles: &Subtitles, kind: &SubtitleKind) -> Div {
    let ui = look.ui;
    inset(look)
        .flex()
        .flex_col()
        .gap(look.px(8.0))
        .when(kind.recommended, |card| {
            card.border_2().border_color(ui.accent)
        })
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(look.px(8.0))
                .child(
                    look.text(text::SECTION, ui.text, format!(".{}", kind.ext))
                        .font_bold(),
                )
                .when(kind.recommended, |row| {
                    row.child(tag(look, Tone::Done, subtitles.recommended))
                }),
        )
        .child(look.text(text::LABEL, ui.muted, kind.name).font_semibold())
        .child(look.text(text::SUPPORT, ui.text, kind.what))
        .child(look.text(text::SUPPORT, ui.muted, kind.when))
}

fn subtitle_formats_panel(page: Page, subtitles: &Subtitles) -> Div {
    let look = page.look;
    let ui = look.ui;
    let sample = inset(look)
        .flex()
        .flex_col()
        .gap(look.px(8.0))
        .child(
            look.text(text::LABEL, ui.muted, subtitles.sample_title)
                .font_semibold(),
        )
        .child(
            look.text(text::SUPPORT, ui.text, subtitles.sample.join("\n"))
                .font_family("Consolas"),
        );

    panel(look)
        .child(heading(look, subtitles.heading))
        .child(paragraph(look, subtitles.intro))
        .child(sample)
        .child(subheading(look, subtitles.formats_heading))
        .child(grid(
            look.px(12.0),
            2,
            subtitles
                .formats
                .iter()
                .map(|kind| subtitle_card(look, subtitles, kind)),
        ))
}

fn subtitle_ways_panel(look: Look, subtitles: &Subtitles) -> Div {
    panel(look)
        .child(heading(look, subtitles.ways_heading))
        .children(subtitles.ways.iter().enumerate().map(|(index, &way)| {
            // DoClip saves the first way: a separate file.
            let mark = (index == 0).then(|| tag(look, Tone::Done, subtitles.doclip_saves));
            note_card(look, way, mark)
        }))
        .child(subheading(look, subtitles.origins_heading))
        .children(
            subtitles
                .origins
                .iter()
                .map(|&origin| note_card(look, origin, None)),
        )
}

fn subtitles_tab(page: Page, subtitles: &Subtitles) -> Div {
    v_flex().w_full().child(page.panes(
        GUIDE_SPLIT,
        |_| subtitle_formats_panel(page, subtitles),
        |_| subtitle_ways_panel(page.look, subtitles),
    ))
}

fn step(look: Look, number: usize, note: Note) -> Div {
    let ui = look.ui;
    h_flex()
        .w_full()
        .items_start()
        .gap(look.px(14.0))
        .child(
            div()
                .size(look.px(36.0))
                .flex_shrink_0()
                .rounded_full()
                .bg(ui.accent)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    look.text(text::BODY, ui.on_accent, number.to_string())
                        .font_bold(),
                ),
        )
        .child(note_card(look, note, None).flex_1().min_w_0())
}

fn steps_panel(look: Look, tutorial: &Tutorial, cx: &mut Context<DoClipApp>) -> Div {
    panel(look)
        .child(heading(look, tutorial.heading))
        .children(
            tutorial
                .steps
                .iter()
                .enumerate()
                .map(|(index, &note)| step(look, index + 1, note)),
        )
        .child(download_button(
            look,
            "learn-tutorial-download",
            tutorial.button,
            cx,
        ))
}

fn watch_panel(look: Look, tutorial: &Tutorial) -> Div {
    let ui = look.ui;
    panel(look)
        .child(heading(look, tutorial.watch_heading))
        .children(
            tutorial
                .watch
                .iter()
                .map(|&note| note_card(look, note, None)),
        )
        .child(callout(
            look,
            LucideIcon::TriangleAlert,
            (ui.warn, ui.warn_soft),
            tutorial.limit_title,
            tutorial.limit_body,
        ))
}

fn tutorial_tab(page: Page, tutorial: &Tutorial, cx: &mut Context<DoClipApp>) -> Div {
    let look = page.look;
    v_flex().w_full().child(page.panes(
        GUIDE_SPLIT,
        |_| steps_panel(look, tutorial, cx),
        |_| watch_panel(look, tutorial),
    ))
}

/// The subtitle of the page is the one of the open tab.
pub(crate) fn learn_subtitle(app: &DoClipApp) -> &'static str {
    learn::content(app.lang).tabs[app.learn_tab as usize].subtitle
}

/// The tabs, which go beside the title of the page.
pub(crate) fn render_learn_tabs(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let labels = learn::content(app.lang)
        .tabs
        .map(|tab| SharedString::from(tab.label));
    let view = cx.entity();
    app.look().segmented(
        "learn-tab",
        &labels,
        app.learn_tab as usize,
        move |index, _, cx| {
            view.update(cx, |this, cx| {
                this.learn_tab = LearnTab::ALL[index];
                cx.notify();
            });
        },
    )
}

pub(crate) fn render_learn_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let view = app.view();
    let content = learn::content(app.lang);
    let page = Page {
        look,
        width: content_width(view),
        gap: view.pad,
    };
    let body = match app.learn_tab {
        LearnTab::Basics => basics_tab(page, &content.basics),
        LearnTab::Video => video_tab(page, &content.video),
        LearnTab::Audio => audio_tab(page, &content.audio),
        LearnTab::Choose => choose_tab(page, &content.choose, cx),
        LearnTab::Subtitles => subtitles_tab(page, &content.subtitles),
        LearnTab::Tutorial => tutorial_tab(page, &content.tutorial, cx),
    };

    div().size_full().min_h_0().child(
        v_flex()
            .size_full()
            .overflow_y_scrollbar()
            // One scroll position per tab, so a tab opens at its top.
            .id(("learn-scroll", app.learn_tab as usize))
            .pr(look.px(SCROLLBAR_GUTTER))
            .child(body.flex_shrink_0())
            .child(app.mini_room()),
    )
}

#[cfg(test)]
mod tests {
    // Not `super::*`, which would pull in GPUI's `test` attribute.
    use super::{
        AUDIO_SPLIT, BASICS_SPLIT, CHART_SPLIT, CHOOSE_SPLIT, GUIDE_SPLIT, LearnTab, content_width,
        lucide,
    };
    use crate::domain::{DisplayProfile, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH};
    use crate::i18n::Lang;
    use crate::learn;

    #[test]
    fn the_tabs_follow_the_order_of_the_content() {
        let ids = learn::content(Lang::En).tabs.map(|tab| tab.id.to_string());
        assert_eq!(
            LearnTab::ALL.map(|tab| format!("{tab:?}").to_lowercase()),
            ids
        );
    }

    #[test]
    fn every_icon_of_the_content_has_a_drawing() {
        for &lang in Lang::all() {
            let content = learn::content(lang);
            let notes = content
                .basics
                .notes
                .iter()
                .chain(&content.basics.examples)
                .chain(&content.subtitles.ways)
                .chain(&content.subtitles.origins)
                .chain(&content.tutorial.steps)
                .chain(&content.tutorial.watch)
                .map(|note| note.icon);
            let wishes = content.choose.wishes.iter().map(|wish| wish.icon);
            for name in notes.chain(wishes) {
                assert!(lucide(name).is_some(), "no icon for {name}");
            }
        }
    }

    #[test]
    fn panels_stay_readable_on_any_window_and_zoom() {
        let windows = [
            (MIN_WINDOW_WIDTH as u32, MIN_WINDOW_HEIGHT as u32),
            (1280, 720),
            (1366, 768),
            (1600, 900),
            (1920, 1080),
            (2560, 1080),
            (3440, 1440),
        ];
        for (width, height) in windows {
            let profile = DisplayProfile::for_window(width, height, width, height);
            for zoom in [80, 100, 120] {
                let view = profile.view(zoom, false);
                let room = content_width(view);
                let case = format!("{width}x{height} @{zoom}%: {room}");
                assert!(room >= 800.0, "{case}");
                for split in [
                    BASICS_SPLIT,
                    CHART_SPLIT,
                    AUDIO_SPLIT,
                    CHOOSE_SPLIT,
                    GUIDE_SPLIT,
                ] {
                    if let Some((left, right)) = split.widths(room, view.pad) {
                        assert!(left >= 700.0 && right >= 500.0, "{case}: {left} {right}");
                        assert!((left + view.pad + right - room).abs() < 0.5, "{case}");
                    }
                }
            }
        }
    }
}
