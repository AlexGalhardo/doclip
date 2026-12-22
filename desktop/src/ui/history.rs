use std::path::Path;

use gpui_kit::component::button::Button;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    HistoryEntry, MediaAsset, MediaPlatform, SPLIT_CHUNK_SECS, format_bytes, format_duration,
};
use crate::i18n::{Lang, tr};
use crate::services::backend::reveal_in_explorer;
use crate::ui::DoClipApp;
use crate::ui::common::{PageId, highlight};
use crate::ui::preview::render_preview_panel;
use crate::ui::studio::{
    Workbench, accent_button, asset_poster, studio_card, studio_columns, thumbnail,
};

/// Filter column entries: history action (`all` keeps everything) and label key.
const HISTORY_FILTERS: &[(&str, &str)] = &[
    ("all", "history.f_all"),
    ("download_completed", "history.f_downloads"),
    ("video_edited", "history.f_edits"),
    ("video_split_60s", "history.f_splits"),
    ("audio_extracted_mp3", "history.f_audio"),
    ("upload_imported", "history.f_uploads"),
    ("vault_created", "history.f_folders"),
    ("category_created", "history.f_categories"),
    ("asset_renamed", "history.f_renames"),
    ("asset_moved", "history.f_moves"),
    ("asset_deleted", "history.f_deletions"),
];

#[must_use]
pub fn matches_filter(entry: &HistoryEntry, filter: &str) -> bool {
    filter == "all" || entry.action == filter
}

#[must_use]
pub fn matches_search(entry: &HistoryEntry, query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    needle.is_empty()
        || [&entry.title, &entry.details, &entry.source_url]
            .iter()
            .any(|field| field.to_lowercase().contains(&needle))
}

/// Splits a `dd/mm/yyyy HH:MM` timestamp into its date and time.
#[must_use]
pub fn date_and_time(created_at: &str) -> (&str, &str) {
    created_at.split_once(' ').unwrap_or((created_at, ""))
}

fn day_label<'a>(lang: Lang, date: &'a str, today: &str, yesterday: &str) -> &'a str {
    if date == today {
        tr(lang, "history.today")
    } else if date == yesterday {
        tr(lang, "history.yesterday")
    } else {
        date
    }
}

fn kind_label(lang: Lang, action: &str) -> &'static str {
    let key = match action {
        "download_completed" => "history.k_download",
        "video_edited" => "history.k_edit",
        "video_split_60s" => "history.k_split",
        "audio_extracted_mp3" => "history.k_audio",
        "upload_imported" => "history.k_upload",
        _ => HISTORY_FILTERS
            .iter()
            .find(|(code, _)| *code == action)
            .map_or("history.k_other", |&(_, key)| key),
    };
    tr(lang, key)
}

fn today_and_yesterday() -> (String, String) {
    let now = chrono::Local::now();
    let format = |date: chrono::DateTime<chrono::Local>| date.format("%d/%m/%Y").to_string();
    (format(now), format(now - chrono::Duration::days(1)))
}

fn is_audio(asset: &MediaAsset) -> bool {
    asset.format.eq_ignore_ascii_case("mp3")
}

fn platform_name(asset: &MediaAsset) -> Option<&'static str> {
    asset
        .platform
        .parse::<MediaPlatform>()
        .ok()
        .filter(|p| MediaPlatform::download_platforms().contains(p))
        .map(MediaPlatform::display_name)
}

impl DoClipApp {
    /// The library asset of a history entry, while its file still exists.
    fn history_asset(&self, entry: &HistoryEntry) -> Option<&MediaAsset> {
        entry
            .asset_id
            .filter(|_| entry.asset_exists)
            .and_then(|id| self.asset_by_id(id))
    }

    fn select_history_entry(&mut self, entry_id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.history_selected = Some(entry_id);
        let shown = self.preview.asset.as_ref().map(|a| a.id);
        let asset = self
            .history_entries
            .iter()
            .find(|e| e.id == entry_id)
            .and_then(|e| self.history_asset(e))
            .cloned();
        if asset.is_none() || asset.as_ref().map(|a| a.id) != shown {
            // The column is about to hide the player, so what is playing moves to the mini player.
            self.detach_session();
        }
        if let Some(asset) = asset
            && Some(asset.id) != shown
        {
            self.show_in_preview(asset, window);
        }
        cx.notify();
    }

