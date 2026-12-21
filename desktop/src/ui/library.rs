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
use crate::ui::common::{indigo_soft, parse_hex_color, spotify_green};
use crate::ui::modals::{ActiveModal, ManageTab};
use crate::ui::preview::render_preview_panel;

/// UI state for the Spotify-style Library (`Biblioteca`) screen.
pub struct LibraryUiState {
    pub search_input: Entity<InputState>,
    /// `None` means "All Playlists" (every folder in `exports/`); `Some(id)` selects one playlist folder.
    pub selected_vault_id: Option<i64>,
    pub selected_category_id: Option<i64>,
    /// `"all"`, `"mp4"`, or `"mp3"`.
    pub format_filter: String,
    /// Toggles the inline live video/audio preview panel above the tracklist.
    pub show_video_stage: bool,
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
            show_video_stage: true,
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

/// Opens a native image picker and imports a validated cover/logo image for the given playlist.
pub fn pick_and_import_playlist_cover(
    app: &mut DoClipApp,
    vault_id: i64,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Import Playlist Cover (PNG / JPG / WebP · ideal 512×512 square)")
        .add_filter("Playlist Cover Image", &["png", "jpg", "jpeg", "webp"])
        .pick_file()
    else {
        return;
    };
    match app.backend.set_vault_cover_from_file(vault_id, &path) {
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
    }
}

/// Opens a native media picker to upload local videos (`.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, ...)
/// or audios (`.mp3`, `.wav`, `.m4a`, `.ogg`, `.flac`, ...) into the active playlist (or `exports/outros/`
/// when no playlist is selected), enforcing <= 10 min and auto-compressing via FFmpeg.
pub fn pick_and_upload_media(
    app: &mut DoClipApp,
    vault_id: Option<i64>,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Upload Video or Audio (max 10 min · auto-compressed)")
        .add_filter(
            "Videos & Audios",
            &[
                "mp4", "mov", "mkv", "webm", "avi", "m4v", "flv", "wmv", "mp3", "wav", "m4a",
                "ogg", "flac", "aac", "opus",
            ],
        )
        .pick_file()
    else {
        return;
    };

    match app.backend.import_local_media(&path, None, vault_id, None) {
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

/// Spotify-style Library (`Biblioteca`) screen:
/// - Left Playlist Rail: `exports/.../` folders presented as Playlists with cover tiles, `.mp4`/`.mp3` counts & disk usage + Categories summary.
/// - Center Playlist Stage: Hero cover banner with Play/Pause + `.mp4`/`.mp3` format pills + Manage button, search bar, and tracklist table.
/// - Right Video Preview Panel: Live `.mp4` video player with synced audio (`render_preview_panel`) or `.mp3` audio controls, metadata, and quick actions, paired with the sticky bottom Now Playing bar.
#[allow(clippy::too_many_lines)]
pub fn render_library_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let theme = cx.theme();
    let dark = app.dark;
    let lang = app.lang;
    let muted = theme.muted_foreground;
    let border_col = theme.border;
    let sec_bg = theme.secondary;
    let fg = theme.foreground;
    let snap = &app.snapshot;
    let can_delete = app.session_delete_enabled;
    let accent = spotify_green(dark);
    let accent_fg = if dark {
        gpui_kit::black()
    } else {
        gpui_kit::white()
    };
    let hero_bg = if dark {
        Hsla::from(rgb(0x11281b))
    } else {
        Hsla::from(rgb(0xecfdf3))
    };
    let hero_border = if dark {
        Hsla::from(rgb(0x1f4d32))
    } else {
        Hsla::from(rgb(0xbbf7d0))
    };
    let row_active_bg = if dark {
        Hsla::from(rgb(0x1b2e22))
    } else {
        Hsla::from(rgb(0xdcfce7))
    };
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

    // All tracks in the currently selected playlist (before format/search filter) for accurate counts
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

    let scope_total = playlist_scope_assets.len();
    let scope_uncompressed = playlist_scope_assets
        .iter()
        .filter(|a| !a.compressed)
        .count();
    let scope_mp4_count = playlist_scope_assets
        .iter()
        .filter(|a| !a.format.eq_ignore_ascii_case("mp3"))
        .count();
    let scope_mp3_count = playlist_scope_assets
        .iter()
        .filter(|a| a.format.eq_ignore_ascii_case("mp3"))
        .count();
    let scope_duration: f64 = playlist_scope_assets
        .iter()
        .map(|a| a.duration_secs.max(0.0))
        .sum();
    let scope_size: u64 = selected_vault
        .as_ref()
        .map_or(snap.total_size_bytes, |v| v.size_bytes);

    let filtered_tracks: Vec<MediaAsset> = playlist_scope_assets
        .into_iter()
        .filter(|a| {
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
            cat_ok && fmt_ok && q_ok
        })
        .collect();

    let active_asset = app.preview.asset.clone();
    let active_id = active_asset.as_ref().map(|a| a.id);
    let is_playing = app.preview.playing;

    // Prev / Next tracks inside current filtered playlist queue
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
    let show_video_stage = app.library_ui.show_video_stage;

    v_flex()
        .w_full()
        .gap_4()
        // Main 3-column Spotify Split: Left Playlist Rail | Center Playlist & Tracklist | Right Live Video Preview Panel
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_4()
                // LEFT RAIL: Your Library Playlists (exports/ folders) + Categories
                .child(
                    v_flex()
                        .w(px(248.))
                        .flex_shrink_0()
                        .p_3()
                        .gap_2p5()
                        .rounded_2xl()
                        .border_1()
                        .border_color(border_col)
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
                                        .text_color(muted)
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
                                        .icon(IconName::Settings2)
                                        .label(tr(lang, "btn.edit"))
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
                                .p_2()
                                .gap_2p5()
                                .items_center()
                                .rounded_xl()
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
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.library_ui.selected_vault_id = None;
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .w(px(38.))
                                        .h(px(38.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_lg()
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
                                .max_h(px(440.))
                                .overflow_y_scrollbar()
                                .gap_1p5()
                                .children(snap.vaults.iter().enumerate().map(|(idx, vault)| {
                                    let vid = vault.id;
                                    let active = app.library_ui.selected_vault_id == Some(vid);
                                    let mp4_n = snap
                                        .assets
                                        .iter()
                                        .filter(|a| {
                                            a.vault_id == vid
                                                && !a.format.eq_ignore_ascii_case("mp3")
                                        })
                                        .count();
                                    let mp3_n = snap
                                        .assets
                                        .iter()
                                        .filter(|a| {
                                            a.vault_id == vid
                                                && a.format.eq_ignore_ascii_case("mp3")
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
                                        .p_2()
                                        .gap_2p5()
                                        .items_center()
                                        .rounded_xl()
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
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.library_ui.selected_vault_id = Some(vid);
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .w(px(38.))
                                                .h(px(38.))
                                                .flex_shrink_0()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_lg()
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
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(muted)
                                                                .child(format_bytes(
                                                                    vault.size_bytes,
                                                                )),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(muted)
                                                        .truncate()
                                                        .child(format!(
                                                            "{mp4_n} mp4 · {mp3_n} mp3"
                                                        )),
                                                ),
                                        )
                                })),
                        )
                        // Categories Filter & Quick Manage Section
                        .child(
                            v_flex()
                                .pt_2()
                                .border_t_1()
                                .border_color(border_col)
                                .gap_2()
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .px_1()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_bold()
                                                .text_color(muted)
                                                .child(format!(
                                                    "CATEGORIES ({}/{MAX_CATEGORIES})",
                                                    snap.categories.len()
                                                )),
                                        )
                                        .child(
                                            Button::new("lib-cat-manage")
                                                .ghost()
                                                .xsmall()
                                                .icon(IconName::Settings2)
                                                .label(tr(lang, "btn.edit"))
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
                                    h_flex()
                                        .flex_wrap()
                                        .gap_1()
                                        .child(
                                            Button::new("lib-cat-all")
                                                .xsmall()
                                                .when(
                                                    app.library_ui.selected_category_id.is_none(),
                                                    ButtonVariants::primary,
                                                )
                                                .when(
                                                    app.library_ui.selected_category_id.is_some(),
                                                    |b| b.outline(),
                                                )
                                                .label("ALL")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.library_ui.selected_category_id = None;
                                                    cx.notify();
                                                })),
                                        )
                                        .children(snap.categories.iter().map(|cat| {
                                            let cid = cat.id;
                                            let active =
                                                app.library_ui.selected_category_id == Some(cid);
                                            let dot_col = parse_hex_color(&cat.color);
                                            h_flex()
                                                .id(format!("lib-cat-pill-{cid}"))
                                                .px_2()
                                                .py_1()
                                                .gap_1p5()
                                                .items_center()
                                                .rounded_full()
                                                .border_1()
                                                .border_color(if active {
                                                    accent
                                                } else {
                                                    border_col
                                                })
                                                .bg(if active {
                                                    row_active_bg
                                                } else {
                                                    theme.background
                                                })
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    if this.library_ui.selected_category_id
                                                        == Some(cid)
                                                    {
                                                        this.library_ui.selected_category_id = None;
                                                    } else {
                                                        this.library_ui.selected_category_id =
                                                            Some(cid);
                                                    }
                                                    cx.notify();
                                                }))
                                                .child(
                                                    div()
                                                        .w(px(7.))
                                                        .h(px(7.))
                                                        .rounded_full()
                                                        .bg(dot_col),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_semibold()
                                                        .child(cat.name.clone()),
                                                )
                                        })),
                                ),
                        ),
                )
                // CENTER STAGE: Spotify Playlist Hero + Search + Tracklist
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_3()
                        // 1. Spotify Playlist Hero Banner
                        .child(
                            h_flex()
                                .w_full()
                                .p_4()
                                .gap_4()
                                .items_center()
                                .rounded_2xl()
                                .border_1()
                                .border_color(hero_border)
                                .bg(hero_bg)
                                .child(
                                    v_flex()
                                        .w(px(96.))
                                        .h(px(96.))
                                        .flex_shrink_0()
                                        .items_center()
                                        .justify_center()
                                        .gap_1()
                                        .rounded_2xl()
                                        .overflow_hidden()
                                        .bg(hero_color)
                                        .shadow_md()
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
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .text_2xl()
                                                        .font_bold()
                                                        .text_color(gpui_kit::white())
                                                        .child(hero_mono),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_bold()
                                                        .text_color(gpui_kit::white())
                                                        .child("MP4 + MP3"),
                                                )
                                                .into_any_element()
                                        }),
                                )
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_bold()
                                                .text_color(accent)
                                                .child(hero_eyebrow),
                                        )
                                        .child(
                                            div()
                                                .text_2xl()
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
                                                .gap_2()
                                                .pt_1()
                                                // Spotify Pill Play / Pause button
                                                .child(
                                                    h_flex()
                                                        .id("lib-hero-play")
                                                        .px_4()
                                                        .py_2()
                                                        .gap_2()
                                                        .items_center()
                                                        .rounded_full()
                                                        .bg(accent)
                                                        .text_color(accent_fg)
                                                        .text_sm()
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
                                                                    this.library_ui
                                                                        .show_video_stage = true;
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
                                                // Format filter pills (All / Videos .mp4 / Audios .mp3)
                                                .child(
                                                    Button::new("lib-fmt-all")
                                                        .small()
                                                        .when(
                                                            cur_fmt == "all",
                                                            ButtonVariants::primary,
                                                        )
                                                        .when(cur_fmt != "all", |b| b.outline())
                                                        .label(format!("All ({scope_total})"))
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.library_ui.format_filter =
                                                                "all".into();
                                                            cx.notify();
                                                        })),
                                                )
                                                .child(
                                                    Button::new("lib-fmt-mp4")
                                                        .small()
                                                        .when(
                                                            cur_fmt == "mp4",
                                                            ButtonVariants::primary,
                                                        )
                                                        .when(cur_fmt != "mp4", |b| b.outline())
                                                        .label(format!(
                                                            "{} ({scope_mp4_count})",
                                                            tr(lang, "lib.videos_only")
                                                        ))
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.library_ui.format_filter =
                                                                "mp4".into();
                                                            cx.notify();
                                                        })),
                                                )
                                                .child(
                                                    Button::new("lib-fmt-mp3")
                                                        .small()
                                                        .when(
                                                            cur_fmt == "mp3",
                                                            ButtonVariants::primary,
                                                        )
                                                        .when(cur_fmt != "mp3", |b| b.outline())
                                                        .label(format!(
                                                            "{} ({scope_mp3_count})",
                                                            tr(lang, "lib.audios_only")
                                                        ))
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.library_ui.format_filter =
                                                                "mp3".into();
                                                            cx.notify();
                                                        })),
                                                )
                                                .when_some(selected_vid_for_edit, |row, vid| {
                                                    row.child(
                                                        Button::new("lib-hero-cover")
                                                            .small()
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
                                                })
                                                .child(
                                                    Button::new("lib-hero-upload")
                                                        .small()
                                                        .outline()
                                                        .icon(IconName::Plus)
                                                        .label(tr(lang, "btn.upload_media"))
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                pick_and_upload_media(
                                                                    this,
                                                                    selected_vid_for_edit,
                                                                    window,
                                                                    cx,
                                                                );
                                                            },
                                                        )),
                                                )
                                                .child(
                                                    Button::new("lib-hero-compress")
                                                        .small()
                                                        .when(
                                                            scope_uncompressed > 0,
                                                            ButtonVariants::primary,
                                                        )
                                                        .when(scope_uncompressed == 0, |b| {
                                                            b.outline()
                                                        })
                                                        .icon(IconName::Check)
                                                        .label(if app.compressing_media {
                                                            "Compressing...".to_string()
                                                        } else if scope_uncompressed > 0 {
                                                            format!(
                                                                "{} ({scope_uncompressed})",
                                                                tr(lang, "btn.compress_media")
                                                            )
                                                        } else {
                                                            format!(
                                                                "✓ {}",
                                                                tr(lang, "lbl.compressed")
                                                            )
                                                        })
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                run_batch_compress_media(
                                                                    this,
                                                                    selected_vid_for_edit,
                                                                    window,
                                                                    cx,
                                                                );
                                                            },
                                                        )),
                                                )
                                                .child(
                                                    Button::new("lib-hero-manage")
                                                        .small()
                                                        .outline()
                                                        .icon(IconName::Settings2)
                                                        .label(tr(lang, "lib.manage_btn"))
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                this.open_manage_library_modal(
                                                                    ManageTab::Playlists,
                                                                    selected_vid_for_edit,
                                                                    None,
                                                                    window,
                                                                    cx,
                                                                );
                                                            },
                                                        )),
                                                )
                                                .child(
                                                    Button::new("lib-toggle-player")
                                                        .small()
                                                        .when(
                                                            show_video_stage,
                                                            ButtonVariants::primary,
                                                        )
                                                        .when(!show_video_stage, |b| b.outline())
                                                        .icon(IconName::Play)
                                                        .label(if show_video_stage {
                                                            "Preview: ON"
                                                        } else {
                                                            "Preview: OFF"
                                                        })
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.library_ui.show_video_stage =
                                                                !this.library_ui.show_video_stage;
                                                            cx.notify();
                                                        })),
                                                ),
                                        ),
                                ),
                        )
                        // 2. Playlist Search & Info Bar
                        .child(
                            h_flex()
                                .w_full()
                                .p_2p5()
                                .gap_3()
                                .items_center()
                                .rounded_xl()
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
                        // 3. Spotify Tracklist Table
                        .child(
                            v_flex()
                                .w_full()
                                .rounded_2xl()
                                .border_1()
                                .border_color(border_col)
                                .bg(sec_bg)
                                .overflow_hidden()
                                // Table Header
                                .child(
                                    h_flex()
                                        .w_full()
                                        .px_3()
                                        .py_2()
                                        .gap_3()
                                        .items_center()
                                        .border_b_1()
                                        .border_color(border_col)
                                        .text_xs()
                                        .font_bold()
                                        .text_color(muted)
                                        .child(div().w(px(24.)).child("#"))
                                        .child(div().flex_1().child("TITLE"))
                                        .child(div().w(px(58.)).child("FORMAT"))
                                        .child(div().w(px(50.)).child("TIME"))
                                        .child(div().w(px(64.)).child("SIZE"))
                                        .child(div().w(px(136.)).child("ACTIONS")),
                                )
                                .when(filtered_tracks.is_empty(), |tbl| {
                                    tbl.child(
                                        div()
                                            .p_8()
                                            .text_center()
                                            .text_sm()
                                            .text_color(muted)
                                            .child(
                                                "No .mp4 videos or .mp3 audios in this playlist yet.",
                                            ),
                                    )
                                })
                                .children(filtered_tracks.iter().enumerate().map(
                                    |(idx, asset)| {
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
                                            .px_3()
                                            .py_2()
                                            .gap_3()
                                            .items_center()
                                            .border_b_1()
                                            .border_color(border_col)
                                            .bg(if is_active {
                                                row_active_bg
                                            } else {
                                                sec_bg
                                            })
                                            .hover(|s| {
                                                s.bg(if is_active {
                                                    row_active_bg
                                                } else {
                                                    indigo_soft(dark)
                                                })
                                            })
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                if is_mp4 {
                                                    this.library_ui.show_video_stage = true;
                                                }
                                                this.select_and_play_asset(
                                                    asset_play.clone(),
                                                    window,
                                                    cx,
                                                );
                                            }))
                                            // # Track number / playing indicator
                                            .child(
                                                div()
                                                    .w(px(24.))
                                                    .text_xs()
                                                    .font_bold()
                                                    .text_color(if is_active {
                                                        accent
                                                    } else {
                                                        muted
                                                    })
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
                                                    .gap_2p5()
                                                    .child(
                                                        div()
                                                            .w(px(32.))
                                                            .h(px(32.))
                                                            .flex_shrink_0()
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded_lg()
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
                                                                    .child(
                                                                        asset.file_name.clone(),
                                                                    ),
                                                            )
                                                            .child(
                                                                h_flex()
                                                                    .items_center()
                                                                    .gap_1p5()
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
                                                                            .child(format!(
                                                                                "{} · exports/{}/{}/",
                                                                                asset.category_name,
                                                                                asset.vault_name,
                                                                                if is_mp4 {
                                                                                    "video"
                                                                                } else {
                                                                                    "audio"
                                                                                }
                                                                            )),
                                                                    ),
                                                            ),
                                                    ),
                                            )
                                            // Format badge + green ✓ compressed check indicator
                                            .child(
                                                h_flex()
                                                    .w(px(74.))
                                                    .items_center()
                                                    .gap_1()
                                                    .child(
                                                        div()
                                                            .px_1p5()
                                                            .py_0p5()
                                                            .rounded_full()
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
                                                                .rounded_full()
                                                                .bg(accent)
                                                                .text_xs()
                                                                .font_bold()
                                                                .text_color(accent_fg)
                                                                .child("✓"),
                                                        )
                                                    }),
                                            )
                                            // Duration
                                            .child(
                                                div()
                                                    .w(px(50.))
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(format_duration(asset.duration_secs)),
                                            )
                                            // Size
                                            .child(
                                                div()
                                                    .w(px(64.))
                                                    .text_xs()
                                                    .font_semibold()
                                                    .child(format_bytes(asset.size_bytes)),
                                            )
                                            // Quick Row Actions (Rename/Move, Extract MP3, Session-guarded Delete)
                                            .child(
                                                h_flex()
                                                    .w(px(136.))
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
                                                            Button::new(format!(
                                                                "lib-tr-mp3-{aid}"
                                                            ))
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
                                                            Button::new(format!(
                                                                "lib-tr-del-{aid}"
                                                            ))
                                                            .outline()
                                                            .xsmall()
                                                            .icon(IconName::Delete)
                                                            .on_click(cx.listener(
                                                                move |this, _, _, cx| {
                                                                    this.active_modal = Some(
                                                                        ActiveModal::ConfirmDeleteAsset {
                                                                            asset_id: aid,
                                                                            title: del_title
                                                                                .clone(),
                                                                            file_name: del_file
                                                                                .clone(),
                                                                        },
                                                                    );
                                                                    cx.notify();
                                                                },
                                                            )),
                                                        )
                                                    }),
                                            )
                                    },
                                )),
                        ),
                )
                // RIGHT PANEL: Dedicated Live Video Preview (.mp4) & Audio Player Panel
                .when(show_video_stage, |row| {
                    let active_is_mp4 = active_asset
                        .as_ref()
                        .is_some_and(|a| !a.format.eq_ignore_ascii_case("mp3"));
                    row.child(
                        v_flex()
                            .w(px(380.))
                            .flex_shrink_0()
                            .p_3()
                            .gap_3()
                            .rounded_2xl()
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
                                            .text_color(if active_is_mp4 {
                                                accent
                                            } else {
                                                muted
                                            })
                                            .child(if active_asset.is_none() {
                                                "NOW PLAYING · VIDEO PREVIEW"
                                            } else if active_is_mp4 {
                                                "NOW PLAYING · VIDEO PREVIEW (.MP4)"
                                            } else {
                                                "NOW PLAYING · AUDIO (.MP3)"
                                            }),
                                    )
                                    .child(
                                        Button::new("lib-preview-hide")
                                            .ghost()
                                            .xsmall()
                                            .label("Hide")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.library_ui.show_video_stage = false;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(render_preview_panel(app, cx)),
                    )
                }),
        )
        // Sticky Spotify Bottom Now Playing Bar
        .when_some(active_asset, |page, np| {
            let is_mp4 = !np.format.eq_ignore_ascii_case("mp3");
            let cur_secs = app.preview.current_secs;
            let total_secs = np.duration_secs.max(0.01);
            let frac = (cur_secs / total_secs).clamp(0.0, 1.0) as f32;
            let speed_label = format!("{:.2}x", app.preview.speed)
                .replace(".00x", ".0x")
                .replace("0x", "x");

            page.child(
                h_flex()
                    .w_full()
                    .px_4()
                    .py_3()
                    .gap_4()
                    .items_center()
                    .justify_between()
                    .rounded_2xl()
                    .border_1()
                    .border_color(accent)
                    .bg(sec_bg)
                    .child(
                        h_flex()
                            .w(px(300.))
                            .min_w_0()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .w(px(42.))
                                    .h(px(42.))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_xl()
                                    .bg(accent)
                                    .text_sm()
                                    .font_bold()
                                    .text_color(accent_fg)
                                    .child(if is_mp4 { "▶" } else { "♪" }),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_bold()
                                            .truncate()
                                            .child(np.file_name.clone()),
                                    )
                                    .child(div().text_xs().text_color(muted).truncate().child(
                                        format!(
                                            "Playlist: {} · {} · .{}",
                                            np.vault_name,
                                            np.category_name,
                                            np.format.to_uppercase()
                                        ),
                                    )),
                            ),
                    )
                    // Center Transport Controls + Progress Bar
                    .child(
                        v_flex()
                            .flex_1()
                            .items_center()
                            .gap_1p5()
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        Button::new("lib-np-prev")
                                            .ghost()
                                            .small()
                                            .icon(IconName::ChevronLeft)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                if let Some(prev) = prev_track.clone() {
                                                    if !prev.format.eq_ignore_ascii_case("mp3") {
                                                        this.library_ui.show_video_stage = true;
                                                    }
                                                    this.select_and_play_asset(prev, window, cx);
                                                }
                                            })),
                                    )
                                    .child(
                                        h_flex()
                                            .id("lib-np-play")
                                            .w(px(34.))
                                            .h(px(34.))
                                            .items_center()
                                            .justify_center()
                                            .rounded_full()
                                            .bg(accent)
                                            .text_color(accent_fg)
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                if is_mp4 {
                                                    this.toggle_video_play_pause(window, cx);
                                                } else {
                                                    this.toggle_audio_play_pause(window, cx);
                                                }
                                            }))
                                            .child(Icon::new(if is_playing {
                                                IconName::Pause
                                            } else {
                                                IconName::Play
                                            })),
                                    )
                                    .child(
                                        Button::new("lib-np-next")
                                            .ghost()
                                            .small()
                                            .icon(IconName::ChevronRight)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                if let Some(next) = next_track.clone() {
                                                    if !next.format.eq_ignore_ascii_case("mp3") {
                                                        this.library_ui.show_video_stage = true;
                                                    }
                                                    this.select_and_play_asset(next, window, cx);
                                                }
                                            })),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .max_w(px(460.))
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format_duration(cur_secs)),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .h(px(5.))
                                            .rounded_full()
                                            .bg(border_col)
                                            .overflow_hidden()
                                            .child(
                                                div()
                                                    .h_full()
                                                    .w(relative(frac))
                                                    .rounded_full()
                                                    .bg(accent),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format_duration(total_secs)),
                                    ),
                            ),
                    )
                    // Right quick toggle
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .px_2p5()
                                    .py_1()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(border_col)
                                    .text_xs()
                                    .font_bold()
                                    .child(speed_label),
                            )
                            .child(
                                Button::new("lib-np-stage-toggle")
                                    .outline()
                                    .small()
                                    .label(if show_video_stage {
                                        "Video Preview: ON"
                                    } else {
                                        "Video Preview: OFF"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.library_ui.show_video_stage =
                                            !this.library_ui.show_video_stage;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
        })
}
