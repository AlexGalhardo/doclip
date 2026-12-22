use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{CropRect, format_duration, parse_timestamp};
use crate::i18n::{Lang, tr};
use crate::ui::DoClipApp;
use crate::ui::common::{PageId, highlight, labeled_field};
use crate::ui::preview::{LocalPreview, video_frame};
use crate::ui::studio::{
    Choice, PickerState, Workbench, accent_button, dropdown, render_library_picker,
    render_transport, studio_card, studio_columns,
};

/// Active pointer gesture on the visual crop canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CropDragMode {
    /// Drawing a new crop box starting from normalized `(origin_x, origin_y)`.
    Create { origin_x: f32, origin_y: f32 },
    /// Repositioning an existing crop box while preserving its normalized width and height.
    Move {
        offset_x: f32,
        offset_y: f32,
        width: f32,
        height: f32,
    },
}

/// Active pointer gesture on the interactive Trim Range bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrimDragMode {
    /// Adjusting the trim start timestamp via the left handle.
    Start,
    /// Adjusting the trim end timestamp via the right handle.
    End,
    /// Sliding the entire trim window while preserving its selected duration.
    Window {
        anchor_frac: f64,
        orig_start_frac: f64,
        width_frac: f64,
    },
}

/// Smallest normalized side of a crop box.
const MIN_CROP_SIDE: f32 = 0.04;

/// Normalized visual crop box (`0.0..=1.0` relative to displayed preview box) dragged with mouse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualCropBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl VisualCropBox {
    /// Returns `true` when normalized point `(nx, ny)` falls inside this crop box.
    #[must_use]
    pub fn contains(self, nx: f32, ny: f32) -> bool {
        nx >= self.x && nx <= self.x + self.w && ny >= self.y && ny <= self.y + self.h
    }

    /// Too small to become a crop: a press that was never dragged.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.w < MIN_CROP_SIDE || self.h < MIN_CROP_SIDE
    }

    /// Moves this crop box to a new pointer position while preserving `w`/`h` inside `0.0..=1.0`.
    #[must_use]
    pub fn moved_to(self, nx: f32, ny: f32, offset_x: f32, offset_y: f32) -> Self {
        let w = self.w.clamp(0.04, 1.0);
        let h = self.h.clamp(0.04, 1.0);
        let max_x = (1.0 - w).max(0.0);
        let max_y = (1.0 - h).max(0.0);
        Self {
            x: (nx - offset_x).clamp(0.0, max_x),
            y: (ny - offset_y).clamp(0.0, max_y),
            w,
            h,
        }
    }

    #[must_use]
    pub fn to_crop_rect(self, src_w: u32, src_h: u32) -> Option<CropRect> {
        if src_w < 16 || src_h < 16 || self.is_empty() {
            return None;
        }
        let x = ((self.x.clamp(0.0, 0.98) * src_w as f32).round() as u32).min(src_w - 16);
        let y = ((self.y.clamp(0.0, 0.98) * src_h as f32).round() as u32).min(src_h - 16);
        let mut w = (self.w.clamp(0.04, 1.0) * src_w as f32).round() as u32;
        let mut h = (self.h.clamp(0.04, 1.0) * src_h as f32).round() as u32;
        w = w.min(src_w.saturating_sub(x)).max(16);
        h = h.min(src_h.saturating_sub(y)).max(16);
        CropRect::try_new(x, y, w, h, Some(src_w), Some(src_h)).ok()
    }
}

/// Minimum selectable trim window in seconds when dragging trim handles.
const MIN_TRIM_WINDOW_SECS: f64 = 0.5;

