//! The History screen: what was downloaded, cut and organised, by day, with the chosen clip beside.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::domain::{HistoryEntry, MediaAsset, MediaPlatform, SPLIT_CHUNK_SECS, format_duration};
use crate::history_export::{self, HistoryExportFormat};
use crate::i18n::{Lang, tr};
use crate::ui::DoClipApp;
use crate::ui::common::{PageId, category_title, size_label};
use crate::ui::components::{ButtonKind, Look};
use crate::ui::library::{clip_menu, inside_row, kind_icon, render_clip_panel};
use crate::ui::studio::{asset_poster, poster};

/// The filter chips: what they keep and their label. `organisation` is everything that made no file.
const HISTORY_FILTERS: [(&str, &str); 7] = [
    ("all", "ui.history.all"),
    ("download_completed", "ui.history.downloads"),
    ("video_edited", "ui.history.edits"),
    ("video_split_60s", "ui.history.splits"),
    ("audio_extracted_mp3", "ui.history.audio"),
    ("upload_imported", "ui.history.uploads"),
    ("organisation", "ui.history.organisation"),
];

/// Whether an entry is a file that was made, not a change in the organisation.
fn is_media(entry: &HistoryEntry) -> bool {
    HISTORY_FILTERS
        .iter()
        .any(|(code, _)| *code == entry.action)
}

#[must_use]
pub fn matches_filter(entry: &HistoryEntry, filter: &str) -> bool {
    match filter {
        "all" => true,
        "organisation" => !is_media(entry),
        action => entry.action == action,
    }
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
        tr(lang, "ui.history.today")
    } else if date == yesterday {
        tr(lang, "ui.history.yesterday")
    } else {
        date
    }
}

fn today_and_yesterday() -> (String, String) {
    let now = chrono::Local::now();
    let format = |date: chrono::DateTime<chrono::Local>| date.format("%d/%m/%Y").to_string();
    (format(now), format(now - chrono::Duration::days(1)))
}

/// Actions told in one line when several happen in a row, with the sentence for one and for many.
fn grouped_keys(action: &str) -> Option<&'static str> {
    match action {
        "vault_created" => Some("ui.history.e_vault_created_many"),
        "vault_cover_updated" => Some("ui.history.e_vault_cover_updated_many"),
        "category_created" => Some("ui.history.e_category_created_many"),
        _ => None,
    }
}

/// Joins the runs of the same grouped action of the same day; every other entry is a row alone.
fn rows_of<'a>(entries: &[&'a HistoryEntry]) -> Vec<Vec<&'a HistoryEntry>> {
    let mut rows: Vec<Vec<&'a HistoryEntry>> = Vec::new();
    for &entry in entries {
        if grouped_keys(&entry.action).is_some()
            && let Some(row) = rows.last_mut()
            && row[0].action == entry.action
            && date_and_time(&row[0].created_at).0 == date_and_time(&entry.created_at).0
        {
            row.push(entry);
            continue;
        }
        rows.push(vec![entry]);
    }
    rows
}

/// The sentence and the icon of a change in the organisation.
fn event_look(action: &str) -> Option<(&'static str, LucideIcon)> {
    Some(match action {
        "vault_created" => ("ui.history.e_vault_created", LucideIcon::Folder),
        "vault_updated" => ("ui.history.e_vault_updated", LucideIcon::Folder),
        "vault_deleted" => ("ui.history.e_vault_deleted", LucideIcon::Folder),
        "vault_cover_updated" => ("ui.history.e_vault_cover_updated", LucideIcon::Folder),
        "vault_cover_removed" => ("ui.history.e_vault_cover_removed", LucideIcon::Folder),
        "vault_assets_moved" => ("ui.history.e_vault_assets_moved", LucideIcon::ArrowRight),
        "category_created" => ("ui.history.e_category_created", LucideIcon::Tag),
        "category_updated" => ("ui.history.e_category_updated", LucideIcon::Tag),
        "category_deleted" => ("ui.history.e_category_deleted", LucideIcon::Tag),
        "category_assets_moved" => ("ui.history.e_category_assets_moved", LucideIcon::ArrowRight),
        "asset_moved" => ("ui.history.e_asset_moved", LucideIcon::ArrowRight),
        "asset_renamed" => ("ui.history.e_asset_renamed", LucideIcon::Pencil),
        "asset_deleted" => ("ui.history.e_asset_deleted", LucideIcon::Trash),
        "media_compressed" => ("ui.history.e_media_compressed", LucideIcon::FileArchive),
        "user_registered" => ("ui.history.e_user_registered", LucideIcon::ShieldCheck),
        "password_reset_backup_code" => (
            "ui.history.e_password_reset_backup_code",
            LucideIcon::ShieldCheck,
        ),
        "totp_enabled" => ("ui.history.e_totp_enabled", LucideIcon::ShieldCheck),
        "totp_disabled" => ("ui.history.e_totp_disabled", LucideIcon::ShieldCheck),
        _ => return None,
    })
}

