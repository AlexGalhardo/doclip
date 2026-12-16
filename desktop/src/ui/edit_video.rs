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

/// Normalized visual crop box (`0.0..=1.0` relative to displayed preview box) dragged with mouse.
#[derive(Debug, Clone, Copy)]
pub struct VisualCropBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl VisualCropBox {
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
    /// Visual mouse-drag crop selection (no numeric X/Y/W/H inputs).
    pub crop_box: Option<VisualCropBox>,
    pub dragging_origin: Option<(f32, f32)>,
    pub crop_canvas_bounds: Rc<Cell<Bounds<Pixels>>>,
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
            dragging_origin: None,
            crop_canvas_bounds: Rc::new(Cell::new(Bounds::default())),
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

    // Visual crop preview dimensions respecting source aspect ratio
    let (canvas_w, canvas_h) = if app.edit_ui.local_width > 0 && app.edit_ui.local_height > 0 {
        let max_w = 600.0_f32;
        let max_h = 350.0_f32;
        let ratio = (app.edit_ui.local_width as f32) / (app.edit_ui.local_height as f32);
        let mut w = max_w;
        let mut h = w / ratio;
        if h > max_h {
            h = max_h;
            w = h * ratio;
        }
        (w.max(140.0), h.max(140.0))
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
        let l = (start_s / total_dur).clamp(0.0, 0.96) as f32;
        let r = (end_s / total_dur).clamp(l as f64 + 0.04, 1.0) as f32;
        (l, (r - l).max(0.04))
    } else {
        (0.0, 1.0)
    };

    let preview_live = app.preview.live_frame.clone();
    let preview_static = app.preview.frame_image.clone();

    let bounds_paint = Rc::clone(&app.edit_ui.crop_canvas_bounds);
    let bounds_down = Rc::clone(&app.edit_ui.crop_canvas_bounds);
    let bounds_move = Rc::clone(&app.edit_ui.crop_canvas_bounds);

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
                                    this.edit_ui.dragging_origin = None;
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
                        .rounded_xl()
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
                                .rounded_xl()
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
                                                    this.edit_ui.dragging_origin = Some((nx, ny));
                                                    this.edit_ui.crop_box = Some(VisualCropBox {
                                                        x: nx,
                                                        y: ny,
                                                        w: 0.02,
                                                        h: 0.02,
                                                    });
                                                    cx.notify();
                                                }
                                            }),
                                        )
                                        .on_mouse_move(cx.listener(
                                            move |this, ev: &MouseMoveEvent, _, cx| {
                                                let Some((ox, oy)) = this.edit_ui.dragging_origin
                                                else {
                                                    return;
                                                };
                                                if !ev.dragging() {
                                                    this.edit_ui.dragging_origin = None;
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
                                                    let x = ox.min(cx_n);
                                                    let y = oy.min(cy_n);
                                                    let w = (cx_n - ox).abs().max(0.04);
                                                    let h = (cy_n - oy).abs().max(0.04);
                                                    this.edit_ui.crop_box =
                                                        Some(VisualCropBox { x, y, w, h });
                                                    cx.notify();
                                                }
                                            },
                                        ))
                                        .on_mouse_up(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.edit_ui.dragging_origin = None;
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
                                        // Crisp Monochrome High-Contrast Crop Overlay
                                        .when_some(crop_box, |el, cb| {
                                            let badge_text = resolved_crop.map_or_else(
                                                || "Crop active".to_string(),
                                                |r| format!("{}×{} · ({},{})", r.width, r.height, r.x, r.y),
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
                        // Visual Trim Range Bar
                        .child(
                            v_flex()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .text_xs()
                                        .child(div().font_bold().child("Trim Range"))
                                        .child(
                                            div().text_color(muted).child(if total_dur > 0.0 {
                                                format!(
                                                    "{} -> {} ({:.1}s selected)",
                                                    format_duration(start_s),
                                                    format_duration(end_s),
                                                    trim_len
                                                )
                                            } else {
                                                "Select a clip to preview trim window".to_string()
                                            }),
                                        ),
                                )
                                .child(
                                    div()
                                        .relative()
                                        .w_full()
                                        .h(px(42.))
                                        .rounded_lg()
                                        .border_1()
                                        .border_color(border)
                                        .bg(bg_primary)
                                        .overflow_hidden()
                                        .child(
                                            div()
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .left(relative(trim_left_frac))
                                                .w(relative(trim_width_frac))
                                                .bg(fg.opacity(0.14))
                                                .border_x_2()
                                                .border_color(fg)
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_xs()
                                                .font_semibold()
                                                .child(if total_dur > 0.0 {
                                                    format!("{trim_len:.1}s window")
                                                } else {
                                                    "Full duration".to_string()
                                                }),
                                        ),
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
                                                    this.edit_ui.dragging_origin = None;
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
                        .w(px(390.))
                        .flex_shrink_0()
                        .p_5()
                        .gap_4()
                        .rounded_xl()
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
                                        .rounded_lg()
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
                                    .rounded_lg()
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
