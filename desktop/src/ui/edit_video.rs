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

use crate::domain::{CropRect, format_bytes, format_duration};
use crate::i18n::tr;
use crate::ui::MemeVaultApp;
use crate::ui::common::{amber_text, indigo, labeled_field};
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
    /// Visual mouse-drag crop selection (Task 9: no numeric dimension inputs!).
    pub crop_box: Option<VisualCropBox>,
    pub dragging_origin: Option<(f32, f32)>,
    pub crop_canvas_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub busy: bool,
}

impl EditVideoUiState {
    pub fn new(window: &mut Window, cx: &mut Context<MemeVaultApp>) -> Self {
        let start_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("00:00");
            s.set_value("00:00", window, cx);
            s
        });
        let end_input = cx.new(|cx| InputState::new(window, cx).placeholder("00:30"));
        let output_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("edited_video"));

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

pub fn render_edit_video_page(
    app: &MemeVaultApp,
    cx: &mut Context<MemeVaultApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let dark = app.dark;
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

    let source_label = if let Some(local) = &app.edit_ui.local_file {
        format!(
            "Local: {} ({}, {}×{})",
            local
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("video.mp4"),
            format_duration(app.edit_ui.local_duration),
            app.edit_ui.local_width,
            app.edit_ui.local_height
        )
    } else if let Some(aid) = app.edit_ui.selected_asset_id
        && let Some(a) = mp4_assets.iter().find(|x| x.id == aid)
    {
        format!(
            "Vault ({}): {} ({}, {}×{}, {})",
            a.vault_name,
            a.title,
            format_duration(a.duration_secs),
            a.width,
            a.height,
            format_bytes(a.size_bytes)
        )
    } else {
        "Select a Vault video or upload a local file below.".into()
    };

    // Visual crop preview dimensions respecting source aspect ratio
    let (canvas_w, canvas_h) = if app.edit_ui.local_width > 0 && app.edit_ui.local_height > 0 {
        let max_w = 500.0_f32;
        let max_h = 280.0_f32;
        let ratio = (app.edit_ui.local_width as f32) / (app.edit_ui.local_height as f32);
        let mut w = max_w;
        let mut h = w / ratio;
        if h > max_h {
            h = max_h;
            w = h * ratio;
        }
        (w.max(120.0), h.max(120.0))
    } else {
        (480.0, 270.0)
    };

    let crop_box = app.edit_ui.crop_box;
    let resolved_crop =
        crop_box.and_then(|b| b.to_crop_rect(app.edit_ui.local_width, app.edit_ui.local_height));
    let preview_live = app.preview.live_frame.clone();
    let preview_static = app.preview.frame_image.clone();

    let bounds_paint = Rc::clone(&app.edit_ui.crop_canvas_bounds);
    let bounds_down = Rc::clone(&app.edit_ui.crop_canvas_bounds);
    let bounds_move = Rc::clone(&app.edit_ui.crop_canvas_bounds);

    h_flex()
        .w_full()
        .items_start()
        .gap_5()
        .child(
            v_flex().flex_1().min_w_0().gap_4().child(
                v_flex()
                    .p_5()
                    .gap_4()
                    .rounded_xl()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.secondary)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_base()
                                    .font_bold()
                                    .child(tr(lang, "nav.edit_video")),
                            )
                            .child(
                                Button::new("edit-pick-file")
                                    .outline()
                                    .icon(IconName::FolderOpen)
                                    .label("Upload / Pick Video")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.pick_edit_local_video(window, cx);
                                    })),
                            ),
                    )
                    .child(div().text_xs().text_color(muted).child(source_label))
                    .when(!mp4_assets.is_empty(), |el| {
                        el.child(h_flex().flex_wrap().gap_1p5().children(
                            mp4_assets.iter().take(10).map(|asset| {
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
                                        this.select_edit_vault_asset(
                                            asset_clone.clone(),
                                            window,
                                            cx,
                                        );
                                    }))
                            }),
                        ))
                    })
                    // Trim timestamps
                    .child(
                        h_flex()
                            .gap_3()
                            .child(
                                labeled_field(
                                    "Start (MM:SS or sec)",
                                    Input::new(&app.edit_ui.start_input),
                                    muted,
                                )
                                .flex_1(),
                            )
                            .child(
                                labeled_field(
                                    "End (MM:SS or sec)",
                                    Input::new(&app.edit_ui.end_input),
                                    muted,
                                )
                                .flex_1(),
                            ),
                    )
                    // Task 9: Visual Mouse-Drag Crop Area (NO numeric X/Y/W/H inputs!)
                    .child(
                        v_flex()
                            .gap_2p5()
                            .p_3()
                            .rounded_lg()
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.background)
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_bold()
                                            .child(tr(lang, "edit.visual_crop")),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .child(
                                                Button::new("crop-9-16")
                                                    .outline()
                                                    .small()
                                                    .label("9:16 Reels")
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.apply_edit_crop_preset(
                                                            9, 16, window, cx,
                                                        );
                                                    })),
                                            )
                                            .child(
                                                Button::new("crop-1-1")
                                                    .outline()
                                                    .small()
                                                    .label("1:1")
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.apply_edit_crop_preset(
                                                            1, 1, window, cx,
                                                        );
                                                    })),
                                            )
                                            .child(
                                                Button::new("crop-16-9")
                                                    .outline()
                                                    .small()
                                                    .label("16:9")
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.apply_edit_crop_preset(
                                                            16, 9, window, cx,
                                                        );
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
                                    ),
                            )
                            // Interactive drag-to-crop surface over the actual video frame!
                            .child(
                                div().w_full().flex().justify_center().child(
                                    div()
                                        .id("visual-crop-surface")
                                        .relative()
                                        .w(px(canvas_w))
                                        .h(px(canvas_h))
                                        .bg(gpui_kit::black())
                                        .rounded_lg()
                                        .overflow_hidden()
                                        .border_1()
                                        .border_color(indigo().opacity(0.6))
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
                                        // Bounds recorder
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
                                        // Video frame image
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
                                                .child("Select a video above, then click & drag here to crop")
                                                .into_any_element()
                                        })
                                        // Visual crop selection rectangle overlay
                                        .when_some(crop_box, |el, cb| {
                                            el.child(
                                                div()
                                                    .absolute()
                                                    .left(px(cb.x * canvas_w))
                                                    .top(px(cb.y * canvas_h))
                                                    .w(px((cb.w * canvas_w).max(8.0)))
                                                    .h(px((cb.h * canvas_h).max(8.0)))
                                                    .border_2()
                                                    .border_color(amber_text(dark))
                                                    .bg(hsla(42.0 / 360.0, 0.95, 0.55, 0.22)),
                                            )
                                        }),
                                ),
                            )
                            .child(div().text_xs().text_color(muted).child(
                                if let Some(rect) = resolved_crop {
                                    format!(
                                        "Selected crop: {}×{} px at ({}, {}) — drag again on preview to adjust",
                                        rect.width, rect.height, rect.x, rect.y
                                    )
                                } else {
                                    "No crop active. Click and drag directly on the video preview above (or pick a preset).".into()
                                },
                            )),
                    )
                    // Output name & destination vault
                    .child(labeled_field(
                        "Output file name * (4–128 chars, unique across all folders)",
                        Input::new(&app.edit_ui.output_name_input),
                        muted,
                    ))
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
                                .border_color(indigo())
                                .bg(theme.background)
                                .child(Spinner::new().small().color(indigo()))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_semibold()
                                        .text_color(indigo())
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
        .child(
            v_flex()
                .w(px(450.))
                .flex_shrink_0()
                .child(render_preview_panel(app, cx)),
        )
}