/// The playlist a file was in when the entry was written: `<playlist>/<video|audio>/<file>`.
fn playlist_of_path(path: &str) -> &str {
    path.rsplit(['/', '\\']).nth(2).unwrap_or_default()
}

/// A file name without its extension.
fn stem(name: &str) -> &str {
    name.rsplit_once('.')
        .filter(|(_, ext)| (2..=4).contains(&ext.len()) && ext.chars().all(char::is_alphanumeric))
        .map_or(name, |(stem, _)| stem)
}

/// What the entry is about, written as the rest of the app writes it.
fn entry_name(entry: &HistoryEntry) -> String {
    match entry.entity_type.as_str() {
        "asset" => stem(&entry.title).to_string(),
        "category" => category_title(&entry.title),
        _ => entry.title.clone(),
    }
}

fn event_text(lang: Lang, row: &[&HistoryEntry]) -> String {
    let first = row[0];
    if row.len() > 1
        && let Some(many) = grouped_keys(&first.action)
    {
        let names = row
            .iter()
            .map(|e| entry_name(e))
            .collect::<Vec<_>>()
            .join(", ");
        return tr(lang, many)
            .replace("{n}", &row.len().to_string())
            .replace("{names}", &names);
    }
    let name = entry_name(first);
    match event_look(&first.action) {
        Some((key, _)) => tr(lang, key)
            .replace("{name}", &name)
            .replace("{playlist}", playlist_of_path(&first.file_path)),
        None => format!("{}: {name}", tr(lang, "history.k_other")),
    }
}

