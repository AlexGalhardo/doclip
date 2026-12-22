use std::collections::BTreeSet;
use std::path::PathBuf;

use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    MediaAsset, SPLIT_CHUNK_SECS, SplitSegment, format_bytes, format_duration, plan_60s_splits,
    sanitize_filename, split_part_stem,
};
use crate::i18n::{Lang, tr};
use crate::media::filmstrip_index_at;
use crate::ui::DoClipApp;
use crate::ui::common::{PageId, highlight, labeled_field};
use crate::ui::preview::{LocalPreview, video_frame};
use crate::ui::studio::{
    Choice, PickerState, Workbench, accent_button, dropdown, render_library_picker,
    render_transport, studio_card, studio_columns,
};

/// Which destination popover of the parts panel is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDropdown {
    Folder,
    Category,
}

pub struct Split60UiState {
    pub selected_asset_id: Option<i64>,
    pub local_file: Option<PathBuf>,
    /// Player info of `local_file`, to load it again after a generated part replaced it.
    pub local_preview: Option<LocalPreview>,
    pub local_duration: f64,
    pub picker: PickerState,
    pub open_dropdown: Option<SplitDropdown>,
    pub base_name_input: Entity<InputState>,
    pub target_vault_id: Option<i64>,
    pub target_category_id: Option<i64>,
    /// 1-based parts the user unchecked.
    pub excluded: BTreeSet<usize>,
    /// Part being looped in the player.
    pub viewing_part: Option<usize>,
    pub generated_clips: Vec<MediaAsset>,
    pub busy: bool,
}

impl Split60UiState {
    pub fn new(lang: Lang, window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let base_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Base clip name (e.g. podcast_reels)")
        });
        Self {
            selected_asset_id: None,
            local_file: None,
            local_preview: None,
            local_duration: 0.0,
            picker: PickerState::new(lang, window, cx),
            open_dropdown: None,
            base_name_input,
            target_vault_id: None,
            target_category_id: None,
            excluded: BTreeSet::new(),
            viewing_part: None,
            generated_clips: Vec::new(),
            busy: false,
        }
    }
}

/// Indexes of the planned parts that stay checked.
#[must_use]
pub fn chosen_parts(segments: &[SplitSegment], excluded: &BTreeSet<usize>) -> Vec<usize> {
    segments
        .iter()
        .map(|seg| seg.index)
        .filter(|index| !excluded.contains(index))
        .collect()
}

/// A last part clearly shorter than the others is highlighted and spelled out.
fn is_short(segment: &SplitSegment) -> bool {
    segment.duration_secs < SPLIT_CHUNK_SECS - 0.5
}

fn split_summary(lang: Lang, segments: &[SplitSegment]) -> String {
    let total = segments.len().to_string();
    match segments.last() {
        Some(last) if is_short(last) => tr(lang, "split.summary")
            .replace("{n}", &total)
            .replace("{full}", &(segments.len() - 1).to_string())
            .replace("{last}", &format!("{:.0}", last.duration_secs)),
        _ => tr(lang, "split.summary_even").replace("{n}", &total),
    }
}

impl DoClipApp {
    /// The part being viewed, while its video is still the chosen one.
    pub(crate) fn viewed_part(&self) -> Option<SplitSegment> {
        let index = self.split_ui.viewing_part?;
        let (_, duration) = self.studio_source()?;
        plan_60s_splits(duration)
            .ok()?
            .into_iter()
            .find(|seg| seg.index == index)
    }

    fn view_split_part(
        &mut self,
        segment: SplitSegment,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.split_ui.viewing_part = Some(segment.index);
        self.play_source_at(segment.start_secs, window, cx);
    }
}

pub fn render_split60_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let bench = Workbench::of(app, 0.22);
    let picker = render_library_picker(app, PageId::Split60, bench, cx);
    let duration = app.studio_source().map_or(0.0, |(_, duration)| duration);
    let (segments, problem) = match (duration > 0.0).then(|| plan_60s_splits(duration)) {
        Some(Ok(segments)) => (segments, None),
        Some(Err(message)) => (Vec::new(), Some(message)),
        None => (Vec::new(), None),
    };

    let stage = render_stage(app, bench, cx);
    let strip = render_strip(app, &segments, problem, cx);
    let generated = (!app.split_ui.generated_clips.is_empty()).then(|| render_generated(app, cx));
    let parts = render_parts_panel(app, bench, &segments, cx);

    studio_columns(
        bench,
        picker,
        v_flex()
            .gap_4()
            .child(stage)
            .child(strip)
            .children(generated),
        parts,
    )
}

