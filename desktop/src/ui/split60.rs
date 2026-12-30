use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::domain::{
    MediaAsset, SPLIT_CHUNK_SECS, SplitSegment, format_duration, plan_60s_splits,
    sanitize_filename, split_part_stem,
};
use crate::i18n::{Lang, tr};
use crate::media::filmstrip_index_at;
use crate::ui::DoClipApp;
use crate::ui::common::{PageId, size_label};
use crate::ui::components::{ButtonKind, Look, Tone};
use crate::ui::preview::{LocalPreview, video_frame};
use crate::ui::studio::{
    PickerState, aside_width, category_select, page_width, playlist_select, poster,
    render_controls, render_picker, render_source_strip,
};

pub struct Split60UiState {
    pub selected_asset_id: Option<i64>,
    pub local_file: Option<PathBuf>,
    /// Player info of `local_file`, to load it again after a generated part replaced it.
    pub local_preview: Option<LocalPreview>,
    pub local_duration: f64,
    pub picker: PickerState,
    pub base_name_input: Entity<InputState>,
    pub target_vault_id: Option<i64>,
    pub target_category_id: Option<i64>,
    /// 1-based parts the user unchecked.
    pub excluded: BTreeSet<usize>,
    /// Part being looped in the player.
    pub viewing_part: Option<usize>,
    /// The player is shown above the parts.
    pub watching: bool,
    pub generated_clips: Vec<MediaAsset>,
    pub busy: bool,
}

impl Split60UiState {
    pub fn new(lang: Lang, window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let base_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(tr(lang, "ui.split.base")));
        Self {
            selected_asset_id: None,
            local_file: None,
            local_preview: None,
            local_duration: 0.0,
            picker: PickerState::new(lang, window, cx),
            base_name_input,
            target_vault_id: None,
            target_category_id: None,
            excluded: BTreeSet::new(),
            viewing_part: None,
            watching: false,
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

/// A last part clearly shorter than the others is spelled out.
fn last_part_note(lang: Lang, segments: &[SplitSegment]) -> Option<String> {
    let last = segments
        .last()
        .filter(|seg| seg.duration_secs < SPLIT_CHUNK_SECS - 0.5)?;
    Some(tr(lang, "ui.split.last_short").replace("{n}", &format!("{:.0}", last.duration_secs)))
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
        self.split_ui.watching = true;
        self.play_source_at(segment.start_secs, window, cx);
    }
}

pub fn render_split60_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    if app.studio_source().is_none() || app.split_ui.picker.open {
        return render_picker(app, PageId::Split60, cx);
    }
    let look = app.look();
    let lang = app.lang;
    let duration = app.studio_source().map_or(0.0, |(_, duration)| duration);
    let segments = plan_60s_splits(duration).unwrap_or_default();
    let watching =
        (app.split_ui.watching || app.preview.playing) && app.preview.active_path().is_some();

    let gives = (!segments.is_empty())
        .then(|| tr(lang, "ui.split.gives").replace("{n}", &segments.len().to_string()));
    let whole = look
        .button(
            "split-full-video",
            ButtonKind::Quiet,
            Some(LucideIcon::Play),
            tr(lang, "ui.split.full_video"),
        )
        .on_click(cx.listener(|this, _, window, cx| {
            this.split_ui.viewing_part = None;
            this.split_ui.watching = true;
            this.play_source_at(0.0, window, cx);
        }));
    let player = watching.then(|| render_stage(app, cx));
    let parts = render_parts(app, &segments, cx);

    h_flex()
        .size_full()
        .items_start()
        .gap(look.px(16.0))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .gap(look.px(12.0))
                .child(render_source_strip(
                    app,
                    PageId::Split60,
                    gives,
                    vec![whole],
                    cx,
                ))
                .when(segments.is_empty(), |column| {
                    column.child(look.status_bar(Tone::Warning, tr(lang, "ui.split.short"), None))
                })
                .children(player)
                .child(parts),
        )
        .child(
            render_form(app, &segments, cx)
                .w(aside_width(app))
                .flex_shrink_0()
                .h_full(),
        )
}