/// What made the file, where it is and how big it is.
fn media_text(lang: Lang, entry: &HistoryEntry, asset: Option<&MediaAsset>) -> String {
    let platform = asset
        .map(|a| a.platform.as_str())
        .or_else(|| entry.details.split_once("platform=").map(|(_, rest)| rest))
        .and_then(|name| {
            name.split_whitespace()
                .next()?
                .parse::<MediaPlatform>()
                .ok()
        })
        .filter(|p| p.is_remote());
    let kind = match entry.action.as_str() {
        "download_completed" => platform.map_or_else(
            || tr(lang, "ui.history.r_download").to_string(),
            |p| tr(lang, "ui.history.from_site").replace("{site}", p.display_name()),
        ),
        "video_edited" => asset.map_or_else(
            || tr(lang, "ui.history.r_edit").to_string(),
            |a| tr(lang, "ui.history.r_cut").replace("{time}", &format_duration(a.duration_secs)),
        ),
        "video_split_60s" => tr(lang, "ui.history.r_split").to_string(),
        "audio_extracted_mp3" => tr(lang, "ui.history.r_audio").to_string(),
        _ => tr(lang, "ui.history.r_upload").to_string(),
    };
    let playlist = asset.map_or_else(
        || playlist_of_path(&entry.file_path).to_string(),
        |a| a.vault_name.clone(),
    );
    let size = asset.map_or_else(
        || tr(lang, "ui.history.gone_short").to_string(),
        |a| size_label(a.size_bytes, lang),
    );
    [kind, playlist, size]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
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

pub fn render_history_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let query = app.history_search.read(cx).value().to_string();
    let shown: Vec<&HistoryEntry> = app
        .history_entries
        .iter()
        .filter(|e| matches_filter(e, &app.history_filter) && matches_search(e, &query))
        .collect();

    let chips = HISTORY_FILTERS
        .iter()
        .map(|&(code, key)| {
            let count = app
                .history_entries
                .iter()
                .filter(|e| matches_filter(e, code))
                .count();
            look.chip(
                ElementId::from(SharedString::from(format!("hist-filter-{code}"))),
                format!("{}  {count}", tr(lang, key)),
                app.history_filter == code,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.history_filter = code.to_string();
                cx.notify();
            }))
        })
        .collect::<Vec<_>>();

    let view = cx.entity();
    let export_btn = look
        .button(
            "hist-export",
            ButtonKind::Secondary,
            Some(LucideIcon::Download),
            tr(lang, "ui.history.export"),
        )
        .dropdown_menu_with_anchor(Anchor::TopRight, move |mut menu, _, _| {
            for fmt in HistoryExportFormat::ALL {
                let label = format!("{} (.{})", fmt.label(), fmt.extension());
                menu = menu.item(look.menu_item(
                    label,
                    LucideIcon::FileText,
                    &view,
                    move |this: &mut DoClipApp, window, cx| {
                        export_history_dialog(this, fmt, window, cx);
                    },
                ));
            }
            menu
        });

    let search = h_flex()
        .flex_1()
        .min_w(look.px(260.0))
        .justify_end()
        .gap(look.px(8.0))
        .child(
            div()
                .flex_1()
                .max_w(look.px(280.0))
                .child(look.input(&app.history_search, Some(LucideIcon::Search))),
        )
        .child(export_btn)
        .child(
            look.icon_button(
                "hist-refresh",
                tr(lang, "ui.history.refresh"),
                LucideIcon::RefreshCw,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.reload_snapshot();
                cx.notify();
            })),
        );

    let (today, yesterday) = today_and_yesterday();
    let mut items: Vec<AnyElement> = Vec::new();
    let mut last_date = "";
    for row in rows_of(&shown) {
        let first = row[0];
        let (date, _) = date_and_time(&first.created_at);
        if date != last_date {
            last_date = date;
            items.push(
                look.text(
                    text::SUPPORT,
                    look.ui.muted,
                    day_label(lang, date, &today, &yesterday).to_string(),
                )
                .px(look.px(12.0))
                .pt(look.px(10.0))
                .pb(look.px(4.0))
                .font_bold()
                .into_any_element(),
            );
        }
        items.push(if is_media(first) {
            media_row(app, first, cx)
        } else {
            event_row(app, &row, cx)
        });
    }
    if items.is_empty() {
        let key = if app.history_entries.is_empty() {
            "ui.history.empty"
        } else {
            "ui.history.no_match"
        };
        items.push(
            look.text(text::BODY, look.ui.muted, tr(lang, key))
                .p(look.px(20.0))
                .into_any_element(),
        );
    }

    // The clips of the list, in the order shown: what the player steps through.
    let listed: Vec<usize> = shown
        .iter()
        .filter_map(|entry| {
            let id = app.history_asset(entry)?.id;
            app.snapshot.assets.iter().position(|a| a.id == id)
        })
        .collect();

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
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .gap(look.px(8.0))
                        .children(chips)
                        .child(search),
                )
                .child(
                    look.panel().w_full().flex_1().min_h_0().child(
                        v_flex()
                            .size_full()
                            .overflow_y_scrollbar()
                            .p(look.px(8.0))
                            .gap(look.px(2.0))
                            .children(items)
                            .child(app.mini_room()),
                    ),
                ),
        )
        .child(render_chosen(app, &listed, cx))
}

/// Opens a native Save dialog on a worker thread and writes the currently filtered history.
fn export_history_dialog(
    app: &mut DoClipApp,
    format: HistoryExportFormat,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    let query = app.history_search.read(cx).value().to_string();
    let filtered: Vec<HistoryEntry> = app
        .history_entries
        .iter()
        .filter(|entry| matches_filter(entry, &app.history_filter) && matches_search(entry, &query))
        .cloned()
        .collect();
    let assets = app.snapshot.assets.clone();
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let exported_at = chrono::Local::now().format("%d/%m/%Y %H:%M").to_string();
    let default_name = format.default_filename(&stamp);
    let ext = format.extension();
    let label = format.label();
    let title = format!("{} (.{ext})", tr(app.lang, "ui.history.export"));

    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("doclip-export-history".into())
        .spawn(move || {
            let picked = rfd::FileDialog::new()
                .set_title(&title)
                .set_file_name(&default_name)
                .add_filter(label, &[ext])
                .save_file();
            let _ = tx.send(picked);
        })
        .ok();

    cx.spawn_in(window, async move |this, cx| {
        let outcome = cx
            .background_executor()
            .spawn(async move {
                let path = rx.recv().ok().flatten()?;
                let rows = history_export::build_export_rows(&filtered, &assets);
                let bytes = history_export::export_history_bytes(&rows, format, &exported_at);
                let res = std::fs::write(&path, bytes)
                    .map(|()| path.display().to_string())
                    .map_err(|err| format!("Failed to save history export: {err}"));
                Some(res)
            })
            .await;

        let Some(result) = outcome else {
            return;
        };
        let _ = this.update_in(cx, |app, window, cx| match result {
            Ok(saved_path) => {
                let msg = tr(app.lang, "ui.history.exported").replace("{path}", &saved_path);
                app.toast_success(msg, window, cx);
            }
            Err(err) => app.toast_error(err, window, cx),
        });
    })
    .detach();
}