fn render_stage(app: &DoClipApp, bench: Workbench, cx: &mut Context<DoClipApp>) -> Div {
    let lang = app.lang;
    let has_media = app.preview.active_path().is_some();
    let viewing = app
        .split_ui
        .viewing_part
        .filter(|_| app.previewing_source());
    let white = gpui_kit::white();

    v_flex()
        .w_full()
        .rounded_md()
        .overflow_hidden()
        .bg(gpui_kit::black())
        .child(
            div()
                .id("split-stage")
                .w_full()
                .h(px(bench.stage_height(bench.rem * 11.0 + 40.0)))
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .when(has_media, |stage| {
                    stage
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_video_play_pause(window, cx);
                        }))
                })
                .child(if has_media {
                    video_frame(&app.preview, lang)
                } else {
                    div()
                        .px_4()
                        .text_sm()
                        .text_color(white)
                        .child(tr(lang, "split.pick_hint"))
                        .into_any_element()
                }),
        )
        .when_some(viewing, |stage, index| {
            stage.child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_1()
                    .child(
                        div().text_xs().font_semibold().text_color(white).child(
                            tr(lang, "split.viewing").replace("{n}", &format!("{index:02}")),
                        ),
                    )
                    .child(
                        Button::new("split-full-video")
                            .small()
                            .label(tr(lang, "split.full_video"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.split_ui.viewing_part = None;
                                this.play_source_at(0.0, window, cx);
                            })),
                    ),
            )
        })
        .child(render_transport(app, cx))
}

/// One thumbnail per planned part.
fn render_strip(
    app: &DoClipApp,
    segments: &[SplitSegment],
    problem: Option<String>,
    cx: &mut Context<DoClipApp>,
) -> Div {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let danger = cx.theme().danger;
    let accent = highlight(app.accent, app.dark).color;
    let source = app.studio_source();
    let path = source.as_ref().map(|(path, _)| path.as_path());
    let duration = source.as_ref().map_or(0.0, |(_, duration)| *duration);

    let tiles = segments
        .iter()
        .map(|&seg| {
            let checked = !app.split_ui.excluded.contains(&seg.index);
            let middle = seg.start_secs + seg.duration_secs / 2.0;
            let frame = app
                .filmstrip
                .frame(path, filmstrip_index_at(duration, middle));
            let bar = if !checked {
                muted.opacity(0.35)
            } else if is_short(&seg) {
                Hsla::from(rgb(0xf5b942))
            } else {
                accent
            };
            v_flex()
                .id(("split-tile", seg.index))
                .flex_1()
                .min_w(px(40.))
                .max_w(px(96.))
                .gap_1()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.view_split_part(seg, window, cx);
                }))
                .child(
                    div()
                        .w_full()
                        .h(px(56.))
                        .rounded_sm()
                        .overflow_hidden()
                        .bg(hsla(0.0, 0.0, 0.5, 0.18))
                        .when(!checked, |tile| tile.opacity(0.35))
                        .when_some(frame, |tile, frame| {
                            tile.child(img(frame).size_full().object_fit(ObjectFit::Cover))
                        }),
                )
                .child(div().w_full().h(px(5.)).rounded_full().bg(bar))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(muted)
                        .child(format!("{:02}", seg.index)),
                )
        })
        .collect::<Vec<_>>();

    studio_card(app, cx)
        .w_full()
        .child(
            div()
                .text_sm()
                .font_bold()
                .child(tr(lang, "split.strip_title")),
        )
        .when_some(problem, |card, message| {
            card.child(div().text_xs().text_color(danger).child(message))
        })
        .when(!segments.is_empty(), |card| {
            card.child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .items_start()
                    .gap_1()
                    .max_h(px(180.))
                    .overflow_y_scrollbar()
                    .children(tiles),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(split_summary(lang, segments)),
            )
        })
}

fn render_generated(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let border = cx.theme().border;
    let rows = app
        .split_ui
        .generated_clips
        .iter()
        .map(|clip| {
            let clip_id = clip.id;
            let watched = clip.clone();
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap_2()
                .p_2()
                .rounded_sm()
                .border_1()
                .border_color(border)
                .child(
                    v_flex()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .truncate()
                                .child(clip.file_name.clone()),
                        )
                        .child(div().text_xs().text_color(muted).child(format!(
                            "{} · {} · {}",
                            format_duration(clip.duration_secs),
                            format_bytes(clip.size_bytes),
                            clip.created_at
                        ))),
                )
                .child(
                    Button::new(format!("split-play-{clip_id}"))
                        .outline()
                        .small()
                        .label(tr(lang, "btn.watch"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.select_and_play_asset(watched.clone(), window, cx);
                        })),
                )
        })
        .collect::<Vec<_>>();

    studio_card(app, cx)
        .w_full()
        .child(div().text_sm().font_bold().child(
            tr(lang, "split.saved").replace("{n}", &app.split_ui.generated_clips.len().to_string()),
        ))
        .child(
            v_flex()
                .w_full()
                .max_h(px(220.))
                .overflow_y_scrollbar()
                .gap_1p5()
                .children(rows),
        )
}