/// The player of one part or of the whole video.
fn render_stage(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let viewing = app
        .split_ui
        .viewing_part
        .filter(|_| app.previewing_source());
    // Room for the parts stays under the player.
    let height = px((app.view().height * app.view().unit * 0.34).round());
    let title = viewing.map_or_else(
        || {
            app.preview
                .asset
                .as_ref()
                .map(|a| a.title.clone())
                .unwrap_or_default()
        },
        |index| tr(lang, "ui.split.viewing").replace("{n}", &index.to_string()),
    );

    v_flex()
        .w_full()
        .flex_shrink_0()
        .rounded(look.px(8.0))
        .overflow_hidden()
        .bg(gpui_kit::black())
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .gap(look.px(8.0))
                .px(look.px(12.0))
                .child(
                    look.text(text::SUPPORT, gpui_kit::white(), title)
                        .font_semibold()
                        .truncate(),
                )
                .child(
                    look.icon_button("split-close-player", tr(lang, "btn.close"), LucideIcon::X)
                        .on_click(cx.listener(|this, _, window, cx| {
                            if this.preview.playing {
                                this.toggle_video_play_pause(window, cx);
                            }
                            this.split_ui.watching = false;
                            this.split_ui.viewing_part = None;
                            cx.notify();
                        })),
                ),
        )
        .child(
            div()
                .id("split-stage")
                .w_full()
                .h(height)
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.toggle_video_play_pause(window, cx);
                }))
                .child(video_frame(&app.preview, lang)),
        )
        .child(render_controls(app, cx))
}

/// One part: its picture plays it, the box keeps it in or out.
fn part_tile(
    look: Look,
    lang: Lang,
    segment: SplitSegment,
    frame: Option<PathBuf>,
    width: Pixels,
    checked: bool,
    cx: &mut Context<DoClipApp>,
) -> Div {
    let ui = look.ui;
    let index = segment.index;
    let include = tr(lang, "ui.split.include").replace("{n}", &index.to_string());
    let part_label = tr(lang, "ui.split.part").replace("{n}", &index.to_string());
    let picture = div()
        .id(("split-tile", index))
        .role(accesskit::Role::Button)
        .aria_label(SharedString::from(part_label.clone()))
        .rounded(look.px(8.0))
        .border_2()
        .border_color(if checked { ui.accent } else { ui.line })
        .focus_visible(move |s| s.border_color(ui.text))
        .tab_index(0)
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.view_split_part(segment, window, cx);
        }))
        .child(
            poster(
                look,
                frame,
                LucideIcon::Film,
                width - px(4.0),
                Some(format!("{:.0} s", segment.duration_secs)),
            )
            .when(!checked, |picture| picture.opacity(0.4)),
        );
    let toggle = div()
        .absolute()
        .top(look.px(8.0))
        .left(look.px(8.0))
        .p(look.px(3.0))
        .rounded(look.px(4.0))
        .bg(ui.card)
        // A press on the box must not also play the part under it.
        .occlude()
        .child(
            look.checkbox(("split-part", index), "", checked)
                .accessibility_label(include)
                .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                    if *checked {
                        this.split_ui.excluded.remove(&index);
                    } else {
                        this.split_ui.excluded.insert(index);
                    }
                    cx.notify();
                })),
        );
    let ink = if checked { ui.text } else { ui.muted };

    v_flex()
        .w(width)
        .flex_shrink_0()
        .gap(look.px(4.0))
        .child(div().relative().child(picture).child(toggle))
        .child(
            h_flex()
                .justify_between()
                .child(
                    look.text(
                        text::SUPPORT,
                        ink,
                        tr(lang, "ui.split.part").replace("{n}", &index.to_string()),
                    )
                    .font_semibold(),
                )
                .child(look.text(text::LABEL, ui.muted, format_duration(segment.start_secs))),
        )
}