    /// Selects the entry of the media already in the player, or else the newest one still on disk.
    pub(crate) fn select_default_history(&mut self, window: &mut Window) {
        let shown = self.preview.asset.as_ref().map(|a| a.id);
        let found = self.history_entries.iter().find_map(|entry| {
            let asset = self.history_asset(entry)?;
            (shown.is_none() || shown == Some(asset.id)).then(|| (entry.id, asset.clone()))
        });
        self.history_selected = found.as_ref().map(|(entry_id, _)| *entry_id);
        if shown.is_none()
            && let Some((_, asset)) = found
        {
            self.show_in_preview(asset, window);
        }
    }
}

pub fn render_history_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let bench = Workbench::of(app, 0.14);
    let filters = render_filters(app, bench, cx);
    let list = render_list(app, bench, cx);
    let preview = render_preview_column(app, bench, cx);
    studio_columns(bench, filters, list, preview)
}

fn render_filters(app: &DoClipApp, bench: Workbench, cx: &mut Context<DoClipApp>) -> Div {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let hover = cx.theme().foreground.opacity(0.06);
    let accent = highlight(app.accent, app.dark);

    let rows = HISTORY_FILTERS
        .iter()
        .map(|&(code, key)| {
            let active = app.history_filter == code;
            let count = app
                .history_entries
                .iter()
                .filter(|e| matches_filter(e, code))
                .count();
            h_flex()
                .id(format!("hist-filter-{code}"))
                .w_full()
                .justify_between()
                .items_center()
                .gap_2()
                .px_2p5()
                .py_1p5()
                .rounded_md()
                .cursor_pointer()
                .when(active, |row| row.bg(accent.soft).text_color(accent.color))
                .hover(move |s| if active { s } else { s.bg(hover) })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.history_filter = code.to_string();
                    cx.notify();
                }))
                .child(div().text_sm().truncate().child(tr(lang, key)))
                .child(div().text_xs().text_color(muted).child(count.to_string()))
        })
        .collect::<Vec<_>>();

    studio_card(app, cx)
        .w(px(bench.side_w))
        .flex_shrink_0()
        .when(!bench.stacked, |panel| panel.min_h(px(bench.height)))
        .child(
            div()
                .text_base()
                .font_bold()
                .child(tr(lang, "history.filter_title")),
        )
        .child(v_flex().w_full().gap_0p5().children(rows))
        .child(Input::new(&app.history_search))
        .child(
            Button::new("hist-refresh")
                .outline()
                .small()
                .label(tr(lang, "history.refresh"))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.reload_snapshot();
                    cx.notify();
                })),
        )
}

fn render_list(app: &DoClipApp, bench: Workbench, cx: &mut Context<DoClipApp>) -> Div {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let query = app.history_search.read(cx).value().to_string();
    let (today, yesterday) = today_and_yesterday();

    let mut items: Vec<AnyElement> = Vec::new();
    let mut last_date = "";
    for entry in app
        .history_entries
        .iter()
        .filter(|e| matches_filter(e, &app.history_filter) && matches_search(e, &query))
    {
        let (date, _) = date_and_time(&entry.created_at);
        if date != last_date {
            last_date = date;
            items.push(
                div()
                    .px_2()
                    .pt_1()
                    .text_sm()
                    .font_bold()
                    .text_color(muted)
                    .child(day_label(lang, date, &today, &yesterday).to_string())
                    .into_any_element(),
            );
        }
        items.push(render_row(app, entry, bench, cx));
    }
    if items.is_empty() {
        let key = if app.history_entries.is_empty() {
            "history.empty"
        } else {
            "history.no_match"
        };
        items.push(
            div()
                .p_6()
                .text_sm()
                .text_color(muted)
                .child(tr(lang, key))
                .into_any_element(),
        );
    }

    let height = if bench.stacked {
        bench.height * 0.72
    } else {
        bench.height
    };
    studio_card(app, cx).h(px(height)).child(
        v_flex()
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .gap_1p5()
            .children(items),
    )
}