fn render_parts_panel(
    app: &DoClipApp,
    bench: Workbench,
    segments: &[SplitSegment],
    cx: &mut Context<DoClipApp>,
) -> Div {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let border = cx.theme().border;
    let accent = highlight(app.accent, app.dark);
    let snap = &app.snapshot;
    let busy = app.split_ui.busy;
    let chosen = chosen_parts(segments, &app.split_ui.excluded).len();
    let raw_base = app.split_ui.base_name_input.read(cx).value().to_string();
    let prefix = if raw_base.trim().is_empty() {
        "clip".to_string()
    } else {
        sanitize_filename(&raw_base, "clip")
    };
    let total = segments.len();

    let rows = segments
        .iter()
        .map(|&seg| {
            let index = seg.index;
            let checked = !app.split_ui.excluded.contains(&index);
            h_flex()
                .w_full()
                .items_center()
                .gap_3()
                .py_1p5()
                .border_b_1()
                .border_color(border)
                .child(
                    Checkbox::new(("split-part", index))
                        .checked(checked)
                        .accessibility_label(
                            tr(lang, "split.include").replace("{n}", &index.to_string()),
                        )
                        .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                            if *checked {
                                this.split_ui.excluded.remove(&index);
                            } else {
                                this.split_ui.excluded.insert(index);
                            }
                            cx.notify();
                        })),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .truncate()
                                .when(!checked, |name| name.text_color(muted))
                                .child(split_part_stem(&prefix, index, total)),
                        )
                        .child(div().text_xs().text_color(muted).child(format!(
                            "{} – {}",
                            format_duration(seg.start_secs),
                            format_duration(seg.end_secs)
                        ))),
                )
                .child(
                    Button::new(("split-view", index))
                        .outline()
                        .small()
                        .label(tr(lang, "split.view"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.view_split_part(seg, window, cx);
                        })),
                )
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
        "split-folder",
        folders,
        app.split_ui
            .target_vault_id
            .or_else(|| snap.vaults.first().map(|v| v.id)),
        app.split_ui.open_dropdown == Some(SplitDropdown::Folder),
        |app, open| app.split_ui.open_dropdown = open.then_some(SplitDropdown::Folder),
        |app, id| app.split_ui.target_vault_id = Some(id),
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
        "split-category",
        categories,
        app.split_ui
            .target_category_id
            .or_else(|| snap.categories.first().map(|c| c.id)),
        app.split_ui.open_dropdown == Some(SplitDropdown::Category),
        |app, open| app.split_ui.open_dropdown = open.then_some(SplitDropdown::Category),
        |app, id| app.split_ui.target_category_id = Some(id),
        cx,
    );
    let generate_label = if busy {
        tr(lang, "proc.splitting").to_string()
    } else if chosen == 1 {
        tr(lang, "split.generate_one").to_string()
    } else {
        tr(lang, "split.generate").replace("{n}", &chosen.to_string())
    };

    studio_card(app, cx)
        .p_4()
        .gap_3()
        .when(!bench.stacked, |panel| panel.min_h(px(bench.height)))
        .child(
            v_flex()
                .child(
                    div()
                        .text_base()
                        .font_bold()
                        .child(tr(lang, "split.parts_title")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(tr(lang, "split.uncheck_hint")),
                ),
        )
        .child(
            v_flex()
                .w_full()
                .max_h(px((bench.height - bench.rem * 22.0).clamp(160.0, 700.0)))
                .overflow_y_scrollbar()
                .children(rows),
        )
        .child(labeled_field(
            tr(lang, "split.base_name"),
            Input::new(&app.split_ui.base_name_input),
            muted,
        ))
        .child(labeled_field(tr(lang, "edit.folder"), folder, muted))
        .child(labeled_field(tr(lang, "edit.category"), category, muted))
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
                            .child(tr(lang, "proc.splitting")),
                    ),
            )
        })
        .child(div().flex_1())
        .child(
            accent_button("btn-run-split60", accent, cx)
                .w_full()
                .h(px(44.))
                .disabled(busy || chosen == 0)
                .loading(busy)
                .label(generate_label)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.start_split60(window, cx);
                })),
        )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{chosen_parts, split_summary};
    use crate::domain::plan_60s_splits;
    use crate::i18n::Lang;

    #[test]
    fn unchecked_parts_are_left_out_of_the_selection() {
        let plan = plan_60s_splits(145.0).expect("2m25s splits");

        assert_eq!(chosen_parts(&plan, &BTreeSet::new()), [1, 2, 3]);
        assert_eq!(chosen_parts(&plan, &BTreeSet::from([2])), [1, 3]);
    }

    #[test]
    fn summary_spells_out_a_shorter_last_part() {
        let uneven = plan_60s_splits(145.0).expect("2m25s splits");
        let even = plan_60s_splits(120.0).expect("2m splits");

        assert_eq!(
            split_summary(Lang::En, &uneven),
            "3 parts: 2 of 60 s and the last one of 25 s"
        );
        assert_eq!(split_summary(Lang::En, &even), "2 parts of 60 s");
    }
}