fn time_cell(look: Look, entry: &HistoryEntry) -> Div {
    look.text(
        text::LABEL,
        look.ui.dim,
        date_and_time(&entry.created_at).1.to_string(),
    )
    .w(look.px(48.0))
    .flex_shrink_0()
    .text_right()
}

/// A file that was made: its poster plays it, the row chooses it.
fn media_row(app: &DoClipApp, entry: &HistoryEntry, cx: &mut Context<DoClipApp>) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let entry_id = entry.id;
    let key = entry_id.unsigned_abs();
    let selected = app.history_selected == Some(entry_id);
    let asset = app.history_asset(entry);
    let title = asset.map_or_else(|| stem(&entry.title).to_string(), |a| a.title.clone());

    let picture = poster(
        look,
        asset.and_then(asset_poster),
        asset.map_or(LucideIcon::Film, kind_icon),
        look.px(108.0),
        None,
    );
    let picture = match asset.map(|a| a.id) {
        Some(asset_id) => inside_row()
            .id(("hist-play", key))
            .cursor_pointer()
            .child(picture)
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.history_selected = Some(entry_id);
                this.play_history_asset(asset_id, window, cx);
            }))
            .into_any_element(),
        None => picture.into_any_element(),
    };

    let link = (!entry.source_url.trim().is_empty()).then(|| entry.source_url.clone());
    let actions = asset.map(|asset| {
        let asset_id = asset.id;
        let video = asset.is_video();
        let long = asset.duration_secs > SPLIT_CHUNK_SECS;
        let view = cx.entity();
        let menu_asset = asset.clone();
        let can_delete = app.session_delete_enabled;
        let link = link.clone();
        let more = look
            .icon_button(
                ("hist-more", key),
                tr(lang, "ui.history.more").replace("{name}", &asset.title),
                LucideIcon::Ellipsis,
            )
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                let mut menu = clip_menu(menu, look, &view, lang, &menu_asset, can_delete).item(
                    look.menu_item(
                        tr(lang, "ui.dl.show_in_library"),
                        LucideIcon::Library,
                        &view,
                        move |this: &mut DoClipApp, window, cx| {
                            this.view_history_asset_in_folder(asset_id, window, cx);
                        },
                    ),
                );
                if let Some(link) = link.clone() {
                    menu = menu.item(look.menu_item(
                        tr(lang, "ui.clip.copy_link"),
                        LucideIcon::Link,
                        &view,
                        move |this: &mut DoClipApp, window, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(link.clone()));
                            this.toast_success(tr(this.lang, "ui.clip.link_copied"), window, cx);
                        },
                    ));
                }
                menu
            });
        inside_row()
            .flex()
            .gap(look.px(8.0))
            .when(video && selected, |row| {
                row.child(
                    look.button(
                        ("hist-edit", key),
                        ButtonKind::Secondary,
                        Some(LucideIcon::Scissors),
                        tr(lang, "ui.clip.edit"),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_asset_in_editor(asset_id, PageId::EditVideo, window, cx);
                    })),
                )
                .when(long, |row| {
                    row.child(
                        look.button(
                            ("hist-cut", key),
                            ButtonKind::Secondary,
                            Some(LucideIcon::Timer),
                            "60 s",
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.open_asset_in_editor(asset_id, PageId::Split60, window, cx);
                            },
                        )),
                    )
                })
            })
            .child(more)
    });

    look.row(("hist-row", key), selected)
        .flex_shrink_0()
        .gap(look.px(16.0))
        .p(look.px(8.0))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.select_history_entry(entry_id, window, cx);
        }))
        .child(picture)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    look.text(text::BODY, look.ui.text, title)
                        .font_semibold()
                        .truncate(),
                )
                .child(
                    look.text(text::SUPPORT, look.ui.muted, media_text(lang, entry, asset))
                        .truncate(),
                ),
        )
        .children(actions)
        .child(time_cell(look, entry))
        .into_any_element()
}