/// Computes updated `(start_secs, end_secs)` from a trim-bar pointer fraction (`0.0..=1.0`).
#[must_use]
pub fn apply_trim_drag(
    mode: TrimDragMode,
    frac: f64,
    cur_start: f64,
    cur_end: f64,
    total_dur: f64,
) -> (f64, f64) {
    if total_dur <= 0.1 {
        return (0.0, 0.0);
    }
    let min_gap = MIN_TRIM_WINDOW_SECS.min(total_dur * 0.25).max(0.1);
    let f = frac.clamp(0.0, 1.0);
    match mode {
        TrimDragMode::Start => {
            let max_start = (cur_end - min_gap).max(0.0);
            let next_start = (f * total_dur).clamp(0.0, max_start);
            (next_start, cur_end.clamp(next_start + min_gap, total_dur))
        }
        TrimDragMode::End => {
            let min_end = (cur_start + min_gap).min(total_dur);
            let next_end = (f * total_dur).clamp(min_end, total_dur);
            (cur_start.clamp(0.0, next_end - min_gap), next_end)
        }
        TrimDragMode::Window {
            anchor_frac,
            orig_start_frac,
            width_frac,
        } => {
            let w = width_frac.clamp(min_gap / total_dur, 1.0);
            let max_start_frac = (1.0 - w).max(0.0);
            let next_start_frac = (orig_start_frac + (f - anchor_frac)).clamp(0.0, max_start_frac);
            let next_start = next_start_frac * total_dur;
            let next_end = ((next_start_frac + w) * total_dur).min(total_dur);
            (next_start, next_end)
        }
    }
}

/// Distance in pixels within which a press grabs a crop corner.
const CROP_CORNER_PX: f32 = 12.0;

/// Gesture started by pressing at normalized `(nx, ny)`, and the crop box to show right away.
/// A corner resizes from the opposite one, the inside moves, and anywhere else draws a new box.
#[must_use]
pub fn crop_press(
    current: Option<VisualCropBox>,
    nx: f32,
    ny: f32,
    tolerance_x: f32,
    tolerance_y: f32,
) -> (CropDragMode, VisualCropBox) {
    if let Some(crop) = current {
        let opposite = |at: f32, start: f32, size: f32, tolerance: f32| {
            if (at - start).abs() <= tolerance {
                Some(start + size)
            } else if (at - start - size).abs() <= tolerance {
                Some(start)
            } else {
                None
            }
        };
        if let Some(origin_x) = opposite(nx, crop.x, crop.w, tolerance_x)
            && let Some(origin_y) = opposite(ny, crop.y, crop.h, tolerance_y)
        {
            return (CropDragMode::Create { origin_x, origin_y }, crop);
        }
        if crop.contains(nx, ny) {
            let mode = CropDragMode::Move {
                offset_x: nx - crop.x,
                offset_y: ny - crop.y,
                width: crop.w,
                height: crop.h,
            };
            return (mode, crop);
        }
    }
    let mode = CropDragMode::Create {
        origin_x: nx,
        origin_y: ny,
    };
    let crop = VisualCropBox {
        x: nx,
        y: ny,
        w: 0.02,
        h: 0.02,
    };
    (mode, crop)
}

/// Largest centered box with the `ratio_w:ratio_h` shape inside a `src_w`x`src_h` frame.
#[must_use]
pub fn preset_crop(src_w: u32, src_h: u32, ratio_w: u32, ratio_h: u32) -> VisualCropBox {
    let (sw, sh) = (src_w.max(1) as f32, src_h.max(1) as f32);
    let ratio = ratio_w as f32 / ratio_h as f32;
    let mut w = sw;
    let mut h = w / ratio;
    if h > sh {
        h = sh;
        w = h * ratio;
    }
    let w = (w / sw).clamp(0.05, 1.0);
    let h = (h / sh).clamp(0.05, 1.0);
    VisualCropBox {
        x: ((1.0 - w) * 0.5).clamp(0.0, 0.95),
        y: ((1.0 - h) * 0.5).clamp(0.0, 0.95),
        w,
        h,
    }
}

/// Format chip that describes the current crop box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CropFormat {
    Original,
    Vertical,
    Square,
    Wide,
    Free,
}

impl CropFormat {
    pub const ALL: [Self; 5] = [
        Self::Original,
        Self::Vertical,
        Self::Square,
        Self::Wide,
        Self::Free,
    ];

    #[must_use]
    pub const fn ratio(self) -> Option<(u32, u32)> {
        match self {
            Self::Vertical => Some((9, 16)),
            Self::Square => Some((1, 1)),
            Self::Wide => Some((16, 9)),
            Self::Original | Self::Free => None,
        }
    }

    /// Format of `crop`, matched by size so that a moved preset keeps its chip.
    #[must_use]
    pub fn of(crop: Option<VisualCropBox>, src_w: u32, src_h: u32) -> Self {
        let Some(crop) = crop else {
            return Self::Original;
        };
        [Self::Vertical, Self::Square, Self::Wide]
            .into_iter()
            .find(|format| {
                format.ratio().is_some_and(|(rw, rh)| {
                    let preset = preset_crop(src_w, src_h, rw, rh);
                    (crop.w - preset.w).abs() < 0.005 && (crop.h - preset.h).abs() < 0.005
                })
            })
            .unwrap_or(Self::Free)
    }

    fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Original => tr(lang, "edit.format_original"),
            Self::Vertical => "9:16",
            Self::Square => "1:1",
            Self::Wide => "16:9",
            Self::Free => tr(lang, "edit.format_free"),
        }
    }
}

/// Which destination popover of the export panel is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditDropdown {
    Folder,
    Category,
}

pub struct EditVideoUiState {
    pub selected_asset_id: Option<i64>,
    pub local_file: Option<PathBuf>,
    /// Player info of `local_file`, to load it again after an export replaced it.
    pub local_preview: Option<LocalPreview>,
    pub local_duration: f64,
    pub local_width: u32,
    pub local_height: u32,
    pub picker: PickerState,
    pub open_dropdown: Option<EditDropdown>,
    pub start_input: Entity<InputState>,
    pub end_input: Entity<InputState>,
    pub output_name_input: Entity<InputState>,
    pub target_vault_id: Option<i64>,
    pub target_category_id: Option<i64>,
    /// Visual mouse-drag crop selection (draw or drag-to-move, no numeric X/Y/W/H inputs).
    pub crop_box: Option<VisualCropBox>,
    pub crop_drag: Option<CropDragMode>,
    pub crop_canvas_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Interactive Trim Range track bounds and active drag handle.
    pub trim_track_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub trim_drag: Option<TrimDragMode>,
    pub busy: bool,
}

impl EditVideoUiState {
    pub fn new(lang: Lang, window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let start_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("00:00");
            s.set_value("00:00", window, cx);
            s
        });
        let end_input = cx.new(|cx| InputState::new(window, cx).placeholder("00:30"));
        let output_name_input = cx.new(|cx| InputState::new(window, cx).placeholder("edited_clip"));

        Self {
            selected_asset_id: None,
            local_file: None,
            local_preview: None,
            local_duration: 0.0,
            local_width: 0,
            local_height: 0,
            picker: PickerState::new(lang, window, cx),
            open_dropdown: None,
            start_input,
            end_input,
            output_name_input,
            target_vault_id: None,
            target_category_id: None,
            crop_box: None,
            crop_drag: None,
            crop_canvas_bounds: Rc::new(Cell::new(Bounds::default())),
            trim_track_bounds: Rc::new(Cell::new(Bounds::default())),
            trim_drag: None,
            busy: false,
        }
    }
}

/// Height of the filmstrip inside the timeline card.
const TIMELINE_TRACK_H: f32 = 64.0;

/// Trim window of the inputs, clamped to the video.
fn trim_window(app: &DoClipApp, total: f64, cx: &App) -> (f64, f64) {
    let start = parse_timestamp(&app.edit_ui.start_input.read(cx).value())
        .unwrap_or(0.0)
        .clamp(0.0, total);
    let end = parse_timestamp(&app.edit_ui.end_input.read(cx).value())
        .unwrap_or(total)
        .clamp(start, total);
    (start, end)
}

pub fn render_edit_video_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let bench = Workbench::of(app, 0.22);
    let picker = render_library_picker(app, PageId::EditVideo, bench, cx);
    let player = render_crop_stage(app, bench, cx);
    let timeline = render_timeline(app, cx);
    let export = render_export_panel(app, bench, cx);

    studio_columns(
        bench,
        picker,
        v_flex().gap_4().child(player).child(timeline),
        export,
    )
}

