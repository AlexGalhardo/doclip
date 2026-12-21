use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{CropRect, format_bytes, format_duration, parse_timestamp};
use crate::i18n::tr;
use crate::ui::DoClipApp;
use crate::ui::common::labeled_field;
use crate::ui::preview::render_preview_panel;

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
        if src_w < 16 || src_h < 16 || self.w < 0.04 || self.h < 0.04 {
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

pub struct EditVideoUiState {
    pub selected_asset_id: Option<i64>,
    pub local_file: Option<PathBuf>,
    pub local_duration: f64,
    pub local_width: u32,
    pub local_height: u32,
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
    pub fn new(window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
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
            local_duration: 0.0,
            local_width: 0,
            local_height: 0,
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

pub fn render_edit_video_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let border = cx.theme().border;
    let bg_secondary = cx.theme().secondary;
    let bg_primary = cx.theme().background;
    let fg = cx.theme().foreground;
    let muted = cx.theme().muted_foreground;
    let lang = app.lang;
    let snap = &app.snapshot;

    let mp4_assets: Vec<_> = snap
        .assets
        .iter()
        .filter(|a| a.format.eq_ignore_ascii_case("mp4"))
        .cloned()
        .collect();
    let selected_vault = app
        .edit_ui
        .target_vault_id
        .or_else(|| snap.vaults.first().map(|v| v.id));
    let selected_cat = app
        .edit_ui
        .target_category_id
        .or_else(|| snap.categories.first().map(|c| c.id));

    let (source_title, source_meta, total_dur) = if let Some(local) = &app.edit_ui.local_file {
        (
            local
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("video.mp4")
                .to_string(),
            format!(
                "Local file · {} · {}×{}",
                format_duration(app.edit_ui.local_duration),
                app.edit_ui.local_width,
                app.edit_ui.local_height
            ),
            app.edit_ui.local_duration,
        )
    } else if let Some(aid) = app.edit_ui.selected_asset_id
        && let Some(a) = mp4_assets.iter().find(|x| x.id == aid)
    {
        (
            a.file_name.clone(),
            format!(
                "{} · {} · {}×{} · {}",
                a.vault_name,
                format_duration(a.duration_secs),
                a.width,
                a.height,
                format_bytes(a.size_bytes)
            ),
            a.duration_secs,
        )
    } else {
        (
            "No clip selected".to_string(),
            "Choose a Vault clip or upload a local MP4 video.".to_string(),
            0.0,
        )
    };

    // Visual crop preview dimensions respecting source aspect ratio and active monitor tier
    let dp = app.display_profile;
    let (canvas_w, canvas_h) = if app.edit_ui.local_width > 0 && app.edit_ui.local_height > 0 {
        let (max_w, max_h) = if dp.is_compact() {
            (480.0_f32, 270.0_f32)
        } else {
            (600.0_f32, 350.0_f32)
        };
        let ratio = (app.edit_ui.local_width as f32) / (app.edit_ui.local_height as f32);
        let mut w = max_w;
        let mut h = w / ratio;
        if h > max_h {
            h = max_h;
            w = h * ratio;
        }
        (w.max(140.0), h.max(140.0))
    } else if dp.is_compact() {
        (460.0, 258.0)
    } else {
        (560.0, 315.0)
    };

    let crop_box = app.edit_ui.crop_box;
    let resolved_crop =
        crop_box.and_then(|b| b.to_crop_rect(app.edit_ui.local_width, app.edit_ui.local_height));
    let filter_graph = resolved_crop.map_or_else(
        || "Full frame (no crop filter)".to_string(),
        |r| format!("crop={}:{}:{}:{}", r.width, r.height, r.x, r.y),
    );

    let start_raw = app.edit_ui.start_input.read(cx).value().to_string();
    let end_raw = app.edit_ui.end_input.read(cx).value().to_string();
    let start_s = parse_timestamp(&start_raw).unwrap_or(0.0).max(0.0);
    let end_s = parse_timestamp(&end_raw)
        .unwrap_or(total_dur)
        .clamp(start_s, total_dur.max(start_s));
    let trim_len = (end_s - start_s).max(0.0);
    let (trim_left_frac, trim_width_frac) = if total_dur > 0.1 {
        let l = (start_s / total_dur).clamp(0.0, 0.98) as f32;
        let r = (end_s / total_dur).clamp(f64::from(l) + 0.02, 1.0) as f32;
        (l, (r - l).max(0.02))
    } else {
        (0.0, 1.0)
    };
    let playhead_frac = if total_dur > 0.1 {
        Some((app.preview.current_secs / total_dur).clamp(0.0, 1.0) as f32)
    } else {
        None
    };

    let preview_live = app.preview.live_frame.clone();
    let preview_static = app.preview.frame_image.clone();

    let bounds_paint = Rc::clone(&app.edit_ui.crop_canvas_bounds);
    let bounds_down = Rc::clone(&app.edit_ui.crop_canvas_bounds);
    let bounds_move = Rc::clone(&app.edit_ui.crop_canvas_bounds);
    let trim_bounds_paint = Rc::clone(&app.edit_ui.trim_track_bounds);
    let trim_bounds_down = Rc::clone(&app.edit_ui.trim_track_bounds);
    let trim_bounds_move = Rc::clone(&app.edit_ui.trim_track_bounds);
    let is_moving_crop = matches!(app.edit_ui.crop_drag, Some(CropDragMode::Move { .. }));

    v_flex()
        .w_full()
        .gap_4()
        // Top Header Bar (Clean Edit Studio v0.7.0)
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap_4()
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_xl()
                                .font_bold()
                                .child("Edit Video: Trim & Visual Crop"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Drag directly on the preview frame to crop vertical Reels or square clips, then render locally via FFmpeg."),
                        ),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            Button::new("edit-pick-file")
                                .outline()
                                .icon(IconName::FolderOpen)
                                .label("Upload / Pick Video")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.pick_edit_local_video(window, cx);
                                })),
                        )
                        .child(
                            Button::new("edit-header-reset")
                                .outline()
                                .label(tr(lang, "edit.clear_crop"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.edit_ui.crop_box = None;
                                    this.edit_ui.crop_drag = None;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("btn-header-apply-edit")
                                .primary()
                                .disabled(app.edit_ui.busy)
                                .loading(app.edit_ui.busy)
                                .icon(IconName::Settings2)
                                .label(if app.edit_ui.busy {
                                    tr(lang, "proc.editing")
                                } else {
                                    "Render Edited Clip"
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.start_edit_video(window, cx);
                                })),
                        ),
                ),
        )
        // Quick Source Clip Bar
        .when(!mp4_assets.is_empty(), |el| {
            el.child(
                h_flex()
                    .flex_wrap()
                    .gap_1p5()
                    .children(mp4_assets.iter().take(10).map(|asset| {
                        let aid = asset.id;
                        let active = app.edit_ui.local_file.is_none()
                            && app.edit_ui.selected_asset_id == Some(aid);
                        let asset_clone = asset.clone();
                        Button::new(format!("edit-src-{aid}"))
                            .small()
                            .when(active, ButtonVariants::primary)
                            .when(!active, |b| b.outline())
                            .label(format!(
                                "{} ({})",
                                asset.title,
                                format_duration(asset.duration_secs)
                            ))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.select_edit_vault_asset(asset_clone.clone(), window, cx);
                            }))
                    })),
            )
        })
        // Main 2-Column Split Workbench: Left Crop & Trim Stage | Right Sticky Inspector
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_5()
                // Left Workbench: Interactive Crop Canvas + Trim Range + Aspect Presets
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .p_5()
                        .gap_4()
                        .rounded_md()
                        .border_1()
                        .border_color(border)
                        .bg(bg_secondary)
                        // Visual Crop Canvas Container
                        .child(
                            div()
                                .w_full()
                                .py_4()
                                .flex()
                                .justify_center()
                                .rounded_md()
                                .border_1()
                                .border_color(border)
                                .bg(gpui_kit::black())
                                .child(
                                    div()
                                        .id("visual-crop-surface")
                                        .relative()
                                        .w(px(canvas_w))
                                        .h(px(canvas_h))
                                        .bg(gpui_kit::black())
                                        .rounded_md()
                                        .overflow_hidden()
                                        .border_1()
                                        .border_color(border)
                                        .cursor_crosshair()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                                let b = bounds_down.get();
                                                let bw = f32::from(b.size.width);
                                                let bh = f32::from(b.size.height);
                                                if bw > 1.0 && bh > 1.0 {
                                                    let nx = (f32::from(ev.position.x - b.left()) / bw)
                                                        .clamp(0.0, 1.0);
                                                    let ny = (f32::from(ev.position.y - b.top()) / bh)
                                                        .clamp(0.0, 1.0);
                                                    if let Some(existing) = this.edit_ui.crop_box
                                                        && existing.contains(nx, ny)
                                                    {
                                                        this.edit_ui.crop_drag =
                                                            Some(CropDragMode::Move {
                                                                offset_x: nx - existing.x,
                                                                offset_y: ny - existing.y,
                                                                width: existing.w,
                                                                height: existing.h,
                                                            });
                                                    } else {
                                                        this.edit_ui.crop_drag =
                                                            Some(CropDragMode::Create {
                                                                origin_x: nx,
                                                                origin_y: ny,
                                                            });
                                                        this.edit_ui.crop_box =
                                                            Some(VisualCropBox {
                                                                x: nx,
                                                                y: ny,
                                                                w: 0.02,
                                                                h: 0.02,
                                                            });
                                                    }
                                                    cx.notify();
                                                }
                                            }),
                                        )
                                        .on_mouse_move(cx.listener(
                                            move |this, ev: &MouseMoveEvent, _, cx| {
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
                                                    let cx_n = (f32::from(ev.position.x - b.left()) / bw)
                                                        .clamp(0.0, 1.0);
                                                    let cy_n = (f32::from(ev.position.y - b.top()) / bh)
                                                        .clamp(0.0, 1.0);
                                                    match drag {
                                                        CropDragMode::Create { origin_x, origin_y } => {
                                                            let x = origin_x.min(cx_n);
                                                            let y = origin_y.min(cy_n);
                                                            let w = (cx_n - origin_x).abs().max(0.04);
                                                            let h = (cy_n - origin_y).abs().max(0.04);
                                                            this.edit_ui.crop_box =
                                                                Some(VisualCropBox { x, y, w, h });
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
                                                            .moved_to(
                                                                cx_n, cy_n, offset_x, offset_y,
                                                            );
                                                            this.edit_ui.crop_box = Some(moved);
                                                        }
                                                    }
                                                    cx.notify();
                                                }
                                            },
                                        ))
                                        .on_mouse_up(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.edit_ui.crop_drag = None;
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
                                        .child(if let Some(live) = preview_live {
                                            img(live)
                                                .size_full()
                                                .object_fit(ObjectFit::Fill)
                                                .into_any_element()
                                        } else if let Some(stat) = preview_static {
                                            img(stat)
                                                .size_full()
                                                .object_fit(ObjectFit::Fill)
                                                .into_any_element()
                                        } else {
                                            div()
                                                .size_full()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_xs()
                                                .text_color(gpui_kit::white())
                                                .child("Select a video above, then click and drag here to crop")
                                                .into_any_element()
                                        })
                                        // Crisp Monochrome High-Contrast Movable Crop Overlay
                                        .when_some(crop_box, |el, cb| {
                                            let badge_text = resolved_crop.map_or_else(
                                                || "Crop active · Drag to move".to_string(),
                                                |r| {
                                                    format!(
                                                        "{}×{} · ({},{}) · Drag to move",
                                                        r.width, r.height, r.x, r.y
                                                    )
                                                },
                                            );
                                            el.child(
                                                div()
                                                    .absolute()
                                                    .left(px(cb.x * canvas_w))
                                                    .top(px(cb.y * canvas_h))
                                                    .w(px((cb.w * canvas_w).max(10.0)))
                                                    .h(px((cb.h * canvas_h).max(10.0)))
                                                    .border_2()
                                                    .border_color(gpui_kit::white())
                                                    .bg(hsla(0.0, 0.0, 1.0, 0.14))
                                                    .when(is_moving_crop, |d| d.cursor_grabbing())
                                                    .when(!is_moving_crop, |d| d.cursor_grab())
                                                    .flex()
                                                    .items_start()
                                                    .justify_center()
                                                    .pt_1()
                                                    .child(
                                                        div()
                                                            .px_2()
                                                            .py_0p5()
                                                            .rounded_md()
                                                            .bg(gpui_kit::black())
                                                            .border_1()
                                                            .border_color(gpui_kit::white())
                                                            .text_xs()
                                                            .text_color(gpui_kit::white())
                                                            .child(badge_text),
                                                    ),
                                            )
                                        }),
                                ),
                        )
                        // Interactive Visual Trim Range Bar (drag start/end handles or whole window; loops live preview!)
                        .child(
                            v_flex()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .text_xs()
                                        .child(
                                            h_flex()
                                                .gap_2()
                                                .items_center()
                                                .child(div().font_bold().child("Trim Range"))
                                                .when(total_dur > 0.1, |el| {
                                                    el.child(
                                                        Button::new("btn-preview-trim-window")
                                                            .outline()
                                                            .xsmall()
                                                            .icon(if app.preview.playing {
                                                                IconName::Close
                                                            } else {
                                                                IconName::Play
                                                            })
                                                            .label(if app.preview.playing {
                                                                "Pause Trim"
                                                            } else {
                                                                "Preview Trim"
                                                            })
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    if this.preview.playing {
                                                                        this.toggle_video_play_pause(
                                                                            window, cx,
                                                                        );
                                                                    } else {
                                                                        this.seek_video_to(
                                                                            start_s, window, cx,
                                                                        );
                                                                    }
                                                                },
                                                            )),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div().text_color(muted).child(if total_dur > 0.0 {
                                                format!(
                                                    "{} -> {} ({:.1}s · drag handles or window)",
                                                    format_duration(start_s),
                                                    format_duration(end_s),
                                                    trim_len
                                                )
                                            } else {
                                                "Select a clip to drag and preview trim window"
                                                    .to_string()
                                            }),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("interactive-trim-range-track")
                                        .relative()
                                        .w_full()
                                        .h(px(46.))
                                        .rounded_sm()
                                        .border_1()
                                        .border_color(border)
                                        .bg(bg_primary)
                                        .overflow_hidden()
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(
                                                move |this, ev: &MouseDownEvent, window, cx| {
                                                    let dur = this.edit_ui.local_duration;
                                                    if dur <= 0.1 {
                                                        return;
                                                    }
                                                    let b = trim_bounds_down.get();
                                                    let bw = f32::from(b.size.width);
                                                    if bw <= 1.0 {
                                                        return;
                                                    }
                                                    let frac = f64::from(
                                                        (f32::from(ev.position.x - b.left()) / bw)
                                                            .clamp(0.0, 1.0),
                                                    );
                                                    let (cur_s, cur_e) = this
                                                        .edit_trim_window(cx)
                                                        .unwrap_or((0.0, dur));
                                                    let s_frac = (cur_s / dur).clamp(0.0, 1.0);
                                                    let e_frac = (cur_e / dur).clamp(0.0, 1.0);
                                                    let handle_tol =
                                                        f64::from((16.0 / bw).clamp(0.025, 0.075));

                                                    let mode = if (frac - s_frac).abs()
                                                        <= handle_tol
                                                    {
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
                                                    let (ns, ne) = apply_trim_drag(
                                                        mode, frac, cur_s, cur_e, dur,
                                                    );
                                                    this.set_edit_trim_range(ns, ne, window, cx);
                                                },
                                            ),
                                        )
                                        .on_mouse_move(cx.listener(
                                            move |this, ev: &MouseMoveEvent, window, cx| {
                                                let Some(mode) = this.edit_ui.trim_drag else {
                                                    return;
                                                };
                                                let dur = this.edit_ui.local_duration;
                                                if dur <= 0.1 {
                                                    this.edit_ui.trim_drag = None;
                                                    return;
                                                }
                                                if !ev.dragging() {
                                                    let finished = this.edit_ui.trim_drag.take();
                                                    if let Some(m) = finished {
                                                        this.sync_live_preview_after_trim(
                                                            m, window, cx,
                                                        );
                                                    }
                                                    return;
                                                }
                                                let b = trim_bounds_move.get();
                                                let bw = f32::from(b.size.width);
                                                if bw <= 1.0 {
                                                    return;
                                                }
                                                let frac = f64::from(
                                                    (f32::from(ev.position.x - b.left()) / bw)
                                                        .clamp(0.0, 1.0),
                                                );
                                                let (cur_s, cur_e) = this
                                                    .edit_trim_window(cx)
                                                    .unwrap_or((0.0, dur));
                                                let (ns, ne) = apply_trim_drag(
                                                    mode, frac, cur_s, cur_e, dur,
                                                );
                                                this.set_edit_trim_range(ns, ne, window, cx);
                                            },
                                        ))
                                        .on_mouse_up(
                                            MouseButton::Left,
                                            cx.listener(|this, _, window, cx| {
                                                if let Some(mode) = this.edit_ui.trim_drag.take() {
                                                    this.sync_live_preview_after_trim(
                                                        mode, window, cx,
                                                    );
                                                }
                                            }),
                                        )
                                        .child(
                                            canvas(
                                                move |bounds, _, _| {
                                                    trim_bounds_paint.set(bounds);
                                                },
                                                |_, _, _, _| {},
                                            )
                                            .absolute()
                                            .inset_0(),
                                        )
                                        // Dimmed region before trim start
                                        .when(trim_left_frac > 0.001, |el| {
                                            el.child(
                                                div()
                                                    .absolute()
                                                    .top_0()
                                                    .bottom_0()
                                                    .left_0()
                                                    .w(relative(trim_left_frac))
                                                    .bg(fg.opacity(0.06)),
                                            )
                                        })
                                        // Dimmed region after trim end
                                        .when(trim_left_frac + trim_width_frac < 0.999, |el| {
                                            let right_start =
                                                (trim_left_frac + trim_width_frac).min(1.0);
                                            el.child(
                                                div()
                                                    .absolute()
                                                    .top_0()
                                                    .bottom_0()
                                                    .left(relative(right_start))
                                                    .w(relative((1.0 - right_start).max(0.0)))
                                                    .bg(fg.opacity(0.06)),
                                            )
                                        })
                                        // Active Draggable Trim Window with Left & Right Handles
                                        .child(
                                            div()
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .left(relative(trim_left_frac))
                                                .w(relative(trim_width_frac))
                                                .bg(fg.opacity(0.14))
                                                .border_y_2()
                                                .border_color(fg)
                                                .cursor_grab()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                // Left (Start) drag handle
                                                .child(
                                                    div()
                                                        .w(px(12.))
                                                        .h_full()
                                                        .bg(fg)
                                                        .cursor_col_resize()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .child(
                                                            div()
                                                                .w(px(2.))
                                                                .h(px(16.))
                                                                .rounded_full()
                                                                .bg(bg_primary),
                                                        ),
                                                )
                                                // Center window readout
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .px_1()
                                                        .text_center()
                                                        .text_xs()
                                                        .font_semibold()
                                                        .truncate()
                                                        .child(if total_dur > 0.0 {
                                                            format!("{trim_len:.1}s window")
                                                        } else {
                                                            "Full duration".to_string()
                                                        }),
                                                )
                                                // Right (End) drag handle
                                                .child(
                                                    div()
                                                        .w(px(12.))
                                                        .h_full()
                                                        .bg(fg)
                                                        .cursor_col_resize()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .child(
                                                            div()
                                                                .w(px(2.))
                                                                .h(px(16.))
                                                                .rounded_full()
                                                                .bg(bg_primary),
                                                        ),
                                                ),
                                        )
                                        // Live Playhead indicator moving in real time
                                        .when_some(playhead_frac, |el, pf| {
                                            el.child(
                                                div()
                                                    .absolute()
                                                    .top_0()
                                                    .bottom_0()
                                                    .left(relative(pf))
                                                    .w(px(2.))
                                                    .bg(Hsla::from(rgb(0xef4444))),
                                            )
                                        }),
                                ),
                        )
                        // Aspect Ratio Preset Bar
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .gap_1p5()
                                        .child(
                                            Button::new("crop-16-9")
                                                .outline()
                                                .small()
                                                .label("16:9 Full")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.apply_edit_crop_preset(16, 9, window, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("crop-9-16")
                                                .outline()
                                                .small()
                                                .label("9:16 Vertical")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.apply_edit_crop_preset(9, 16, window, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("crop-1-1")
                                                .outline()
                                                .small()
                                                .label("1:1 Square")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.apply_edit_crop_preset(1, 1, window, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("crop-clear")
                                                .ghost()
                                                .small()
                                                .label(tr(lang, "edit.clear_crop"))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.edit_ui.crop_box = None;
                                                    this.edit_ui.crop_drag = None;
                                                    cx.notify();
                                                })),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "edit.visual_crop")),
                                ),
                        )
                        // Inline Preview Player below canvas
                        .child(render_preview_panel(app, cx)),
                )
                // Right Column: Sticky Inspector Panel
                .child(
                    v_flex()
                        .w(px(dp.side_panel_w))
                        .flex_shrink_0()
                        .p_5()
                        .gap_4()
                        .rounded_md()
                        .border_1()
                        .border_color(border)
                        .bg(bg_secondary)
                        // Source Asset Readout
                        .child(
                            v_flex()
                                .pb_3()
                                .gap_1()
                                .border_b_1()
                                .border_color(border)
                                .child(div().text_xs().text_color(muted).child("Source Asset"))
                                .child(div().text_sm().font_bold().truncate().child(source_title))
                                .child(div().text_xs().text_color(muted).child(source_meta)),
                        )
                        // Output Name
                        .child(labeled_field(
                            "Output Name (4–128 chars, unique)",
                            Input::new(&app.edit_ui.output_name_input),
                            muted,
                        ))
                        // Side-by-Side Trim Timestamps
                        .child(
                            h_flex()
                                .gap_2()
                                .child(
                                    labeled_field(
                                        "Start (MM:SS)",
                                        Input::new(&app.edit_ui.start_input),
                                        muted,
                                    )
                                    .flex_1(),
                                )
                                .child(
                                    labeled_field(
                                        "End (MM:SS)",
                                        Input::new(&app.edit_ui.end_input),
                                        muted,
                                    )
                                    .flex_1(),
                                ),
                        )
                        // Read-only FFmpeg Filter Graph
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child("FFmpeg Filter Graph"),
                                )
                                .child(
                                    div()
                                        .p_2p5()
                                        .rounded_sm()
                                        .border_1()
                                        .border_color(border)
                                        .bg(bg_primary)
                                        .text_xs()
                                        .child(filter_graph),
                                ),
                        )
                        // Destination Folder
                        .child(labeled_field(
                            tr(lang, "dl.vault_label"),
                            h_flex()
                                .flex_wrap()
                                .gap_1p5()
                                .children(snap.vaults.iter().map(|v| {
                                    let vid = v.id;
                                    let active = selected_vault == Some(vid);
                                    Button::new(format!("edit-vault-{vid}"))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(v.name.clone())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.edit_ui.target_vault_id = Some(vid);
                                            cx.notify();
                                        }))
                                })),
                            muted,
                        ))
                        // Category
                        .child(labeled_field(
                            tr(lang, "dl.category_label"),
                            h_flex()
                                .flex_wrap()
                                .gap_1p5()
                                .children(snap.categories.iter().map(|c| {
                                    let cid = c.id;
                                    let active = selected_cat == Some(cid);
                                    Button::new(format!("edit-cat-{cid}"))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(c.name.clone())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.edit_ui.target_category_id = Some(cid);
                                            cx.notify();
                                        }))
                                })),
                            muted,
                        ))
                        .when(app.edit_ui.busy, |col| {
                            col.child(
                                h_flex()
                                    .p_3()
                                    .gap_2p5()
                                    .items_center()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(fg)
                                    .bg(bg_primary)
                                    .child(Spinner::new().small().color(fg))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .child(tr(lang, "proc.editing")),
                                    ),
                            )
                        })
                        .child(
                            Button::new("btn-apply-edit")
                                .primary()
                                .w_full()
                                .disabled(app.edit_ui.busy)
                                .loading(app.edit_ui.busy)
                                .icon(IconName::Settings2)
                                .label(if app.edit_ui.busy {
                                    tr(lang, "proc.editing")
                                } else {
                                    tr(lang, "edit.apply")
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.start_edit_video(window, cx);
                                })),
                        ),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::{TrimDragMode, VisualCropBox, apply_trim_drag};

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