/// Changes in the organisation, told in one line.
fn event_row(app: &DoClipApp, row: &[&HistoryEntry], cx: &mut Context<DoClipApp>) -> AnyElement {
    let look = app.look();
    let first = row[0];
    let entry_id = first.id;
    let selected = app.history_selected == Some(entry_id);
    let icon = event_look(&first.action).map_or(LucideIcon::Folder, |(_, icon)| icon);
    look.row(("hist-row", entry_id.unsigned_abs()), selected)
        .flex_shrink_0()
        .min_h(look.px(44.0))
        .gap(look.px(16.0))
        .px(look.px(8.0))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.select_history_entry(entry_id, window, cx);
        }))
        .child(
            div().w(look.px(108.0)).flex().justify_center().child(
                Icon::new(icon)
                    .size(look.px(20.0))
                    .text_color(look.ui.muted),
            ),
        )
        .child(
            look.text(text::SUPPORT, look.ui.muted, event_text(app.lang, row))
                .flex_1()
                .truncate(),
        )
        .child(time_cell(look, first))
        .into_any_element()
}

/// Beside the list: the chosen clip with its player, or what is still known about a gone one.
fn render_chosen(app: &DoClipApp, listed: &[usize], cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let entry = app
        .history_entries
        .iter()
        .find(|e| app.history_selected == Some(e.id));
    let asset = entry.and_then(|e| app.history_asset(e));
    if asset.is_some_and(|a| app.preview.asset.as_ref().is_some_and(|p| p.id == a.id)) {
        return render_clip_panel(app, listed, cx);
    }

    let panel = look
        .panel()
        .w(look.px(app.view().aside))
        .flex_shrink_0()
        .h_full()
        .flex()
        .flex_col()
        .p(look.px(20.0))
        .gap(look.px(10.0));
    let Some(entry) = entry.filter(|_| asset.is_none()) else {
        return panel.items_center().justify_center().child(look.text(
            text::BODY,
            look.ui.muted,
            tr(lang, "ui.history.pick_preview"),
        ));
    };

    let (today, yesterday) = today_and_yesterday();
    let (date, time) = date_and_time(&entry.created_at);
    let happened = format!("{} {time}", day_label(lang, date, &today, &yesterday));
    let source = (!entry.source_url.is_empty()).then(|| {
        let url = entry.source_url.clone();
        h_flex()
            .w_full()
            .gap(look.px(8.0))
            .child(
                look.text(text::SUPPORT, look.ui.text, url.clone())
                    .flex_1()
                    .truncate(),
            )
            .child(
                look.icon_button(
                    "hist-gone-link",
                    tr(lang, "ui.clip.copy_link"),
                    LucideIcon::Copy,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(url.clone()));
                    this.toast_success(tr(this.lang, "ui.clip.link_copied"), window, cx);
                })),
            )
    });
    panel
        .child(
            look.text(text::SECTION, look.ui.text, entry_name(entry))
                .font_bold(),
        )
        .child(look.text(text::SUPPORT, look.ui.muted, happened))
        // Only a file that was made can be gone; a change in the organisation is complete.
        .when(is_media(entry), |panel| {
            panel.child(look.text(text::SUPPORT, look.ui.muted, tr(lang, "ui.history.gone")))
        })
        .children(source)
}

#[cfg(test)]
mod tests {
    use super::{
        date_and_time, day_label, event_text, matches_filter, matches_search, media_text, rows_of,
    };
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
    fn organisation_is_everything_that_made_no_file() {
        let folder = entry("vault_created", "games", "");
        let download = entry("download_completed", "Boss.mp4", "");

        assert!(matches_filter(&folder, "organisation"));
        assert!(!matches_filter(&download, "organisation"));
    }

    #[test]
    fn a_run_of_new_playlists_is_told_in_one_line() {
        let games = entry("vault_created", "games", "");
        let memes = entry("vault_created", "memes", "");
        let moved = entry("asset_moved", "boss.mp4", "");
        let mut older = entry("vault_created", "old", "");
        older.created_at = "20/12/2026 08:00".into();

        let rows = rows_of(&[&games, &memes, &older, &moved, &moved]);
        let sizes: Vec<usize> = rows.iter().map(Vec::len).collect();

        assert_eq!(sizes, [2, 1, 1, 1]);
        let line = event_text(Lang::En, &rows[0]);
        assert!(
            line.contains('2') && line.contains("games, memes"),
            "{line}"
        );
    }

    #[test]
    fn a_gone_file_still_says_where_it_was() {
        let mut gone = entry("video_edited", "boss_edit.mp4", "");
        gone.file_path = "D:/clips/exports/games/video/boss_edit.mp4".into();

        let line = media_text(Lang::En, &gone, None);

        assert!(line.contains("games"), "{line}");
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