/// The player with the draggable crop box over the video.
fn render_crop_stage(app: &DoClipApp, bench: Workbench, cx: &mut Context<DoClipApp>) -> Div {
    let lang = app.lang;
    let accent = highlight(app.accent, true).color;
    let has_source = app.studio_source().is_some();
    let showing_source = app.previewing_source();
    let (src_w, src_h) = if showing_source {
        (app.edit_ui.local_width, app.edit_ui.local_height)
    } else {
        app.preview.active_dimensions()
    };

    let stage_h = bench.stage_height(TIMELINE_TRACK_H + bench.rem * 6.0);
    let ratio = if src_w > 0 && src_h > 0 {
        src_w as f32 / src_h as f32
    } else {
        16.0 / 9.0
    };
    let canvas_w = (bench.center_w - 24.0).min(stage_h * ratio).max(140.0);
    let canvas_h = canvas_w / ratio;

    let crop = app.edit_ui.crop_box.filter(|_| showing_source);
    let resolved = crop.and_then(|b| b.to_crop_rect(src_w, src_h));
    let is_moving = matches!(app.edit_ui.crop_drag, Some(CropDragMode::Move { .. }));

    let bounds_paint = Rc::clone(&app.edit_ui.crop_canvas_bounds);
    let bounds_down = Rc::clone(&app.edit_ui.crop_canvas_bounds);
    let bounds_move = Rc::clone(&app.edit_ui.crop_canvas_bounds);

    let surface = div()
        .id("visual-crop-surface")
        .relative()
        .w(px(canvas_w))
        .h(px(canvas_h))
        .overflow_hidden()
        .cursor_crosshair()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                if !this.previewing_source() {
                    return;
                }
                let b = bounds_down.get();
                let bw = f32::from(b.size.width);
                let bh = f32::from(b.size.height);
                if bw > 1.0 && bh > 1.0 {
                    let nx = (f32::from(ev.position.x - b.left()) / bw).clamp(0.0, 1.0);
                    let ny = (f32::from(ev.position.y - b.top()) / bh).clamp(0.0, 1.0);
                    let (mode, shown) = crop_press(
                        this.edit_ui.crop_box,
                        nx,
                        ny,
                        CROP_CORNER_PX / bw,
                        CROP_CORNER_PX / bh,
                    );
                    this.edit_ui.crop_drag = Some(mode);
                    this.edit_ui.crop_box = Some(shown);
                    cx.notify();
                }
            }),
        )
        .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
            let Some(drag) = this.edit_ui.crop_drag else {
                return;
            };
            if !ev.dragging() {
                this.edit_ui.crop_drag = None;
                return;
            }
            let b = bounds_move.get();
            let bw = f32::from(b.size.width);
            let bh = f32::from(b.size.height);
            if bw > 1.0 && bh > 1.0 {
                let cx_n = (f32::from(ev.position.x - b.left()) / bw).clamp(0.0, 1.0);
                let cy_n = (f32::from(ev.position.y - b.top()) / bh).clamp(0.0, 1.0);
                match drag {
                    CropDragMode::Create { origin_x, origin_y } => {
                        let x = origin_x.min(cx_n);
                        let y = origin_y.min(cy_n);
                        let w = (cx_n - origin_x).abs().max(0.04);
                        let h = (cy_n - origin_y).abs().max(0.04);
                        this.edit_ui.crop_box = Some(VisualCropBox { x, y, w, h });
                    }
                    CropDragMode::Move {
                        offset_x,
                        offset_y,
                        width,
                        height,
                    } => {
                        let moved = VisualCropBox {
                            x: 0.0,
                            y: 0.0,
                            w: width,
                            h: height,
                        }
                        .moved_to(cx_n, cy_n, offset_x, offset_y);
                        this.edit_ui.crop_box = Some(moved);
                    }
                }
                cx.notify();
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.edit_ui.crop_drag = None;
                // A click without dragging draws nothing worth exporting.
                if this.edit_ui.crop_box.is_some_and(VisualCropBox::is_empty) {
                    this.edit_ui.crop_box = None;
                }
                cx.notify();
            }),
        )
        .child(
            canvas(
                move |bounds, _, _| {
                    bounds_paint.set(bounds);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
        .child(video_frame(&app.preview, lang))
        .when_some(crop, |el, cb| {
            let dim = hsla(0.0, 0.0, 0.0, 0.6);
            let left = cb.x * canvas_w;
            let top = cb.y * canvas_h;
            let width = (cb.w * canvas_w).max(10.0);
            let height = (cb.h * canvas_h).max(10.0);
            let shade = move |x: f32, y: f32, w: f32, h: f32| {
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w.max(0.0)))
                    .h(px(h.max(0.0)))
                    .bg(dim)
            };
            let handle = move |x: f32, y: f32| {
                div()
                    .absolute()
                    .left(px(x - 6.0))
                    .top(px(y - 6.0))
                    .size(px(12.))
                    .rounded_sm()
                    .bg(accent)
            };
            let format = CropFormat::of(Some(cb), src_w, src_h).label(lang);
            let badge = resolved.map_or_else(
                || format.to_string(),
                |r| format!("{format} · {}×{}", r.width, r.height),
            );
            el.child(shade(0.0, 0.0, canvas_w, top))
                .child(shade(0.0, top + height, canvas_w, canvas_h - top - height))
                .child(shade(0.0, top, left, height))
                .child(shade(left + width, top, canvas_w - left - width, height))
                .child(
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px(width))
                        .h(px(height))
                        .border_2()
                        .border_color(accent)
                        .when(is_moving, |d| d.cursor_grabbing())
                        .when(!is_moving, |d| d.cursor_grab())
                        .p_1()
                        .child(
                            div()
                                .text_xs()
                                .font_bold()
                                .text_color(gpui_kit::white())
                                .child(badge),
                        ),
                )
                .child(handle(left, top))
                .child(handle(left + width, top))
                .child(handle(left, top + height))
                .child(handle(left + width, top + height))
        });

    let replaced_by = (has_source && !showing_source)
        .then(|| app.preview.asset.as_ref().map(|a| a.file_name.clone()))
        .flatten();

    v_flex()
        .w_full()
        .rounded_md()
        .overflow_hidden()
        .bg(gpui_kit::black())
        .when_some(replaced_by, |stage, name| {
            stage.child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_1p5()
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(gpui_kit::white())
                            .child(tr(lang, "edit.saved").replace("{name}", &name)),
                    )
                    .child(
                        Button::new("edit-back-to-source")
                            .small()
                            .label(tr(lang, "edit.back_to_source"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.play_source_at(0.0, window, cx);
                            })),
                    ),
            )
        })
        .child(
            div()
                .w_full()
                .h(px(stage_h + 16.0))
                .flex()
                .items_center()
                .justify_center()
                .child(if has_source {
                    surface.into_any_element()
                } else {
                    div()
                        .px_4()
                        .text_sm()
                        .text_color(gpui_kit::white())
                        .child(tr(lang, "edit.pick_hint"))
                        .into_any_element()
                }),
        )
        .child(render_transport(app, cx))
}

