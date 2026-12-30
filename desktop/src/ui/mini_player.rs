//! The single playback session once the user leaves the screen showing its media: it keeps playing
//! in a bottom bar (audio) or a floating window (video).

use std::path::Path;
use std::time::Instant;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{MediaAsset, format_duration};
use crate::i18n::tr;
use crate::ui::DoClipApp;
use crate::ui::common::{PageId, highlight};
use crate::ui::player_controls::{PlayerSliders, control_chip, repeat_chip};
use crate::ui::preview::{PreviewState, video_frame};

/// Previous or next asset of the same kind in the current folder, wrapping around.
fn adjacent_track<'a>(
    assets: &'a [MediaAsset],
    current: &MediaAsset,
    forward: bool,
) -> Option<&'a MediaAsset> {
    let playlist: Vec<&MediaAsset> = assets
        .iter()
        .filter(|a| a.vault_id == current.vault_id && a.is_audio() == current.is_audio())
        .collect();
    let index = playlist.iter().position(|a| a.id == current.id)?;
    let step = if forward { 1 } else { playlist.len() - 1 };
    playlist.get((index + step) % playlist.len()).copied()
}

impl DoClipApp {
    /// State the transport acts on: the detached session when there is one.
    pub(crate) fn session(&self) -> &PreviewState {
        self.mini.as_ref().unwrap_or(&self.preview)
    }

    pub(crate) fn session_mut(&mut self) -> &mut PreviewState {
        self.mini.as_mut().unwrap_or(&mut self.preview)
    }

    pub(crate) fn session_sliders(&self) -> &PlayerSliders {
        if self.mini.is_some() {
            &self.mini_sliders
        } else {
            &self.player_sliders
        }
    }

    /// State behind the controls on screen: the fullscreen view shows the session.
    pub(crate) fn controlled_mut(&mut self) -> &mut PreviewState {
        if self.video_fullscreen.is_some() {
            self.session_mut()
        } else {
            &mut self.preview
        }
    }

    /// Moves the live session out of the screen preview so it keeps playing while that changes.
    pub(crate) fn detach_session(&mut self) {
        if self.preview.is_session() {
            let idle = self.preview.idle_copy();
            self.mini = Some(std::mem::replace(&mut self.preview, idle));
        }
    }

    /// Puts the session back in the preview when the current screen is the one that shows it.
    pub(crate) fn restore_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = self.active_page;
        let shows_it = self.mini.as_ref().is_some_and(|mini| {
            mini.origin == Some(page) || (page == PageId::Library && mini.asset.is_some())
        });
        if !shows_it {
            return;
        }
        if let Some(mini) = self.mini.take() {
            drop_live_frame(&mut self.preview, window);
            self.preview = mini;
            self.restore_editor_selection(window, cx);
            cx.notify();
        }
    }

    /// Selects `asset` in the preview, taking the session back instead when it is already playing it.
    pub(crate) fn show_in_preview(&mut self, asset: MediaAsset, window: &mut Window) {
        let playing_it = self
            .mini
            .as_ref()
            .and_then(|mini| mini.asset.as_ref())
            .is_some_and(|playing| playing.id == asset.id);
        drop_live_frame(&mut self.preview, window);
        if playing_it && let Some(mini) = self.mini.take() {
            self.preview = mini;
        } else {
            self.preview.set_asset(asset);
        }
    }

    /// A screen control is about to play the preview, which ends the detached session. Returns
    /// `false` when the preview has nothing to play, so the control must not reach that session.
    /// The fullscreen view already shows the session and keeps it.
    #[must_use]
    pub(crate) fn claim_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.video_fullscreen.is_some() || self.mini.is_none() {
            return true;
        }
        if self.preview.active_path().is_none() {
            return false;
        }
        self.close_mini(window, cx);
        true
    }

    pub(crate) fn close_mini(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(mut mini) = self.mini.take() {
            self._video_pump_task = None;
            self._audio_pump_task = None;
            mini.stop_stream();
            drop_live_frame(&mut mini, window);
            cx.notify();
        }
    }

    /// Stops the screen preview without touching a detached session.
    pub(crate) fn stop_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.mini.is_none() {
            self._video_pump_task = None;
            self._audio_pump_task = None;
        }
        self.preview.stop_stream();
        drop_live_frame(&mut self.preview, window);
        cx.notify();
    }

    /// Releases the media file before it is deleted or moved, keeping the position.
    pub(crate) fn halt_session_if(
        &mut self,
        affected: impl Fn(&MediaAsset) -> bool,
        cx: &mut Context<Self>,
    ) {
        if self.session().asset.as_ref().is_some_and(affected) {
            self.session_mut().stop_stream();
            cx.notify();
        }
    }

    /// Applies a library change to the loaded media, ending playback of anything deleted.
    pub(crate) fn reconcile_playback(&mut self) {
        self.preview.reconcile(&self.snapshot.assets);
        if let Some(mini) = &mut self.mini
            && !mini.reconcile(&self.snapshot.assets)
        {
            self.mini = None;
            self._video_pump_task = None;
            self._audio_pump_task = None;
        }
    }

    fn step_session(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(next) = self
            .mini
            .as_ref()
            .and_then(|mini| mini.asset.as_ref())
            .and_then(|current| adjacent_track(&self.snapshot.assets, current, forward))
            .cloned()
        else {
            return;
        };
        if !Path::new(&next.file_path).is_file() {
            self.toast_warning(tr(self.lang, "ui.msg.file_gone"), window, cx);
            return;
        }
        if let Some(mini) = &mut self.mini {
            mini.set_asset(next);
        }
        self.start_live_audio_stream(0.0, window, cx);
    }

    fn open_session_origin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(origin) = self.mini.as_ref().and_then(|mini| mini.origin) else {
            return;
        };
        if origin == self.active_page {
            self.restore_session(window, cx);
        } else {
            self.navigate_to(origin, window, cx);
        }
    }
}