/// The grid of parts, and the clips just created under it.
fn render_parts(app: &DoClipApp, segments: &[SplitSegment], cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let source = app.studio_source();
    let path: Option<&Path> = source.as_ref().map(|(path, _)| path.as_path());
    let duration = source.as_ref().map_or(0.0, |(_, duration)| *duration);
    let chosen = chosen_parts(segments, &app.split_ui.excluded).len();
    let all_checked = chosen == segments.len();

    let gap = f32::from(look.px(12.0));
    let room = f32::from(page_width(app) - aside_width(app) - look.px(16.0 + 32.0 + 2.0));
    let columns = ((room + gap) / (f32::from(look.px(190.0)) + gap))
        .floor()
        .max(2.0);
    let tile_w = px(((room - gap * (columns - 1.0)) / columns).floor() - 1.0);

    let tiles = segments
        .iter()
        .map(|&seg| {
            let middle = seg.start_secs + seg.duration_secs / 2.0;
            let frame = app
                .filmstrip
                .frame(path, filmstrip_index_at(duration, middle));
            let checked = !app.split_ui.excluded.contains(&seg.index);
            part_tile(look, lang, seg, frame, tile_w, checked, cx)
        })
        .collect::<Vec<_>>();
    let count = tr(lang, "ui.split.marked")
        .replace("{n}", &chosen.to_string())
        .replace("{total}", &segments.len().to_string());
    let indexes: Vec<usize> = segments.iter().map(|seg| seg.index).collect();
    let generated = (!app.split_ui.generated_clips.is_empty()).then(|| render_generated(app, cx));

    let header = h_flex()
        .w_full()
        .flex_wrap()
        .justify_between()
        .gap(look.px(8.0))
        .child(
            h_flex()
                .gap(look.px(12.0))
                .child(
                    look.text(text::BODY, look.ui.text, tr(lang, "ui.split.parts_title"))
                        .font_bold(),
                )
                .child(look.text(text::SUPPORT, look.ui.muted, count)),
        )
        .child(
            look.button(
                "split-toggle-all",
                ButtonKind::Quiet,
                None,
                tr(
                    lang,
                    if all_checked {
                        "ui.split.none"
                    } else {
                        "ui.split.all"
                    },
                ),
            )
            .disabled(segments.is_empty())
            .on_click(cx.listener(move |this, _, _, cx| {
                if all_checked {
                    this.split_ui.excluded.extend(indexes.iter().copied());
                } else {
                    this.split_ui.excluded.clear();
                }
                cx.notify();
            })),
        );

    look.panel()
        .w_full()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .p(look.px(16.0))
        .gap(look.px(12.0))
        .child(header)
        .child(
            div().flex_1().min_h_0().child(
                v_flex()
                    .size_full()
                    .overflow_y_scrollbar()
                    .gap(look.px(16.0))
                    .child(
                        h_flex()
                            .w_full()
                            .flex_wrap()
                            .items_start()
                            .gap(look.px(12.0))
                            .children(tiles),
                    )
                    .children(generated),
            ),
        )
}

fn render_generated(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let rows = app
        .split_ui
        .generated_clips
        .iter()
        .map(|clip| {
            let watched = clip.clone();
            let meta = format!(
                "{} · {}",
                format_duration(clip.duration_secs),
                size_label(clip.size_bytes, lang)
            );
            look.row(("split-clip", clip.id.unsigned_abs()), false)
                .justify_between()
                .gap(look.px(10.0))
                .px(look.px(10.0))
                .py(look.px(6.0))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.split_ui.watching = true;
                    this.select_and_play_asset(watched.clone(), window, cx);
                }))
                .child(
                    v_flex()
                        .min_w_0()
                        .flex_1()
                        .child(
                            look.text(text::SUPPORT, look.ui.text, clip.file_name.clone())
                                .font_semibold()
                                .truncate(),
                        )
                        .child(look.text(text::LABEL, look.ui.muted, meta)),
                )
                .child(
                    gpui_kit::component::Icon::new(LucideIcon::Play)
                        .size(look.px(18.0))
                        .text_color(look.ui.muted),
                )
        })
        .collect::<Vec<_>>();

    v_flex()
        .w_full()
        .gap(look.px(4.0))
        .child(
            look.text(text::BODY, look.ui.text, tr(lang, "ui.split.new_list"))
                .font_bold(),
        )
        .children(rows)
}

