use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    CATEGORY_COLOR_PALETTE, MAX_CATEGORIES, MediaAsset, format_bytes, format_duration,
    vault_folder_to_category_name,
};
use crate::i18n::tr;
use crate::ui::DoClipApp;
use crate::ui::common::{Highlight, highlight, indigo_soft, parse_hex_color};
use crate::ui::modals::{ActiveModal, ManageTab};
use crate::ui::preview::render_preview_panel;

/// UI state for the Spotify-style Library (`Biblioteca`) screen.
/// Live video/audio preview stays ALWAYS ON by default in the right panel.
pub struct LibraryUiState {
    pub search_input: Entity<InputState>,
    /// `None` means "All Playlists" (every folder in `exports/`); `Some(id)` selects one playlist folder.
    pub selected_vault_id: Option<i64>,
    pub selected_category_id: Option<i64>,
    /// `"all"`, `"mp4"`, or `"mp3"`.
    pub format_filter: String,
}

impl LibraryUiState {
    pub fn new(window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter tracks in playlist..."));
        Self {
            search_input,
            selected_vault_id: None,
            selected_category_id: None,
            format_filter: "all".into(),
        }
    }
}

fn playlist_monogram(name: &str) -> String {
    let leaf = name.rsplit('/').next().unwrap_or(name);
    let chars: String = leaf
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(2)
        .collect();
    if chars.is_empty() {
        "PL".to_string()
    } else {
        chars.to_ascii_uppercase()
    }
}

fn playlist_accent_hex<'a>(
    vault_name: &str,
    idx: usize,
    categories: &'a [crate::domain::Category],
) -> &'a str {
    let linked = vault_folder_to_category_name(vault_name);
    categories
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(&linked))
        .map(|c| c.color.as_str())
        .unwrap_or_else(|| CATEGORY_COLOR_PALETTE[idx % CATEGORY_COLOR_PALETTE.len()])
}

/// Opens a native image picker on a dedicated OS thread (preventing Win32 COM re-entrancy crashes
/// inside GPUI) and imports a validated cover/logo image for the given playlist.
pub fn pick_and_import_playlist_cover(
    app: &mut DoClipApp,
    vault_id: i64,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("doclip-pick-playlist-cover".into())
        .spawn(move || {
            let picked = rfd::FileDialog::new()
                .set_title("Import Playlist Cover (PNG / JPG / WebP · ideal 512×512 square)")
                .add_filter("Playlist Cover Image", &["png", "jpg", "jpeg", "webp"])
                .pick_file();
            let _ = tx.send(picked);
        })
        .ok();

    let backend = app.backend.clone();
    cx.spawn_in(window, async move |this, cx| {
        let outcome = cx
            .background_executor()
            .spawn(async move {
                let path = rx.recv().ok().flatten()?;
                Some(backend.set_vault_cover_from_file(vault_id, &path))
            })
            .await;

        let Some(result) = outcome else {
            return;
        };
        let _ = this.update_in(cx, |app, window, cx| match result {
            Ok((vault, info)) => {
                app.reload_snapshot();
                app.toast_success(
                    format!(
                        "Cover updated for '{}': {}×{} .{}",
                        vault.name,
                        info.width,
                        info.height,
                        info.format.extension()
                    ),
                    window,
                    cx,
                );
            }
            Err(err) => app.toast_error(err, window, cx),
        });
    })
    .detach();
}

/// Opens a native media picker on a dedicated OS thread (fixing the Win32 COM / GPUI crash)
/// and imports + auto-compresses local videos or audios asynchronously in the background into
/// the active playlist (or `exports/outros/` when no playlist is selected), enforcing `<= 2 h`.
pub fn pick_and_upload_media(
    app: &mut DoClipApp,
    vault_id: Option<i64>,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    if app.uploading_media {
        app.toast_warning("An upload is already in progress...", window, cx);
        return;
    }

    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("doclip-pick-upload-media".into())
        .spawn(move || {
            let picked = rfd::FileDialog::new()
                .set_title("Upload Video or Audio (max 2 h · auto-compressed)")
                .add_filter(
                    "Videos & Audios",
                    &[
                        "mp4", "mov", "mkv", "webm", "avi", "m4v", "flv", "wmv", "mp3", "wav",
                        "m4a", "ogg", "flac", "aac", "opus",
                    ],
                )
                .pick_file();
            let _ = tx.send(picked);
        })
        .ok();

    let backend = app.backend.clone();
    cx.spawn_in(window, async move |this, cx| {
        let picked = cx
            .background_executor()
            .spawn(async move { rx.recv().ok().flatten() })
            .await;
        let Some(path) = picked else {
            return;
        };

        let _ = this.update_in(cx, |app, window, cx| {
            app.uploading_media = true;
            app.toast_success("Uploading & compressing media in background...", window, cx);
        });

        let result = cx
            .background_executor()
            .spawn(async move { backend.import_local_media(&path, None, vault_id, None) })
            .await;

        let _ = this.update_in(cx, |app, window, cx| {
            app.uploading_media = false;
            match result {
                Ok(asset) => {
                    app.reload_snapshot();
                    app.toast_success(
                        format!(
                            "Uploaded '{}' to exports/{}/ ({}{}).",
                            asset.file_name,
                            asset.vault_name,
                            format_bytes(asset.size_bytes),
                            if asset.compressed {
                                " · ✓ Compressed"
                            } else {
                                ""
                            }
                        ),
                        window,
                        cx,
                    );
                    app.select_and_play_asset(asset, window, cx);
                }
                Err(err) => app.toast_error(err, window, cx),
            }
            cx.notify();
        });
    })
    .detach();
}