pub(crate) fn drop_live_frame(state: &mut PreviewState, window: &mut Window) {
    if let Some(frame) = state.live_frame.take() {
        let _ = window.drop_image(frame);
    }
}

/// Spotify-style bar docked under the page content.
pub(crate) fn render_audio_bar(
    app: &DoClipApp,
    mini: &PreviewState,
    cx: &Context<DoClipApp>,
) -> Stateful<Div> {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let accent = highlight(app.accent, app.dark);
    let lang = app.lang;
    let (title, folder) = mini
        .asset
        .as_ref()
        .map(|a| (a.title.clone(), a.vault_name.clone()))
        .unwrap_or_default();

    h_flex()
        .id("mini-audio-bar")
        .w_full()
        .flex_shrink_0()
        .items_center()
        .gap_4()
        .px_4()
        .py_2()
        .border_t_1()
        .border_color(theme.border)
        .bg(theme.secondary)
        .child(
            div()
                .size(px(56.))
                .flex_shrink_0()
                .rounded_md()
                .overflow_hidden()
                .bg(accent.color)
                .text_color(accent.foreground)
                .flex()
                .items_center()
                .justify_center()
                .child(match mini.frame_image.clone() {
                    Some(path) => img(path)
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .into_any_element(),
                    None => div().text_xl().child("♫").into_any_element(),
                }),
        )
        .child(
            v_flex()
                .w(px(220.))
                .flex_shrink_0()
                .child(div().text_sm().font_bold().truncate().child(title))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .truncate()
                        .child(format!("{folder} · MP3")),
                ),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_1()
                .child(
                    h_flex()
                        .items_center()
                        .gap_3()
                        .child(
                            Button::new("mini-prev")
                                .ghost()
                                .small()
                                .accessibility_label(tr(lang, "player.prev"))
                                .icon(IconName::ChevronLeft)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.step_session(false, window, cx);
                                })),
                        )
                        .child(
                            div()
                                .id("mini-play-pause")
                                .role(accesskit::Role::Button)
                                .aria_label(if mini.playing {
                                    tr(lang, "player.pause")
                                } else {
                                    tr(lang, "player.play")
                                })
                                .size(px(36.))
                                .rounded_full()
                                .bg(accent.color)
                                .text_color(accent.foreground)
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .child(Icon::new(if mini.playing {
                                    IconName::Pause
                                } else {
                                    IconName::Play
                                }))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.toggle_session_play_pause(window, cx);
                                })),
                        )
                        .child(
                            Button::new("mini-next")
                                .ghost()
                                .small()
                                .accessibility_label(tr(lang, "player.next"))
                                .icon(IconName::ChevronRight)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.step_session(true, window, cx);
                                })),
                        )
                        .child(repeat_chip(
                            app,
                            "mini-bar-repeat",
                            theme.foreground,
                            accent.color,
                            cx,
                        )),
                )
                .child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .gap_2()
                        .text_xs()
                        .text_color(muted)
                        .child(format_duration(mini.position_secs()))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(app.mini_sliders.seek_bar(accent.color, lang)),
                        )
                        .child(format_duration(mini.active_duration())),
                ),
        )
        .child(
            app.mini_sliders
                .volume_control(mini, lang, theme.foreground, accent.color, cx),
        )
        .child(
            Button::new("mini-close")
                .ghost()
                .small()
                .accessibility_label(tr(lang, "player.close"))
                .icon(IconName::Close)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.close_mini(window, cx);
                })),
        )
}

impl DoClipApp {
    /// What plays in the floating window, if anything.
    pub(crate) fn floating_video(&self) -> Option<&PreviewState> {
        self.mini
            .as_ref()
            .filter(|mini| !mini.is_audio() && self.video_fullscreen.is_none())
    }

    /// Height the floating video covers at the bottom of the screen.
    pub(crate) fn mini_clearance(&self) -> Pixels {
        if self.floating_video().is_some() {
            px(video_window_size(self).1 + 96.0)
        } else {
            px(0.0)
        }
    }