/// The form of the new clips.
fn render_form(app: &DoClipApp, segments: &[SplitSegment], cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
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
    let names = tr(lang, "ui.split.names")
        .replace("{a}", &split_part_stem(&prefix, 1, total.max(1)))
        .replace("{b}", &split_part_stem(&prefix, 2, total.max(2)));

    let folder = playlist_select(
        app,
        "split-folder",
        app.split_ui
            .target_vault_id
            .or_else(|| snap.vaults.first().map(|v| v.id)),
        |app, id| app.split_ui.target_vault_id = Some(id),
        cx,
    );
    let category = category_select(
        app,
        "split-category",
        app.split_ui
            .target_category_id
            .or_else(|| snap.categories.first().map(|c| c.id)),
        |app, id| app.split_ui.target_category_id = Some(id),
        cx,
    );
    let label = if busy {
        tr(lang, "ui.split.splitting").to_string()
    } else if chosen == 1 {
        tr(lang, "ui.split.generate_one").to_string()
    } else {
        tr(lang, "ui.split.generate").replace("{n}", &chosen.to_string())
    };

    look.panel()
        .flex()
        .flex_col()
        .p(look.px(18.0))
        .gap(look.px(14.0))
        .child(
            look.text(text::SECTION, look.ui.text, tr(lang, "ui.split.new_clips"))
                .flex_shrink_0()
                .font_bold(),
        )
        .child(
            div().flex_1().min_h_0().child(
                v_flex()
                    .size_full()
                    .overflow_y_scrollbar()
                    .gap(look.px(14.0))
                    .child(look.field(
                        tr(lang, "ui.split.base_name"),
                        look.input(&app.split_ui.base_name_input, None),
                        Some(names.into()),
                    ))
                    .child(look.field(tr(lang, "ui.form.playlist"), folder, None))
                    .child(look.field(tr(lang, "ui.form.category"), category, None))
                    .children(
                        last_part_note(lang, segments)
                            .map(|note| look.status_bar(Tone::Info, note, None)),
                    ),
            ),
        )
        .child(
            look.button(
                "btn-run-split60",
                ButtonKind::Primary,
                Some(LucideIcon::Timer),
                label,
            )
            .w_full()
            .flex_shrink_0()
            .disabled(busy || chosen == 0)
            .loading(busy)
            .on_click(cx.listener(|this, _, window, cx| {
                this.start_split60(window, cx);
            })),
        )
        .child(app.mini_room())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{chosen_parts, last_part_note};
    use crate::domain::plan_60s_splits;
    use crate::i18n::Lang;

    #[test]
    fn unchecked_parts_are_left_out_of_the_selection() {
        let plan = plan_60s_splits(145.0).expect("2m25s splits");

        assert_eq!(chosen_parts(&plan, &BTreeSet::new()), [1, 2, 3]);
        assert_eq!(chosen_parts(&plan, &BTreeSet::from([2])), [1, 3]);
    }

    #[test]
    fn a_shorter_last_part_is_spelled_out() {
        let uneven = plan_60s_splits(145.0).expect("2m25s splits");
        let even = plan_60s_splits(120.0).expect("2m splits");

        assert_eq!(
            last_part_note(Lang::En, &uneven).as_deref(),
            Some("The last part has 25 seconds")
        );
        assert_eq!(last_part_note(Lang::En, &even), None);
    }
}