fn render_row(
    app: &DoClipApp,
    entry: &HistoryEntry,
    bench: Workbench,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let surface = cx.theme().foreground.opacity(0.04);
    let accent = highlight(app.accent, app.dark);
    let entry_id = entry.id;
    let selected = app.history_selected == Some(entry_id);
    let asset = app.history_asset(entry);
    let kind = kind_label(lang, &entry.action);

    let meta = asset.map_or_else(
        || format!("{kind} · {}", entry.details),
        |asset| {
            let mut parts = vec![kind.to_string()];
            if entry.action == "download_completed"
                && let Some(platform) = platform_name(asset)
            {
                parts.push(platform.to_string());
            }
            parts.push(asset.vault_name.clone());
            parts.push(format_bytes(asset.size_bytes));
            parts.push(format_duration(asset.duration_secs));
            parts.join(" · ")
        },
    );
    let poster = thumbnail(asset.and_then(asset_poster), bench.rem * 7.5, None);
    let poster = match asset.map(|a| a.id) {
        Some(asset_id) => poster
            .id(format!("hist-play-{entry_id}"))
            .cursor_pointer()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(gpui_kit::white())
                    .child("▶"),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.history_selected = Some(entry_id);
                this.play_history_asset(asset_id, window, cx);
            }))
            .into_any_element(),
        None => poster.into_any_element(),
    };

    let link = (!entry.source_url.trim().is_empty()).then(|| entry.source_url.clone());
    let copied = tr(lang, "history.link_copied");
    let copy_button = link.map(|link| {
        Button::new(format!("hist-copy-link-{entry_id}"))
            .outline()
            .small()
            .label(tr(lang, "btn.copy_link"))
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(link.clone()));
                this.toast_success(copied, window, cx);
            }))
    });

    let actions = asset.map(|asset| {
        let asset_id = asset.id;
        let audio = is_audio(asset);
        let too_short = asset.duration_secs <= SPLIT_CHUNK_SECS;
        let path = asset.file_path.clone();
        [
            accent_button(format!("hist-edit-{entry_id}"), accent, cx)
                .small()
                .disabled(audio)
                .when(audio, |b| b.opacity(0.4))
                .label(tr(lang, "btn.edit"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_asset_in_editor(asset_id, PageId::EditVideo, window, cx);
                })),
            Button::new(format!("hist-cut-{entry_id}"))
                .outline()
                .small()
                .disabled(audio || too_short)
                .label(tr(lang, "history.cut60"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_asset_in_editor(asset_id, PageId::Split60, window, cx);
                })),
            Button::new(format!("hist-reveal-{entry_id}"))
                .outline()
                .small()
                .label(tr(lang, "btn.open_folder"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Err(err) = reveal_in_explorer(Path::new(&path)) {
                        this.toast_error(err, window, cx);
                    }
                })),
        ]
    });

    h_flex()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap_3()
        .p_2()
        .rounded_md()
        .border_1()
        .border_color(if selected {
            accent.color
        } else {
            gpui_kit::transparent_black()
        })
        .bg(if selected { accent.soft } else { surface })
        .child(poster)
        .child(
            v_flex()
                .id(format!("hist-select-{entry_id}"))
                .flex_1()
                .min_w(px(bench.rem * 12.0))
                .gap_1()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_history_entry(entry_id, window, cx);
                }))
                .child(
                    div()
                        .text_sm()
                        .font_bold()
                        .truncate()
                        .child(entry.title.clone()),
                )
                .child(div().text_xs().text_color(muted).truncate().child(meta)),
        )
        .child(
            h_flex()
                .flex_wrap()
                .gap_1p5()
                .children(actions.into_iter().flatten())
                .children(copy_button),
        )
        .into_any_element()
}