/// Runs batch FFmpeg compression on all uncompressed `.mp4` and `.mp3` items in the selected playlist
/// (or entire library when `None`), skipping already-compressed assets.
pub fn run_batch_compress_media(
    app: &mut DoClipApp,
    vault_id: Option<i64>,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    if app.compressing_media {
        app.toast_warning("Compression is already running...", window, cx);
        return;
    }
    let pending = app
        .snapshot
        .assets
        .iter()
        .filter(|a| vault_id.is_none_or(|vid| a.vault_id == vid) && !a.compressed)
        .count();
    if pending == 0 {
        app.toast_success(
            "All videos and .mp3 audios here are already compressed ✓",
            window,
            cx,
        );
        return;
    }

    app.compressing_media = true;
    app.toast_success(
        format!("Compressing {pending} uncompressed file(s) with FFmpeg..."),
        window,
        cx,
    );
    let backend = app.backend.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let res = backend.compress_uncompressed_assets(vault_id);
        let _ = tx.send(res);
    });

    cx.spawn_in(window, async move |this, cx| {
        loop {
            if let Ok(result) = rx.try_recv() {
                let _ = this.update_in(cx, |app, window, cx| {
                    app.compressing_media = false;
                    app.reload_snapshot();
                    match result {
                        Ok(s) => app.toast_success(
                            format!(
                                "Compressed {} item(s) · Saved {} (skipped {} already ✓).",
                                s.compressed_count,
                                format_bytes(s.saved_bytes),
                                s.skipped_already_compressed
                            ),
                            window,
                            cx,
                        ),
                        Err(err) => app.toast_error(err, window, cx),
                    }
                    cx.notify();
                });
                break;
            }
            cx.background_executor()
                .timer(std::time::Duration::from_millis(200))
                .await;
        }
    })
    .detach();
}

/// Keeps the always-on right Preview panel synchronized with the current Library filter selection.
/// If the active preview asset is absent or no longer matches the filtered playlist/category/format,
/// loads the first matching track into the preview stage (without forcing audio autoplay).
fn sync_library_preview(app: &mut DoClipApp, window: &mut Window, cx: &mut Context<DoClipApp>) {
    let search_q = app
        .library_ui
        .search_input
        .read(cx)
        .value()
        .to_string()
        .trim()
        .to_ascii_lowercase();
    let matching: Vec<MediaAsset> = app
        .snapshot
        .assets
        .iter()
        .filter(|a| {
            let vault_ok = app
                .library_ui
                .selected_vault_id
                .is_none_or(|vid| a.vault_id == vid);
            let cat_ok = app
                .library_ui
                .selected_category_id
                .is_none_or(|cid| a.category_id == Some(cid));
            let fmt_ok = match app.library_ui.format_filter.as_str() {
                "mp4" => !a.format.eq_ignore_ascii_case("mp3"),
                "mp3" => a.format.eq_ignore_ascii_case("mp3"),
                _ => true,
            };
            let q_ok = search_q.is_empty()
                || a.title.to_ascii_lowercase().contains(&search_q)
                || a.file_name.to_ascii_lowercase().contains(&search_q)
                || a.category_name.to_ascii_lowercase().contains(&search_q);
            vault_ok && cat_ok && fmt_ok && q_ok
        })
        .cloned()
        .collect();

    let cur_still_matches = app
        .preview
        .asset
        .as_ref()
        .is_some_and(|cur| matching.iter().any(|m| m.id == cur.id));
    if !cur_still_matches && let Some(first) = matching.into_iter().next() {
        app.detach_session();
        app.show_in_preview(first, window);
    }
}

/// Applies the format filter (`"all"`, `"mp4"`, `"mp3"`) in Library. If a previously selected
/// category hides every item of the chosen format inside the active playlist, clears the stale
/// category filter automatically so items remain immediately visible and previewable.
fn apply_library_format_filter(
    app: &mut DoClipApp,
    fmt: &str,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    app.library_ui.format_filter = fmt.to_string();
    if let Some(cid) = app.library_ui.selected_category_id {
        let has_match = app.snapshot.assets.iter().any(|a| {
            let vault_ok = app
                .library_ui
                .selected_vault_id
                .is_none_or(|vid| a.vault_id == vid);
            let fmt_ok = match fmt {
                "mp4" => !a.format.eq_ignore_ascii_case("mp3"),
                "mp3" => a.format.eq_ignore_ascii_case("mp3"),
                _ => true,
            };
            vault_ok && a.category_id == Some(cid) && fmt_ok
        });
        if !has_match {
            app.library_ui.selected_category_id = None;
        }
    }
    sync_library_preview(app, window, cx);
    cx.notify();
}

/// Removes a playlist's custom cover image and reverts to the default monogram tile.
pub fn clear_playlist_cover(
    app: &mut DoClipApp,
    vault_id: i64,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    match app.backend.clear_vault_cover(vault_id) {
        Ok(()) => {
            app.reload_snapshot();
            app.toast_success("Playlist cover reverted to default.", window, cx);
        }
        Err(err) => app.toast_error(err, window, cx),
    }
}