    /// Goes last in a scrolling panel, so its end can scroll clear of the floating video.
    pub(crate) fn mini_room(&self) -> Div {
        div().h(self.mini_clearance()).flex_shrink_0()
    }
}

/// Width and video height of the floating window.
pub(crate) fn video_window_size(app: &DoClipApp) -> (f32, f32) {
    let width = app.display_profile.home_preview_w.clamp(320.0, 500.0);
    (width, (width * 9.0 / 16.0).round())
}

/// YouTube-style floating player in the bottom-right corner.
pub(crate) fn render_video_window(
    app: &DoClipApp,
    mini: &PreviewState,
    cx: &Context<DoClipApp>,
) -> Stateful<Div> {
    let theme = cx.theme();
    let accent = highlight(app.accent, app.dark);
    let white = gpui_kit::white();
    let lang = app.lang;
    let (width, stage_h) = video_window_size(app);
    let title = mini
        .asset
        .as_ref()
        .map_or_else(|| mini.local_title.clone(), |a| a.title.clone());

    v_flex()
        .id("mini-video")
        .absolute()
        .right(px(16.))
        .bottom(px(16.))
        .w(px(width))
        .occlude()
        .rounded_md()
        .border_1()
        .border_color(accent.color)
        .bg(theme.secondary)
        .overflow_hidden()
        .shadow_lg()
        // Occlusion hides the pointer from the root view that feeds the idle auto-logout.
        .on_mouse_move(cx.listener(|this, _, _, _| {
            this.last_activity_at = Instant::now();
        }))
        .child(
            div()
                .id("mini-video-stage")
                .relative()
                .w_full()
                .h(px(stage_h))
                .bg(gpui_kit::black())
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.toggle_session_play_pause(window, cx);
                }))
                .child(video_frame(mini, lang))
                .child(
                    control_chip("mini-close", white)
                        .role(accesskit::Role::Button)
                        .aria_label(tr(lang, "player.close"))
                        .absolute()
                        .top_2()
                        .right_2()
                        .child(Icon::new(IconName::Close))
                        .on_click(cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.close_mini(window, cx);
                        })),
                ),
        )
        .child(
            h_flex()
                .w_full()
                .items_center()
                .gap_2()
                .px_2()
                .pt_1p5()
                .child(
                    control_chip("mini-play-pause", theme.foreground)
                        .role(accesskit::Role::Button)
                        .aria_label(if mini.playing {
                            tr(lang, "player.pause")
                        } else {
                            tr(lang, "player.play")
                        })
                        .child(Icon::new(if mini.playing {
                            IconName::Pause
                        } else {
                            IconName::Play
                        }))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_session_play_pause(window, cx);
                        })),
                )
                .child(repeat_chip(
                    app,
                    "mini-video-repeat",
                    theme.foreground,
                    accent.color,
                    cx,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .font_semibold()
                        .truncate()
                        .child(title),
                )
                .when(mini.origin.is_some(), |row| {
                    row.child(
                        control_chip("mini-open", accent.color)
                            .role(accesskit::Role::Button)
                            .aria_label(tr(lang, "player.open"))
                            .child(tr(lang, "player.open"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_session_origin(window, cx);
                            })),
                    )
                })
                .child(
                    control_chip("mini-fullscreen", theme.foreground)
                        .role(accesskit::Role::Button)
                        .aria_label(tr(lang, "player.fullscreen"))
                        .child(tr(lang, "player.fullscreen"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_video_fullscreen(window, cx);
                        })),
                ),
        )
        .child(
            div()
                .w_full()
                .px_2()
                .pb_2()
                .child(app.mini_sliders.seek_bar(accent.color, lang)),
        )
}

#[cfg(test)]
mod tests {
    use super::adjacent_track;
    use crate::domain::MediaAsset;

    fn asset(id: i64, vault_id: i64, format: &str) -> MediaAsset {
        MediaAsset {
            id,
            vault_id,
            vault_name: "musicas".into(),
            category_id: None,
            category_name: "MUSICAS".into(),
            category_color: String::new(),
            title: format!("track_{id}"),
            file_name: format!("track_{id}.{format}"),
            file_path: format!("track_{id}.{format}"),
            format: format.into(),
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
    fn steps_through_the_same_folder_and_kind_wrapping_around() {
        let assets = [
            asset(1, 1, "mp3"),
            asset(2, 1, "mp4"),
            asset(3, 1, "mp3"),
            asset(4, 2, "mp3"),
        ];
        let id = |found: Option<&MediaAsset>| found.map(|a| a.id);

        assert_eq!(id(adjacent_track(&assets, &assets[0], true)), Some(3));
        assert_eq!(id(adjacent_track(&assets, &assets[2], true)), Some(1));
        assert_eq!(id(adjacent_track(&assets, &assets[0], false)), Some(3));
        assert_eq!(id(adjacent_track(&assets, &asset(9, 1, "mp3"), true)), None);
    }
}