/// Filmstrip with the draggable trim window.
fn render_timeline(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let accent = highlight(app.accent, app.dark).color;
    let accent_ink = highlight(app.accent, app.dark).foreground;
    let source = app.studio_source();
    let total = source.as_ref().map_or(0.0, |(_, duration)| *duration);
    let (start_s, end_s) = trim_window(app, total, cx);
    let (left, width) = if total > 0.1 {
        let l = (start_s / total).clamp(0.0, 0.98) as f32;
        let r = (end_s / total).clamp(f64::from(l) + 0.02, 1.0) as f32;
        (l, (r - l).max(0.02))
    } else {
        (0.0, 1.0)
    };
    let playhead = (total > 0.1 && app.previewing_source())
        .then(|| (app.preview.current_secs / total).clamp(0.0, 1.0) as f32);
    let cells = app
        .filmstrip
        .cells(source.as_ref().map(|(path, _)| path.as_path()));

    let bounds_paint = Rc::clone(&app.edit_ui.trim_track_bounds);
    let bounds_down = Rc::clone(&app.edit_ui.trim_track_bounds);
    let bounds_move = Rc::clone(&app.edit_ui.trim_track_bounds);
    let dim = hsla(0.0, 0.0, 0.0, 0.72);
    let handle = move || {
        div()
            .w(px(12.))
            .h_full()
            .flex_shrink_0()
            .bg(accent)
            .cursor_col_resize()
            .flex()
            .items_center()
            .justify_center()
            .child(div().w(px(2.)).h(px(18.)).rounded_full().bg(accent_ink))
    };

    let track = div()
        .id("interactive-trim-range-track")
        .relative()
        .w_full()
        .h(px(TIMELINE_TRACK_H))
        .overflow_hidden()
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                let dur = this.edit_ui.local_duration;
                if dur <= 0.1 {
                    return;
                }
                let b = bounds_down.get();
                let bw = f32::from(b.size.width);
                if bw <= 1.0 {
                    return;
                }
                let frac = f64::from((f32::from(ev.position.x - b.left()) / bw).clamp(0.0, 1.0));
                let (cur_s, cur_e) = this.edit_trim_window(cx).unwrap_or((0.0, dur));
                let s_frac = (cur_s / dur).clamp(0.0, 1.0);
                let e_frac = (cur_e / dur).clamp(0.0, 1.0);
                let handle_tol = f64::from((16.0 / bw).clamp(0.025, 0.075));

                let mode = if (frac - s_frac).abs() <= handle_tol {
                    TrimDragMode::Start
                } else if (frac - e_frac).abs() <= handle_tol {
                    TrimDragMode::End
                } else if frac > s_frac && frac < e_frac {
                    TrimDragMode::Window {
                        anchor_frac: frac,
                        orig_start_frac: s_frac,
                        width_frac: e_frac - s_frac,
                    }
                } else if frac < s_frac {
                    TrimDragMode::Start
                } else {
                    TrimDragMode::End
                };
                this.edit_ui.trim_drag = Some(mode);
                let (ns, ne) = apply_trim_drag(mode, frac, cur_s, cur_e, dur);
                this.set_edit_trim_range(ns, ne, window, cx);
            }),
        )
        .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, window, cx| {
            let Some(mode) = this.edit_ui.trim_drag else {
                return;
            };
            let dur = this.edit_ui.local_duration;
            if dur <= 0.1 {
                this.edit_ui.trim_drag = None;
                return;
            }
            if !ev.dragging() {
                if let Some(finished) = this.edit_ui.trim_drag.take() {
                    this.sync_live_preview_after_trim(finished, window, cx);
                }
                return;
            }
            let b = bounds_move.get();
            let bw = f32::from(b.size.width);
            if bw <= 1.0 {
                return;
            }
            let frac = f64::from((f32::from(ev.position.x - b.left()) / bw).clamp(0.0, 1.0));
            let (cur_s, cur_e) = this.edit_trim_window(cx).unwrap_or((0.0, dur));
            let (ns, ne) = apply_trim_drag(mode, frac, cur_s, cur_e, dur);
            this.set_edit_trim_range(ns, ne, window, cx);
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                if let Some(mode) = this.edit_ui.trim_drag.take() {
                    this.sync_live_preview_after_trim(mode, window, cx);
                }
            }),
        )
        .child(
            canvas(
                move |bounds, _, _| {
                    bounds_paint.set(bounds);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
        .child(cells.absolute().inset_0())
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .w(relative(left))
                .bg(dim),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative((left + width).min(1.0)))
                .right_0()
                .bg(dim),
        )
        .child(
            h_flex()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(left))
                .w(relative(width))
                .justify_between()
                .rounded_sm()
                .border_2()
                .border_color(accent)
                .cursor_grab()
                .child(handle())
                .child(handle()),
        )
        .when_some(playhead, |el, at| {
            el.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(relative(at))
                    .w(px(2.))
                    .bg(Hsla::from(rgb(0xef4444))),
            )
        });

    // Below this width the two handle labels would overlap, so they become one.
    let narrow = width < 0.18;
    let time_label = |text: String| {
        div()
            .absolute()
            .top_0()
            .text_xs()
            .font_bold()
            .text_color(accent)
            .child(text)
    };
    let labels = div()
        .relative()
        .w_full()
        .h(rems(1.2))
        .when(total > 0.1 && narrow, |row| {
            row.child(
                time_label(format!(
                    "{} – {}",
                    format_duration(start_s),
                    format_duration(end_s)
                ))
                .left(relative(left.min(0.75))),
            )
        })
        .when(total > 0.1 && !narrow, |row| {
            row.child(time_label(format_duration(start_s)).left(relative(left)))
                .child(
                    time_label(format_duration(end_s))
                        .right(relative((1.0 - left - width).max(0.0))),
                )
        });

    studio_card(app, cx)
        .w_full()
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap_2()
                .child(div().text_sm().font_bold().child(tr(lang, "edit.timeline")))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(tr(lang, "edit.drag_hint")),
                ),
        )
        .child(track)
        .child(labels)
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .text_xs()
                .text_color(muted)
                .child("00:00")
                .child(format_duration(total)),
        )
}