/// Spotify-style Library (`Biblioteca`) screen adapted automatically across all 10 PC monitor resolutions:
/// - Left Playlist Rail: `exports/.../` folders presented as Playlists with cover tiles + Categories.
/// - Center Playlist Stage: Streamlined Hero banner (Play + Format pills), search bar, and spacious readable tracklist table.
/// - Right Preview Panel: ALWAYS ON live `.mp4` Video Preview & `.mp3` Audio Player with Prev/Next stepping (no bulky footer play card).
#[allow(clippy::too_many_lines)]
pub fn render_library_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let theme = cx.theme();
    let dark = app.dark;
    let lang = app.lang;
    let dp = app.display_profile;
    let compact = dp.is_compact();
    let muted = theme.muted_foreground;
    let border_col = theme.border;
    let sec_bg = theme.secondary;
    let fg = theme.foreground;
    let snap = &app.snapshot;
    let can_delete = app.session_delete_enabled;
    let Highlight {
        color: accent,
        foreground: accent_fg,
        soft: row_active_bg,
        outline: hero_border,
    } = highlight(app.accent, dark);
    let hero_bg = row_active_bg;
    let mp4_bg = if dark {
        Hsla::from(rgb(0x1e3a5f))
    } else {
        Hsla::from(rgb(0xdbeafe))
    };
    let mp4_fg = if dark {
        Hsla::from(rgb(0x93c5fd))
    } else {
        Hsla::from(rgb(0x1d4ed8))
    };
    let mp3_bg = if dark {
        Hsla::from(rgb(0x3b1f47))
    } else {
        Hsla::from(rgb(0xf3e8ff))
    };
    let mp3_fg = if dark {
        Hsla::from(rgb(0xe9d5ff))
    } else {
        Hsla::from(rgb(0x7e22ce))
    };

    let selected_vault = app
        .library_ui
        .selected_vault_id
        .and_then(|vid| snap.vaults.iter().find(|v| v.id == vid))
        .cloned();
    let selected_vault_idx = selected_vault
        .as_ref()
        .and_then(|sv| snap.vaults.iter().position(|v| v.id == sv.id))
        .unwrap_or(0);

    let search_q = app
        .library_ui
        .search_input
        .read(cx)
        .value()
        .to_string()
        .trim()
        .to_ascii_lowercase();

    let playlist_scope_assets: Vec<MediaAsset> = snap
        .assets
        .iter()
        .filter(|a| {
            app.library_ui
                .selected_vault_id
                .is_none_or(|vid| a.vault_id == vid)
        })
        .cloned()
        .collect();

    let category_scoped_assets: Vec<MediaAsset> = playlist_scope_assets
        .iter()
        .filter(|a| {
            app.library_ui
                .selected_category_id
                .is_none_or(|cid| a.category_id == Some(cid))
        })
        .cloned()
        .collect();

    let scope_total = category_scoped_assets.len();
    let scope_mp4_count = category_scoped_assets
        .iter()
        .filter(|a| !a.format.eq_ignore_ascii_case("mp3"))
        .count();
    let scope_mp3_count = category_scoped_assets
        .iter()
        .filter(|a| a.format.eq_ignore_ascii_case("mp3"))
        .count();
    let scope_duration: f64 = category_scoped_assets
        .iter()
        .map(|a| a.duration_secs.max(0.0))
        .sum();
    let scope_size: u64 = selected_vault
        .as_ref()
        .map_or(snap.total_size_bytes, |v| v.size_bytes);

    let filtered_tracks: Vec<MediaAsset> = category_scoped_assets
        .into_iter()
        .filter(|a| {
            let fmt_ok = match app.library_ui.format_filter.as_str() {
                "mp4" => !a.format.eq_ignore_ascii_case("mp3"),
                "mp3" => a.format.eq_ignore_ascii_case("mp3"),
                _ => true,
            };
            let q_ok = search_q.is_empty()
                || a.title.to_ascii_lowercase().contains(&search_q)
                || a.file_name.to_ascii_lowercase().contains(&search_q)
                || a.category_name.to_ascii_lowercase().contains(&search_q);
            fmt_ok && q_ok
        })
        .collect();

    let active_asset = app.preview.asset.clone();
    let active_id = active_asset.as_ref().map(|a| a.id);
    let is_playing = app.preview.playing;

    let active_queue_pos =
        active_id.and_then(|aid| filtered_tracks.iter().position(|t| t.id == aid));
    let prev_track = active_queue_pos
        .and_then(|idx| idx.checked_sub(1))
        .and_then(|idx| filtered_tracks.get(idx).cloned());
    let next_track = active_queue_pos
        .and_then(|idx| filtered_tracks.get(idx + 1).cloned())
        .or_else(|| filtered_tracks.first().cloned());
    let first_track = filtered_tracks.first().cloned();

    let hero_title = selected_vault.as_ref().map_or_else(
        || tr(lang, "lib.all_playlists").to_string(),
        |v| v.name.clone(),
    );
    let hero_eyebrow = selected_vault.as_ref().map_or_else(
        || "LIBRARY · exports/".to_string(),
        |v| format!("PLAYLIST · exports/{}/", v.name),
    );
    let hero_desc = selected_vault
        .as_ref()
        .map(|v| v.description.clone())
        .filter(|d| !d.trim().is_empty())
        .unwrap_or_else(|| {
            format!(
                "{scope_total} items ({scope_mp4_count} .mp4 · {scope_mp3_count} .mp3) · {} · {}",
                format_duration(scope_duration),
                format_bytes(scope_size)
            )
        });
    let hero_color = selected_vault.as_ref().map_or(accent, |v| {
        parse_hex_color(playlist_accent_hex(
            &v.name,
            selected_vault_idx,
            &snap.categories,
        ))
    });
    let hero_mono = selected_vault
        .as_ref()
        .map_or_else(|| "ALL".to_string(), |v| playlist_monogram(&v.name));
    let hero_cover_path = selected_vault
        .as_ref()
        .filter(|v| !v.cover_image_path.is_empty())
        .map(|v| PathBuf::from(&v.cover_image_path))
        .filter(|p| p.is_file());
    let selected_vid_for_edit = selected_vault.as_ref().map(|v| v.id);
    let cur_fmt = app.library_ui.format_filter.clone();
    let active_is_mp4 = active_asset
        .as_ref()
        .is_some_and(|a| !a.format.eq_ignore_ascii_case("mp3"));

    let tile_sz = if compact { px(30.) } else { px(34.) };
    let hero_cover_sz = if compact { px(68.) } else { px(84.) };
    let gap_main = if compact { px(10.) } else { px(14.) };
    let type_scale = if dp.ultrawide { 1.2 } else { 1.0 };
    let col = |compact_w: f32, width: f32| px(type_scale * if compact { compact_w } else { width });
    let col_fmt_w = col(62., 70.);
    let col_time_w = col(42., 48.);
    let col_size_w = col(56., 64.);
    let col_act_w = if can_delete {
        col(124., 136.)
    } else {
        col(96., 108.)
    };
    // Too narrow for every column: format, time and size move under the title.
    let sidebar_w = if app.side_min {
        dp.sidebar_min_w
    } else {
        dp.sidebar_w
    };
    let list_w = dp.width as f32
        - sidebar_w
        - dp.page_pad_px * 2.0
        - dp.library_rail_w
        - dp.library_preview_w
        - if compact { 20.0 } else { 28.0 };
    let narrow_list = list_w < 540.0;

    h_flex()
        .w_full()
        .items_start()
        .gap(gap_main)
        // LEFT RAIL: Your Library Playlists (exports/ folders) + Categories
        .child(
            v_flex()
                .w(px(dp.library_rail_w))
                .flex_shrink_0()
                .p_2p5()
                .gap_2()
                .rounded_md()
                .border_1()
                .border_color(border_col)
                .bg(sec_bg)
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap_1()
                        .px_1()
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .text_xs()
                                .font_bold()
                                .text_color(muted)
                                .truncate()
                                .child(format!(
                                    "{} ({})",
                                    tr(lang, "lib.playlists").to_uppercase(),
                                    snap.vaults.len()
                                )),
                        )
                        .child(
                            Button::new("lib-rail-manage")
                                .ghost()
                                .xsmall()
                                .flex_shrink_0()
                                .icon(IconName::Settings2)
                                .when(!compact, |b| b.label(tr(lang, "btn.edit")))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_manage_library_modal(
                                        ManageTab::Playlists,
                                        selected_vid_for_edit,
                                        None,
                                        window,
                                        cx,
                                    );
                                })),
                        ),
                )
                // "All Playlists" row
                .child(
                    h_flex()
                        .id("lib-pl-all")
                        .w_full()
                        .p_1p5()
                        .gap_2()
                        .items_center()
                        .rounded_sm()
                        .border_1()
                        .border_color(if app.library_ui.selected_vault_id.is_none() {
                            accent
                        } else {
                            border_col
                        })
                        .bg(if app.library_ui.selected_vault_id.is_none() {
                            row_active_bg
                        } else {
                            theme.background
                        })
                        .cursor_pointer()
                        .hover(|s| s.bg(row_active_bg))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.library_ui.selected_vault_id = None;
                            this.library_ui.selected_category_id = None;
                            sync_library_preview(this, window, cx);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .w(tile_sz)
                                .h(tile_sz)
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_sm()
                                .bg(accent)
                                .text_xs()
                                .font_bold()
                                .text_color(accent_fg)
                                .child("ALL"),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_bold()
                                        .truncate()
                                        .child(tr(lang, "lib.all_playlists")),
                                )
                                .child(div().text_xs().text_color(muted).truncate().child(
                                    format!(
                                        "{} · {}",
                                        snap.assets.len(),
                                        format_bytes(snap.total_size_bytes)
                                    ),
                                )),
                        ),
                )
                // Scrollable Playlist folders from exports/
                .child(
                    v_flex()
                        .w_full()
                        .max_h(if compact { px(320.) } else { px(420.) })
                        .overflow_y_scrollbar()
                        .gap_1()
                        .children(snap.vaults.iter().enumerate().map(|(idx, vault)| {
                            let vid = vault.id;
                            let active = app.library_ui.selected_vault_id == Some(vid);
                            let mp4_n = snap
                                .assets
                                .iter()
                                .filter(|a| {
                                    a.vault_id == vid && !a.format.eq_ignore_ascii_case("mp3")
                                })
                                .count();
                            let mp3_n = snap
                                .assets
                                .iter()
                                .filter(|a| {
                                    a.vault_id == vid && a.format.eq_ignore_ascii_case("mp3")
                                })
                                .count();
                            let tile_col = parse_hex_color(playlist_accent_hex(
                                &vault.name,
                                idx,
                                &snap.categories,
                            ));
                            let mono = playlist_monogram(&vault.name);
                            let cover_path = (!vault.cover_image_path.is_empty())
                                .then(|| PathBuf::from(&vault.cover_image_path))
                                .filter(|p| p.is_file());

                            h_flex()
                                .id(format!("lib-pl-{vid}"))
                                .w_full()
                                .p_1p5()
                                .gap_2()
                                .items_center()
                                .rounded_sm()
                                .border_1()
                                .border_color(if active { accent } else { border_col })
                                .bg(if active {
                                    row_active_bg
                                } else {
                                    theme.background
                                })
                                .cursor_pointer()
                                .hover(|s| {
                                    s.bg(if active {
                                        row_active_bg
                                    } else {
                                        indigo_soft(dark)
                                    })
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.library_ui.selected_vault_id = Some(vid);
                                    this.library_ui.selected_category_id = None;
                                    sync_library_preview(this, window, cx);
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .w(tile_sz)
                                        .h(tile_sz)
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_sm()
                                        .overflow_hidden()
                                        .bg(tile_col)
                                        .text_xs()
                                        .font_bold()
                                        .text_color(gpui_kit::white())
                                        .child(if let Some(cp) = cover_path {
                                            img(cp)
                                                .w_full()
                                                .h_full()
                                                .object_fit(ObjectFit::Cover)
                                                .into_any_element()
                                        } else {
                                            mono.into_any_element()
                                        }),
                                )
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .child(
                                            h_flex()
                                                .justify_between()
                                                .items_center()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_bold()
                                                        .truncate()
                                                        .child(vault.name.clone()),
                                                )
                                                .when(!compact, |row| {
                                                    row.child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(muted)
                                                            .child(format_bytes(vault.size_bytes)),
                                                    )
                                                }),
                                        )
                                        .child(div().text_xs().text_color(muted).truncate().child(
                                            if compact {
                                                format!(
                                                    "{mp4_n}v · {mp3_n}a · {}",
                                                    format_bytes(vault.size_bytes)
                                                )
                                            } else {
                                                format!("{mp4_n} mp4 · {mp3_n} mp3")
                                            },
                                        )),
                                )
                        })),
                )
                // Categories Filter & Quick Manage Section
                .child(
                    v_flex()
                        .pt_2()
                        .border_t_1()
                        .border_color(border_col)
                        .gap_1p5()
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .gap_1()
                                .px_1()
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex_1()
                                        .text_xs()
                                        .font_bold()
                                        .text_color(muted)
                                        .truncate()
                                        .child(format!(
                                            "CATEGORIES ({}/{MAX_CATEGORIES})",
                                            snap.categories.len()
                                        )),
                                )
                                .child(
                                    Button::new("lib-cat-manage")
                                        .ghost()
                                        .xsmall()
                                        .flex_shrink_0()
                                        .icon(IconName::Settings2)
                                        .when(!compact, |b| b.label(tr(lang, "btn.edit")))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let first_cid =
                                                this.snapshot.categories.first().map(|c| c.id);
                                            this.open_manage_library_modal(
                                                ManageTab::Categories,
                                                None,
                                                first_cid,
                                                window,
                                                cx,
                                            );
                                        })),
                                ),
                        )
                        .child(
                            v_flex()
                                .w_full()
                                .max_h(if compact { px(180.) } else { px(240.) })
                                .overflow_y_scrollbar()
                                .gap_1()
                                .child(
                                    h_flex()
                                        .id("lib-cat-all")
                                        .w_full()
                                        .px_2()
                                        .py_1()
                                        .justify_between()
                                        .items_center()
                                        .rounded_sm()
                                        .border_1()
                                        .border_color(
                                            if app.library_ui.selected_category_id.is_none() {
                                                accent
                                            } else {
                                                border_col
                                            },
                                        )
                                        .bg(if app.library_ui.selected_category_id.is_none() {
                                            row_active_bg
                                        } else {
                                            theme.background
                                        })
                                        .cursor_pointer()
                                        .hover(|s| s.bg(row_active_bg))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.library_ui.selected_category_id = None;
                                            sync_library_preview(this, window, cx);
                                            cx.notify();
                                        }))
                                        .child(div().text_xs().font_bold().child("ALL"))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted)
                                                .child(snap.assets.len().to_string()),
                                        ),
                                )
                                .children(snap.categories.iter().map(|cat| {
                                    let cid = cat.id;
                                    let active = app.library_ui.selected_category_id == Some(cid);
                                    let dot_col = parse_hex_color(&cat.color);
                                    let cat_count = snap
                                        .assets
                                        .iter()
                                        .filter(|a| a.category_id == Some(cid))
                                        .count();
                                    h_flex()
                                        .id(format!("lib-cat-pill-{cid}"))
                                        .w_full()
                                        .px_2()
                                        .py_1()
                                        .gap_1p5()
                                        .justify_between()
                                        .items_center()
                                        .rounded_sm()
                                        .border_1()
                                        .border_color(if active { accent } else { border_col })
                                        .bg(if active {
                                            row_active_bg
                                        } else {
                                            theme.background
                                        })
                                        .cursor_pointer()
                                        .hover(|s| s.bg(row_active_bg))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if this.library_ui.selected_category_id == Some(cid) {
                                                this.library_ui.selected_category_id = None;
                                            } else {
                                                this.library_ui.selected_category_id = Some(cid);
                                                // If active playlist has 0 items in this category, switch to All Playlists
                                                if let Some(vid) = this.library_ui.selected_vault_id
                                                    && !this.snapshot.assets.iter().any(|a| {
                                                        a.vault_id == vid
                                                            && a.category_id == Some(cid)
                                                    })
                                                {
                                                    this.library_ui.selected_vault_id = None;
                                                }
                                            }
                                            sync_library_preview(this, window, cx);
                                            cx.notify();
                                        }))
                                        .child(
                                            h_flex()
                                                .min_w_0()
                                                .flex_1()
                                                .gap_1p5()
                                                .items_center()
                                                .child(
                                                    div()
                                                        .w(px(6.))
                                                        .h(px(6.))
                                                        .flex_shrink_0()
                                                        .rounded_full()
                                                        .bg(dot_col),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_semibold()
                                                        .truncate()
                                                        .child(cat.name.clone()),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted)
                                                .child(cat_count.to_string()),
                                        )
                                })),
                        ),
                ),
        )
        // CENTER STAGE: Streamlined Spotify Playlist Hero + Search + Spacious Tracklist (NO footer play card!)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(gap_main)
                // 1. Streamlined Playlist Hero Banner (Play + Format pills + optional Cover; no redundant header actions)
                .child(
                    h_flex()
                        .w_full()
                        .p(if compact { px(12.) } else { px(16.) })
                        .gap(if compact { px(12.) } else { px(16.) })
                        .items_center()
                        .rounded_md()
                        .border_1()
                        .border_color(hero_border)
                        .bg(hero_bg)
                        .child(
                            v_flex()
                                .w(hero_cover_sz)
                                .h(hero_cover_sz)
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .gap_0p5()
                                .rounded_md()
                                .overflow_hidden()
                                .bg(hero_color)
                                .child(if let Some(cp) = hero_cover_path {
                                    img(cp)
                                        .w_full()
                                        .h_full()
                                        .object_fit(ObjectFit::Cover)
                                        .into_any_element()
                                } else {
                                    v_flex()
                                        .items_center()
                                        .justify_center()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_xl()
                                                .font_bold()
                                                .text_color(gpui_kit::white())
                                                .child(hero_mono),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_bold()
                                                .text_color(gpui_kit::white())
                                                .child("MP4+MP3"),
                                        )
                                        .into_any_element()
                                }),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_1p5()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_bold()
                                        .text_color(accent)
                                        .child(hero_eyebrow),
                                )
                                .child(
                                    div()
                                        .when(compact, |d| d.text_xl())
                                        .when(!compact, |d| d.text_2xl())
                                        .font_bold()
                                        .truncate()
                                        .child(hero_title),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .truncate()
                                        .child(hero_desc),
                                )
                                .child(
                                    h_flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_1p5()
                                        .pt_1()
                                        // Clean Play / Pause CTA
                                        .child(
                                            h_flex()
                                                .id("lib-hero-play")
                                                .px_3()
                                                .py_1()
                                                .gap_1p5()
                                                .items_center()
                                                .rounded_sm()
                                                .bg(accent)
                                                .text_color(accent_fg)
                                                .text_xs()
                                                .font_bold()
                                                .cursor_pointer()
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        if let Some(cur) =
                                                            this.preview.asset.clone()
                                                            && this.preview.playing
                                                        {
                                                            if cur
                                                                .format
                                                                .eq_ignore_ascii_case("mp3")
                                                            {
                                                                this.toggle_audio_play_pause(
                                                                    window, cx,
                                                                );
                                                            } else {
                                                                this.toggle_video_play_pause(
                                                                    window, cx,
                                                                );
                                                            }
                                                        } else if let Some(track) =
                                                            first_track.clone()
                                                        {
                                                            this.select_and_play_asset(
                                                                track, window, cx,
                                                            );
                                                        }
                                                    },
                                                ))
                                                .child(Icon::new(if is_playing {
                                                    IconName::Pause
                                                } else {
                                                    IconName::Play
                                                }))
                                                .child(if is_playing {
                                                    tr(lang, "btn.pause")
                                                } else {
                                                    tr(lang, "btn.play")
                                                }),
                                        )
                                        // Format filter pills
                                        .child(
                                            Button::new("lib-fmt-all")
                                                .xsmall()
                                                .when(cur_fmt == "all", ButtonVariants::primary)
                                                .when(cur_fmt != "all", |b| b.outline())
                                                .label(format!("All ({scope_total})"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    apply_library_format_filter(
                                                        this, "all", window, cx,
                                                    );
                                                })),
                                        )
                                        .child(
                                            Button::new("lib-fmt-mp4")
                                                .xsmall()
                                                .when(cur_fmt == "mp4", ButtonVariants::primary)
                                                .when(cur_fmt != "mp4", |b| b.outline())
                                                .label(format!(
                                                    "{} ({scope_mp4_count})",
                                                    tr(lang, "lib.videos_only")
                                                ))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    apply_library_format_filter(
                                                        this, "mp4", window, cx,
                                                    );
                                                })),
                                        )
                                        .child(
                                            Button::new("lib-fmt-mp3")
                                                .xsmall()
                                                .when(cur_fmt == "mp3", ButtonVariants::primary)
                                                .when(cur_fmt != "mp3", |b| b.outline())
                                                .label(format!(
                                                    "{} ({scope_mp3_count})",
                                                    tr(lang, "lib.audios_only")
                                                ))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    apply_library_format_filter(
                                                        this, "mp3", window, cx,
                                                    );
                                                })),
                                        )
                                        .when_some(selected_vid_for_edit, |row, vid| {
                                            row.child(
                                                Button::new("lib-hero-cover")
                                                    .xsmall()
                                                    .outline()
                                                    .icon(IconName::FolderOpen)
                                                    .label(tr(lang, "lib.cover_import"))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            pick_and_import_playlist_cover(
                                                                this, vid, window, cx,
                                                            );
                                                        },
                                                    )),
                                            )
                                        }),
                                ),
                        ),
                )
                // 2. Playlist Search & Track Counter Bar
                .child(
                    h_flex()
                        .w_full()
                        .p_2()
                        .gap_2p5()
                        .items_center()
                        .rounded_md()
                        .border_1()
                        .border_color(border_col)
                        .bg(sec_bg)
                        .child(Input::new(&app.library_ui.search_input).flex_1())
                        .child(div().text_xs().text_color(muted).child(format!(
                            "{} / {} tracks",
                            filtered_tracks.len(),
                            scope_total
                        ))),
                )
                // 3. Tracklist Table (spacious TITLE column so filenames never clip!)
                .child(
                    v_flex()
                        .w_full()
                        .rounded_md()
                        .border_1()
                        .border_color(border_col)
                        .bg(sec_bg)
                        .overflow_hidden()
                        .child(
                            h_flex()
                                .w_full()
                                .px_2p5()
                                .py_2()
                                .gap_2()
                                .items_center()
                                .border_b_1()
                                .border_color(border_col)
                                .text_xs()
                                .font_bold()
                                .text_color(muted)
                                .child(div().w(px(20.)).flex_shrink_0().child("#"))
                                .child(div().flex_1().min_w_0().child("TITLE"))
                                .when(!narrow_list, |header| {
                                    header
                                        .child(div().w(col_fmt_w).flex_shrink_0().child("FORMAT"))
                                        .child(div().w(col_time_w).flex_shrink_0().child("TIME"))
                                        .child(div().w(col_size_w).flex_shrink_0().child("SIZE"))
                                })
                                .child(div().w(col_act_w).flex_shrink_0().child("ACTIONS")),
                        )
                        .when(filtered_tracks.is_empty(), |tbl| {
                            tbl.child(
                                div()
                                    .p_8()
                                    .text_center()
                                    .text_sm()
                                    .text_color(muted)
                                    .child("No .mp4 videos or .mp3 audios in this playlist yet."),
                            )
                        })
                        .children(filtered_tracks.iter().enumerate().map(|(idx, asset)| {
                            let aid = asset.id;
                            let is_active = active_id == Some(aid);
                            let is_mp4 = !asset.format.eq_ignore_ascii_case("mp3");
                            let asset_play = asset.clone();
                            let asset_edit = asset.clone();
                            let del_title = asset.title.clone();
                            let del_file = asset.file_name.clone();
                            let cat_dot = parse_hex_color(&asset.category_color);

                            h_flex()
                                .id(format!("lib-track-{aid}"))
                                .w_full()
                                .px_2p5()
                                .py_2()
                                .gap_2()
                                .items_center()
                                .border_b_1()
                                .border_color(border_col)
                                .bg(if is_active { row_active_bg } else { sec_bg })
                                .hover(|s| {
                                    s.bg(if is_active {
                                        row_active_bg
                                    } else {
                                        indigo_soft(dark)
                                    })
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.select_and_play_asset(asset_play.clone(), window, cx);
                                }))
                                // # Track number / playing indicator
                                .child(
                                    div()
                                        .w(px(20.))
                                        .flex_shrink_0()
                                        .text_xs()
                                        .font_bold()
                                        .text_color(if is_active { accent } else { muted })
                                        .child(if is_active && is_playing {
                                            "▶".to_string()
                                        } else {
                                            (idx + 1).to_string()
                                        }),
                                )
                                // Title + Format Icon Tile + Path + Category
                                .child(
                                    h_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .items_center()
                                        .gap_2()
                                        .when(!narrow_list, |row| {
                                            row.child(
                                                div()
                                                    .w(px(28.))
                                                    .h(px(28.))
                                                    .flex_shrink_0()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded_sm()
                                                    .bg(if is_mp4 { mp4_bg } else { mp3_bg })
                                                    .text_xs()
                                                    .font_bold()
                                                    .text_color(if is_mp4 {
                                                        mp4_fg
                                                    } else {
                                                        mp3_fg
                                                    })
                                                    .child(if is_mp4 { "▶" } else { "♪" }),
                                            )
                                        })
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_semibold()
                                                        .text_color(if is_active {
                                                            accent
                                                        } else {
                                                            fg
                                                        })
                                                        .truncate()
                                                        .child(asset.file_name.clone()),
                                                )
                                                .child(
                                                    h_flex()
                                                        .items_center()
                                                        .gap_1()
                                                        .min_w_0()
                                                        .child(
                                                            div()
                                                                .w(px(6.))
                                                                .h(px(6.))
                                                                .flex_shrink_0()
                                                                .rounded_full()
                                                                .bg(cat_dot),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(muted)
                                                                .truncate()
                                                                .child(if narrow_list {
                                                                    format!(
                                                                        "{} · {} · .{}",
                                                                        format_duration(
                                                                            asset.duration_secs
                                                                        ),
                                                                        format_bytes(
                                                                            asset.size_bytes
                                                                        ),
                                                                        asset.format.to_uppercase()
                                                                    )
                                                                } else {
                                                                    format!(
                                                                        "{} · {}/{}/",
                                                                        asset.category_name,
                                                                        asset.vault_name,
                                                                        if is_mp4 {
                                                                            "video"
                                                                        } else {
                                                                            "audio"
                                                                        }
                                                                    )
                                                                }),
                                                        ),
                                                ),
                                        ),
                                )
                                // Format badge + green ✓ compressed check indicator
                                .when(!narrow_list, |row| {
                                    row.child(
                                        h_flex()
                                            .w(col_fmt_w)
                                            .flex_shrink_0()
                                            .items_center()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .px_1p5()
                                                    .py_0p5()
                                                    .rounded_sm()
                                                    .bg(if is_mp4 { mp4_bg } else { mp3_bg })
                                                    .text_xs()
                                                    .font_bold()
                                                    .text_color(if is_mp4 {
                                                        mp4_fg
                                                    } else {
                                                        mp3_fg
                                                    })
                                                    .child(format!(
                                                        ".{}",
                                                        asset.format.to_uppercase()
                                                    )),
                                            )
                                            .when(asset.compressed, |row| {
                                                row.child(
                                                    div()
                                                        .px_1()
                                                        .py_0p5()
                                                        .rounded_sm()
                                                        .bg(accent)
                                                        .text_xs()
                                                        .font_bold()
                                                        .text_color(accent_fg)
                                                        .child("✓"),
                                                )
                                            }),
                                    )
                                })
                                // Duration
                                .when(!narrow_list, |row| {
                                    row.child(
                                        div()
                                            .w(col_time_w)
                                            .flex_shrink_0()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format_duration(asset.duration_secs)),
                                    )
                                })
                                // Size
                                .when(!narrow_list, |row| {
                                    row.child(
                                        div()
                                            .w(col_size_w)
                                            .flex_shrink_0()
                                            .text_xs()
                                            .font_semibold()
                                            .child(format_bytes(asset.size_bytes)),
                                    )
                                })
                                // Quick Row Actions
                                .child(
                                    h_flex()
                                        .w(col_act_w)
                                        .flex_shrink_0()
                                        .gap_1()
                                        .items_center()
                                        .child(
                                            Button::new(format!("lib-tr-edit-{aid}"))
                                                .outline()
                                                .xsmall()
                                                .label("Move")
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.open_edit_asset_modal(
                                                            asset_edit.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                        )
                                        .when(is_mp4, |row| {
                                            row.child(
                                                Button::new(format!("lib-tr-mp3-{aid}"))
                                                    .outline()
                                                    .xsmall()
                                                    .label("MP3")
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            this.extract_preview_audio_mp3(
                                                                aid, window, cx,
                                                            );
                                                        },
                                                    )),
                                            )
                                        })
                                        .when(can_delete, |row| {
                                            row.child(
                                                Button::new(format!("lib-tr-del-{aid}"))
                                                    .outline()
                                                    .xsmall()
                                                    .icon(IconName::Delete)
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            this.active_modal = Some(
                                                                ActiveModal::ConfirmDeleteAsset {
                                                                    asset_id: aid,
                                                                    title: del_title.clone(),
                                                                    file_name: del_file.clone(),
                                                                },
                                                            );
                                                            cx.notify();
                                                        },
                                                    )),
                                            )
                                        }),
                                )
                        })),
                ),
        )
        // RIGHT PANEL: Always-ON Live Video Preview (.mp4) & Audio Player Panel (with Prev/Next stepping)
        .child(
            v_flex()
                .w(px(dp.library_preview_w))
                .flex_shrink_0()
                .p_2p5()
                .gap_2p5()
                .rounded_md()
                .border_1()
                .border_color(if active_is_mp4 { accent } else { border_col })
                .bg(sec_bg)
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .px_1()
                        .child(
                            div()
                                .text_xs()
                                .font_bold()
                                .text_color(if active_is_mp4 { accent } else { muted })
                                .child(tr(lang, "lib.preview_always_on")),
                        )
                        .child(
                            h_flex()
                                .items_center()
                                .gap_1()
                                .child(
                                    Button::new("lib-preview-prev")
                                        .outline()
                                        .xsmall()
                                        .icon(IconName::ChevronLeft)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if let Some(prev) = prev_track.clone() {
                                                this.select_and_play_asset(prev, window, cx);
                                            }
                                        })),
                                )
                                .child(
                                    Button::new("lib-preview-next")
                                        .outline()
                                        .xsmall()
                                        .icon(IconName::ChevronRight)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if let Some(next) = next_track.clone() {
                                                this.select_and_play_asset(next, window, cx);
                                            }
                                        })),
                                ),
                        ),
                )
                .child(render_preview_panel(app, cx)),
        )
}
