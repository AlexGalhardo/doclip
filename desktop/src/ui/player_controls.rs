//! Seek, volume and control chips shared by every desktop player surface.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, StyledExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::i18n::{Lang, tr};
use crate::ui::DoClipApp;
use crate::ui::preview::PreviewState;

/// Which playback state a set of sliders drives.
#[derive(Debug, Clone, Copy)]
pub enum PlayerTarget {
    /// The preview of the current screen.
    Screen,
    /// The session, wherever it is being shown (mini player and its fullscreen view).
    Session,
}

/// Slider state reused by the inline video, the audio player and the fullscreen view.
pub struct PlayerSliders {
    seek: Entity<SliderState>,
    volume: Entity<SliderState>,
    _subscriptions: [Subscription; 2],
}

impl PlayerSliders {
    pub fn new(target: PlayerTarget, window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        // Seek is a continuous 0..1 fraction so it never depends on the loaded clip length.
        let seek = cx.new(|_| SliderState::new().max(1.0).step(0.0));
        let volume = cx.new(|_| SliderState::new().max(100.0));

        let seek_sub = cx.subscribe_in(
            &seek,
            window,
            move |app, _, event: &SliderEvent, window, cx| match event {
                SliderEvent::Change(value) => app.scrub_to(target, f64::from(value.end()), cx),
                SliderEvent::Release(value) => {
                    app.finish_scrub(target, f64::from(value.end()), window, cx);
                }
            },
        );
        let volume_sub =
            cx.subscribe_in(
                &volume,
                window,
                |app, _, event: &SliderEvent, _, cx| match event {
                    SliderEvent::Change(value) => {
                        app.set_audio_volume(value.end().round() as u32, cx);
                    }
                    SliderEvent::Release(_) => app.persist_prefs(),
                },
            );

        Self {
            seek,
            volume,
            _subscriptions: [seek_sub, volume_sub],
        }
    }

    /// Moves both thumbs to the current playback position and volume.
    pub fn sync(&self, preview: &PreviewState, window: &mut Window, cx: &mut App) {
        move_thumb(&self.seek, preview.progress(), 1e-4, window, cx);
        move_thumb(
            &self.volume,
            preview.effective_volume() as f32,
            0.5,
            window,
            cx,
        );
    }

    /// Click-or-drag timeline.
    pub fn seek_bar(&self, color: Hsla, lang: Lang) -> Div {
        slider_box().w_full().child(
            Slider::new(&self.seek)
                .bg(color)
                .text_color(color)
                .accessibility_label(tr(lang, "player.timeline_hint")),
        )
    }

    /// Speaker toggle, `0..=100` slider painted with `accent`, and numeric value.
    pub fn volume_control(
        &self,
        preview: &PreviewState,
        lang: Lang,
        fg: Hsla,
        accent: Hsla,
        cx: &Context<DoClipApp>,
    ) -> Div {
        self.volume_parts(preview, lang, fg, accent, Some(px(90.)), true, cx)
    }

    /// The same control with a slider of `slider_width`, or none, and the number on request.
    #[allow(clippy::too_many_arguments)]
    pub fn volume_parts(
        &self,
        preview: &PreviewState,
        lang: Lang,
        fg: Hsla,
        accent: Hsla,
        slider_width: Option<Pixels>,
        number: bool,
        cx: &Context<DoClipApp>,
    ) -> Div {
        let pct = preview.effective_volume();
        h_flex()
            .items_center()
            .gap_1p5()
            .child(
                control_chip("player-mute", fg)
                    .child(Icon::new(if pct == 0 {
                        LucideIcon::VolumeX
                    } else {
                        LucideIcon::Volume2
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_audio_mute(cx);
                    })),
            )
            .when_some(slider_width, |row, width| {
                row.child(
                    slider_box().w(width).child(
                        Slider::new(&self.volume)
                            .bg(accent)
                            .text_color(accent)
                            .accessibility_label(tr(lang, "player.volume")),
                    ),
                )
            })
            .when(number, |row| {
                row.child(
                    div()
                        .min_w(px(24.))
                        .text_sm()
                        .font_semibold()
                        .text_color(fg)
                        .child(pct.to_string()),
                )
            })
    }
}

pub fn control_chip(id: &'static str, fg: Hsla) -> Stateful<Div> {
    div()
        .id(id)
        .px_2()
        .py_0p5()
        .rounded_md()
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .bg(fg.opacity(0.14))
        .hover(move |s| s.bg(fg.opacity(0.3)))
        .tab_index(0)
        .focus_visible(move |s| s.border_color(fg))
        .text_sm()
        .font_semibold()
        .text_color(fg)
        .cursor_pointer()
}

/// The "Repeat" toggle every player shares: the icon and the edge take `accent` while it is on.
pub(crate) fn repeat_chip(
    app: &DoClipApp,
    id: &'static str,
    fg: Hsla,
    accent: Hsla,
    cx: &Context<DoClipApp>,
) -> Stateful<Div> {
    let on = app.repeat;
    let name = tr(app.lang, "ui.player.repeat");
    control_chip(id, fg)
        .role(accesskit::Role::Button)
        .aria_label(name)
        .aria_toggled(accesskit::Toggled::from(on))
        .when(on, |chip| chip.border_color(accent))
        .child(Icon::new(LucideIcon::Repeat).text_color(if on { accent } else { fg }))
        .tooltip(move |window, cx| Tooltip::new(name).build(window, cx))
        .on_click(cx.listener(|this, _, _, cx| {
            cx.stop_propagation();
            this.toggle_repeat(cx);
        }))
}

/// Keeps a press on a slider from reaching the click-to-pause surface behind it.
fn slider_box() -> Div {
    div().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

fn move_thumb(
    slider: &Entity<SliderState>,
    target: f32,
    tolerance: f32,
    window: &mut Window,
    cx: &mut App,
) {
    if (slider.read(cx).value().end() - target).abs() > tolerance {
        slider.update(cx, |state, cx| state.set_value(target, window, cx));
    }
}