fn render_export_panel(app: &DoClipApp, bench: Workbench, cx: &mut Context<DoClipApp>) -> Div {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let accent = highlight(app.accent, app.dark);
    let snap = &app.snapshot;
    let total = app.studio_source().map_or(0.0, |(_, duration)| duration);
    let (start_s, end_s) = trim_window(app, total, cx);
    let (src_w, src_h) = (app.edit_ui.local_width, app.edit_ui.local_height);
    let format = CropFormat::of(app.edit_ui.crop_box, src_w, src_h);
    let filter_graph = app
        .edit_ui
        .crop_box
        .and_then(|b| b.to_crop_rect(src_w, src_h))
        .map(|r| r.ffmpeg_filter());
    let playing_selection = app.preview.playing && app.previewing_source();
    let busy = app.edit_ui.busy;

    let format_chips = CropFormat::ALL
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let id = ("edit-format", index);
            let button = if value == format {
                accent_button(id, accent, cx)
            } else {
                Button::new(id).outline()
            };
            button
                .small()
                .label(value.label(lang))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.choose_edit_format(value, window, cx);
                }))
        })
        .collect::<Vec<_>>();

    let folders = snap
        .vaults
        .iter()
        .map(|v| Choice {
            id: v.id,
            label: format!("{} / video", v.name),
        })
        .collect();
    let folder = dropdown(
        "edit-folder",
        folders,
        app.edit_ui
            .target_vault_id
            .or_else(|| snap.vaults.first().map(|v| v.id)),
        app.edit_ui.open_dropdown == Some(EditDropdown::Folder),
        |app, open| app.edit_ui.open_dropdown = open.then_some(EditDropdown::Folder),
        |app, id| app.edit_ui.target_vault_id = Some(id),
        cx,
    );
    let categories = snap
        .categories
        .iter()
        .map(|c| Choice {
            id: c.id,
            label: c.name.clone(),
        })
        .collect();
    let category = dropdown(
        "edit-category",
        categories,
        app.edit_ui
            .target_category_id
            .or_else(|| snap.categories.first().map(|c| c.id)),
        app.edit_ui.open_dropdown == Some(EditDropdown::Category),
        |app, open| app.edit_ui.open_dropdown = open.then_some(EditDropdown::Category),
        |app, id| app.edit_ui.target_category_id = Some(id),
        cx,
    );

    studio_card(app, cx)
        .p_4()
        .gap_3()
        .when(!bench.stacked, |panel| panel.min_h(px(bench.height)))
        .child(
            div()
                .text_base()
                .font_bold()
                .child(tr(lang, "edit.export_title")),
        )
        .child(labeled_field(
            tr(lang, "edit.format"),
            h_flex().flex_wrap().gap_1p5().children(format_chips),
            muted,
        ))
        .when_some(filter_graph, |panel, graph| {
            panel.child(div().text_xs().text_color(muted).child(graph))
        })
        .child(
            h_flex()
                .gap_2()
                .child(
                    labeled_field(
                        tr(lang, "edit.start"),
                        Input::new(&app.edit_ui.start_input),
                        muted,
                    )
                    .flex_1(),
                )
                .child(
                    labeled_field(
                        tr(lang, "edit.end"),
                        Input::new(&app.edit_ui.end_input),
                        muted,
                    )
                    .flex_1(),
                ),
        )
        .child(
            div()
                .p_3()
                .rounded_md()
                .bg(accent.soft)
                .text_sm()
                .font_bold()
                .text_color(accent.color)
                .child(
                    tr(lang, "edit.cut_duration")
                        .replace("{t}", &format_duration((end_s - start_s).max(0.0))),
                ),
        )
        .child(labeled_field(
            tr(lang, "edit.name"),
            Input::new(&app.edit_ui.output_name_input),
            muted,
        ))
        .child(labeled_field(tr(lang, "edit.folder"), folder, muted))
        .child(labeled_field(tr(lang, "edit.category"), category, muted))
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(tr(lang, "edit.original_kept")),
        )
        .when(busy, |panel| {
            panel.child(
                h_flex()
                    .gap_2p5()
                    .items_center()
                    .child(Spinner::new().small())
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .child(tr(lang, "proc.editing")),
                    ),
            )
        })
        .child(div().flex_1())
        .child(
            Button::new("btn-preview-trim-window")
                .outline()
                .w_full()
                .disabled(total <= 0.1)
                .label(if playing_selection {
                    tr(lang, "edit.pause_preview")
                } else {
                    tr(lang, "edit.preview_cut")
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.preview.playing && this.previewing_source() {
                        this.toggle_video_play_pause(window, cx);
                    } else {
                        this.play_source_at(start_s, window, cx);
                    }
                })),
        )
        .child(
            accent_button("btn-apply-edit", accent, cx)
                .w_full()
                .h(px(44.))
                .disabled(busy)
                .loading(busy)
                .label(if busy {
                    tr(lang, "proc.editing")
                } else {
                    tr(lang, "edit.export_title")
                })
                .on_click(cx.listener(|this, _, window, cx| {
                    this.start_edit_video(window, cx);
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::{
        CropDragMode, CropFormat, TrimDragMode, VisualCropBox, apply_trim_drag, crop_press,
        preset_crop,
    };

    #[test]
    fn format_chip_follows_the_crop_size_even_after_moving_it() {
        assert_eq!(CropFormat::of(None, 1920, 1080), CropFormat::Original);
        let vertical = preset_crop(1920, 1080, 9, 16);
        let moved = vertical.moved_to(0.9, 0.5, 0.0, 0.0);
        assert_eq!(
            CropFormat::of(Some(moved), 1920, 1080),
            CropFormat::Vertical
        );
        let square = preset_crop(1920, 1080, 1, 1);
        assert_eq!(CropFormat::of(Some(square), 1920, 1080), CropFormat::Square);
        let free = VisualCropBox { w: 0.5, ..vertical };
        assert_eq!(CropFormat::of(Some(free), 1920, 1080), CropFormat::Free);
    }

    #[test]
    fn pressing_a_corner_resizes_the_inside_moves_and_outside_redraws() {
        let crop = VisualCropBox {
            x: 0.25,
            y: 0.25,
            w: 0.5,
            h: 0.5,
        };
        let press = |nx, ny| crop_press(Some(crop), nx, ny, 0.02, 0.02);

        let (corner, shown) = press(0.75, 0.25);
        assert_eq!(
            corner,
            CropDragMode::Create {
                origin_x: 0.25,
                origin_y: 0.75
            }
        );
        assert_eq!(shown, crop);
        assert!(matches!(press(0.5, 0.5).0, CropDragMode::Move { .. }));
        let (outside, fresh) = press(0.05, 0.9);
        assert_eq!(
            outside,
            CropDragMode::Create {
                origin_x: 0.05,
                origin_y: 0.9
            }
        );
        assert_ne!(fresh, crop);
        assert!(fresh.is_empty() && !crop.is_empty());
    }

    #[test]
    fn visual_crop_box_moves_preserving_dimensions_within_bounds() {
        let box_9_16 = VisualCropBox {
            x: 0.3,
            y: 0.1,
            w: 0.35,
            h: 0.8,
        };
        assert!(box_9_16.contains(0.45, 0.5));
        assert!(!box_9_16.contains(0.1, 0.5));

        // Dragging toward bottom-right clamps cleanly so box stays inside 0.0..=1.0
        let moved = box_9_16.moved_to(0.95, 0.95, 0.1, 0.1);
        assert!((moved.w - 0.35).abs() < 1e-6);
        assert!((moved.h - 0.8).abs() < 1e-6);
        assert!((moved.x - 0.65).abs() < 1e-6);
        assert!((moved.y - 0.20).abs() < 1e-6);

        // Dragging past top-left clamps to (0.0, 0.0)
        let moved_tl = box_9_16.moved_to(0.02, 0.02, 0.2, 0.2);
        assert_eq!(moved_tl.x, 0.0);
        assert_eq!(moved_tl.y, 0.0);
        assert!((moved_tl.w - 0.35).abs() < 1e-6);
        assert!((moved_tl.h - 0.8).abs() < 1e-6);
    }

    #[test]
    fn trim_drag_adjusts_handles_and_slides_window_within_duration() {
        let (s, e) = apply_trim_drag(TrimDragMode::Start, 0.25, 0.0, 60.0, 60.0);
        assert!((s - 15.0).abs() < 1e-6);
        assert!((e - 60.0).abs() < 1e-6);

        let (s2, e2) = apply_trim_drag(TrimDragMode::End, 0.75, s, e, 60.0);
        assert!((s2 - 15.0).abs() < 1e-6);
        assert!((e2 - 45.0).abs() < 1e-6);

        // Sliding window preserves 30s width and clamps at video end
        let (ws, we) = apply_trim_drag(
            TrimDragMode::Window {
                anchor_frac: 0.5,
                orig_start_frac: 0.25,
                width_frac: 0.5,
            },
            0.95,
            15.0,
            45.0,
            60.0,
        );
        assert!((ws - 30.0).abs() < 1e-6);
        assert!((we - 60.0).abs() < 1e-6);
    }
}