fn render_preview_column(app: &DoClipApp, bench: Workbench, cx: &mut Context<DoClipApp>) -> Div {
    let lang = app.lang;
    let muted = cx.theme().muted_foreground;
    let accent = highlight(app.accent, app.dark);
    let entry = app
        .history_entries
        .iter()
        .find(|e| app.history_selected == Some(e.id));
    let panel = studio_card(app, cx)
        .p_4()
        .gap_3()
        .when(!bench.stacked, |panel| panel.min_h(px(bench.height)))
        .child(
            div()
                .text_base()
                .font_bold()
                .child(tr(lang, "vault.col_preview")),
        );
    let Some(entry) = entry else {
        return panel.child(
            div()
                .text_sm()
                .text_color(muted)
                .child(tr(lang, "history.pick_preview")),
        );
    };

    let (today, yesterday) = today_and_yesterday();
    let (date, time) = date_and_time(&entry.created_at);
    let happened = format!(
        "{} · {} {time}",
        kind_label(lang, &entry.action),
        day_label(lang, date, &today, &yesterday)
    );
    let source_url = (!entry.source_url.is_empty()).then(|| entry.source_url.clone());
    let title = div().text_base().font_bold().child(entry.title.clone());
    let text = move |value: String| div().text_xs().text_color(muted).truncate().child(value);

    let Some(asset) = app.history_asset(entry) else {
        return panel
            .child(title)
            .child(text(happened))
            .child(text(entry.details.clone()))
            .children(source_url.map(text))
            .child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child(tr(lang, "history.gone")),
            );
    };

    let asset_id = asset.id;
    let audio = is_audio(asset);
    let too_short = asset.duration_secs <= SPLIT_CHUNK_SECS;
    let extracting = app.preview.extracting_mp3;
    let happened = match platform_name(asset) {
        Some(platform) => format!("{happened} · {platform}"),
        None => happened,
    };
    let folder = if audio { "audio" } else { "video" };
    let short_side = asset.width.min(asset.height);
    let resolution = if short_side > 0 {
        format!(" · {short_side}p")
    } else {
        String::new()
    };
    let facts = format!(
        "{} / {folder}{resolution} · {} · {}",
        asset.vault_name,
        format_bytes(asset.size_bytes),
        format_duration(asset.duration_secs)
    );
    let player = if app.preview.asset.as_ref().map(|a| a.id) == Some(asset_id) {
        render_preview_panel(app, cx).into_any_element()
    } else {
        thumbnail(asset_poster(asset), bench.panel_w.min(520.0) - 34.0, None).into_any_element()
    };

    panel
        .child(player)
        .child(title)
        .child(text(facts))
        .child(text(happened))
        .children(source_url.map(text))
        .when(!audio, |panel| {
            panel
                .child(
                    accent_button("hist-preview-edit", accent, cx)
                        .w_full()
                        .h(px(40.))
                        .label(tr(lang, "history.edit_this"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_asset_in_editor(asset_id, PageId::EditVideo, window, cx);
                        })),
                )
                .child(
                    Button::new("hist-preview-split")
                        .outline()
                        .w_full()
                        .disabled(too_short)
                        .label(tr(lang, "history.split_this"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_asset_in_editor(asset_id, PageId::Split60, window, cx);
                        })),
                )
                .child(
                    Button::new("hist-preview-mp3")
                        .outline()
                        .w_full()
                        .disabled(extracting)
                        .loading(extracting)
                        .label(tr(lang, "history.extract_mp3"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.extract_preview_audio_mp3(asset_id, window, cx);
                        })),
                )
        })
        .child(
            Button::new("hist-preview-in-folder")
                .outline()
                .w_full()
                .label(tr(lang, "btn.view_in_folder"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.view_history_asset_in_folder(asset_id, window, cx);
                })),
        )
        .child(
            Button::new("hist-close-preview")
                .outline()
                .w_full()
                .label(tr(lang, "btn.close"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.stop_preview(window, cx);
                    this.preview.clear();
                    this.history_selected = None;
                    cx.notify();
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::{date_and_time, day_label, matches_filter, matches_search};
    use crate::domain::HistoryEntry;
    use crate::i18n::Lang;

    fn entry(action: &str, title: &str, source_url: &str) -> HistoryEntry {
        HistoryEntry {
            id: 1,
            action: action.into(),
            entity_type: "asset".into(),
            title: title.into(),
            details: "platform=youtube".into(),
            source_url: source_url.into(),
            asset_id: None,
            vault_id: None,
            file_path: String::new(),
            asset_exists: false,
            created_at: "21/12/2026 19:42".into(),
        }
    }

    #[test]
    fn filters_by_action_and_searches_title_details_and_link() {
        let download = entry(
            "download_completed",
            "Boss_Clutch.mp4",
            "https://youtu.be/abc",
        );

        assert!(matches_filter(&download, "all"));
        assert!(matches_filter(&download, "download_completed"));
        assert!(!matches_filter(&download, "video_edited"));
        assert!(matches_search(&download, ""));
        assert!(matches_search(&download, " boss "));
        assert!(matches_search(&download, "youtu.be/ABC"));
        assert!(matches_search(&download, "platform=youtube"));
        assert!(!matches_search(&download, "meme"));
    }

    #[test]
    fn names_the_day_of_recent_entries() {
        let (date, time) = date_and_time("21/12/2026 19:42");
        assert_eq!((date, time), ("21/12/2026", "19:42"));

        let label = |date| day_label(Lang::En, date, "21/12/2026", "20/12/2026");
        assert_eq!(label(date), "Today");
        assert_eq!(label("20/12/2026"), "Yesterday");
        assert_eq!(label("01/11/2026"), "01/11/2026");
    }
}
