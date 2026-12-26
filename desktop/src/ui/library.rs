//! The Library: the link bar, playlists and categories, the clip list and the chosen clip.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::domain::{
    CATEGORY_COLOR_PALETTE, Category, MediaAsset, MediaPlatform, SPLIT_CHUNK_SECS, VaultFolder,
    VaultSnapshot, format_bytes, vault_folder_to_category_name,
};
use crate::i18n::{Lang, tr};
use crate::services::backend::{open_in_native_player, reveal_in_explorer};
use crate::ui::DoClipApp;
use crate::ui::common::{PageId, parse_hex_color};
use crate::ui::components::{ButtonKind, Look};
use crate::ui::modals::{ActiveModal, ManageTab};
use crate::ui::preview::{Stepping, render_player};

/// Width of each column of the clip list, in design units.
const SOURCE_W: f32 = 128.0;
const CATEGORY_W: f32 = 150.0;
const DURATION_W: f32 = 88.0;
const SIZE_W: f32 = 104.0;
const QUALITY_W: f32 = 104.0;
const ROW_H: f32 = 70.0;
const THUMB_W: f32 = 100.0;
const THUMB_H: f32 = 56.0;

/// Which kind of media the list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatFilter {
    All,
    Video,
    Audio,
}

impl FormatFilter {
    const ALL: [Self; 3] = [Self::All, Self::Video, Self::Audio];

    fn admits(self, asset: &MediaAsset) -> bool {
        match self {
            Self::All => true,
            Self::Video => !is_audio(asset),
            Self::Audio => is_audio(asset),
        }
    }
}

/// The row whose menu is open: its button stays visible while the pointer is over the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuOwner {
    Playlist(i64),
    Clip(i64),
}

pub struct LibraryUiState {
    pub search_input: Entity<InputState>,
    /// The link bar above the library.
    pub link_input: Entity<InputState>,
    /// `None` means every playlist.
    pub selected_vault_id: Option<i64>,
    pub selected_category_id: Option<i64>,
    pub format_filter: FormatFilter,
    menu_open: Option<MenuOwner>,
    scroll: UniformListScrollHandle,
    _link_sub: Subscription,
}

impl LibraryUiState {
    pub fn new(lang: Lang, window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(tr(lang, "ui.lib.search")));
        let link_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(tr(lang, "ui.link.hint")));
        let _link_sub = cx.subscribe_in(&link_input, window, |app, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                app.download_from_link(window, cx);
            }
        });
        Self {
            search_input,
            link_input,
            selected_vault_id: None,
            selected_category_id: None,
            format_filter: FormatFilter::All,
            menu_open: None,
            scroll: UniformListScrollHandle::new(),
            _link_sub,
        }
    }
}

impl LibraryUiState {
    /// Drops a chosen playlist or category that was deleted, which would leave the list empty.
    pub(crate) fn forget_missing(&mut self, snapshot: &VaultSnapshot) {
        self.selected_vault_id =
            existing(self.selected_vault_id, snapshot.vaults.iter().map(|v| v.id));
        self.selected_category_id = existing(
            self.selected_category_id,
            snapshot.categories.iter().map(|c| c.id),
        );
    }
}

/// `chosen`, while it is still one of `ids`.
fn existing(chosen: Option<i64>, mut ids: impl Iterator<Item = i64>) -> Option<i64> {
    chosen.filter(|id| ids.any(|other| other == *id))
}

fn is_audio(asset: &MediaAsset) -> bool {
    asset.format.eq_ignore_ascii_case("mp3")
}

/// Indexes of the clips the list shows, in library order.
fn listed_clips(
    assets: &[MediaAsset],
    vault: Option<i64>,
    category: Option<i64>,
    format: FormatFilter,
    query: &str,
) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    assets
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            vault.is_none_or(|id| a.vault_id == id)
                && category.is_none_or(|id| a.category_id == Some(id))
                && format.admits(a)
                && (query.is_empty()
                    || a.title.to_lowercase().contains(&query)
                    || a.file_name.to_lowercase().contains(&query)
                    || a.category_name.to_lowercase().contains(&query))
        })
        .map(|(index, _)| index)
        .collect()
}

/// The columns next to the name. They leave one by one as the list gets narrower.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Columns {
    source: bool,
    category: bool,
    duration: bool,
    quality: bool,
}

impl Columns {
    /// `width` is the width of the list in design units.
    fn fitting(width: f32) -> Self {
        Self {
            source: width > 1080.0,
            category: width > 860.0,
            duration: width > 700.0,
            quality: width > 1280.0,
        }
    }
}

fn source_label(asset: &MediaAsset, lang: Lang) -> SharedString {
    if is_audio(asset) {
        return tr(lang, "ui.source.audio").into();
    }
    match asset.platform.parse::<MediaPlatform>() {
        Ok(MediaPlatform::Local) => tr(lang, "ui.source.upload").into(),
        Ok(MediaPlatform::Edited) => tr(lang, "ui.source.cut").into(),
        Ok(MediaPlatform::Split60) => tr(lang, "ui.source.split").into(),
        Ok(platform) => platform.display_name().into(),
        Err(_) => asset.platform.clone().into(),
    }
}

fn quality_label(asset: &MediaAsset) -> String {
    if is_audio(asset) {
        "MP3".to_string()
    } else if asset.height > 0 {
        format!("{}p", asset.height)
    } else {
        "MP4".to_string()
    }
}

/// Categories are stored in capitals; people read `Sci fi`.
fn category_title(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
    })
}

/// Total length of a list, such as `1 h 06 min`.
fn total_time(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    let (hours, minutes) = (total / 3600, total % 3600 / 60);
    if hours > 0 {
        format!("{hours} h {minutes:02} min")
    } else if minutes > 0 {
        format!("{minutes} min")
    } else {
        format!("{total} s")
    }
}

/// `one` or `many` with the number in place of `{n}`.
fn counted(lang: Lang, count: usize, one: &str, many: &str) -> String {
    tr(lang, if count == 1 { one } else { many }).replace("{n}", &count.to_string())
}

/// The last three parts of a clip path: playlist, `video` or `audio`, and file.
fn short_path(path: &str) -> String {
    let parts: Vec<String> = Path::new(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let from = parts.len().saturating_sub(3);
    parts[from..].join(std::path::MAIN_SEPARATOR_STR)
}

fn short_url(url: &str) -> &str {
    url.trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
}

fn monogram(name: &str) -> String {
    name.rsplit('/')
        .next()
        .unwrap_or(name)
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(2)
        .collect::<String>()
        .to_ascii_uppercase()
}

/// Color of the category linked to a playlist, or one from the palette.
fn playlist_color<'a>(name: &str, index: usize, categories: &'a [Category]) -> &'a str {
    let linked = vault_folder_to_category_name(name);
    categories
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(&linked))
        .map_or_else(
            || CATEGORY_COLOR_PALETTE[index % CATEGORY_COLOR_PALETTE.len()],
            |c| c.color.as_str(),
        )
}

impl DoClipApp {
    fn listed(&self, cx: &App) -> Vec<usize> {
        let ui = &self.library_ui;
        listed_clips(
            &self.snapshot.assets,
            ui.selected_vault_id,
            ui.selected_category_id,
            ui.format_filter,
            &ui.search_input.read(cx).value(),
        )
    }

    /// Keeps the chosen clip inside what the list shows, without starting to play it.
    fn sync_library_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let listed = self.listed(cx);
        let shown = self.preview.asset.as_ref().is_some_and(|current| {
            listed
                .iter()
                .any(|&i| self.snapshot.assets[i].id == current.id)
        });
        if !shown && let Some(first) = listed.first().map(|&i| self.snapshot.assets[i].clone()) {
            self.detach_session();
            self.show_in_preview(first, window);
        }
    }

    fn choose_playlist(&mut self, vault: Option<i64>, window: &mut Window, cx: &mut Context<Self>) {
        self.library_ui.selected_vault_id = vault;
        self.library_ui.selected_category_id = None;
        self.sync_library_preview(window, cx);
        cx.notify();
    }

    fn toggle_category(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        if self.library_ui.selected_category_id == Some(id) {
            self.library_ui.selected_category_id = None;
        } else {
            self.library_ui.selected_category_id = Some(id);
            // A playlist with nothing in this category would show an empty list.
            if let Some(vid) = self.library_ui.selected_vault_id
                && !self
                    .snapshot
                    .assets
                    .iter()
                    .any(|a| a.vault_id == vid && a.category_id == Some(id))
            {
                self.library_ui.selected_vault_id = None;
            }
        }
        self.sync_library_preview(window, cx);
        cx.notify();
    }

    fn choose_format(&mut self, format: FormatFilter, window: &mut Window, cx: &mut Context<Self>) {
        self.library_ui.format_filter = format;
        // A category that hides every clip of the chosen kind is dropped.
        if let Some(category) = self.library_ui.selected_category_id
            && listed_clips(
                &self.snapshot.assets,
                self.library_ui.selected_vault_id,
                Some(category),
                format,
                "",
            )
            .is_empty()
        {
            self.library_ui.selected_category_id = None;
        }
        self.sync_library_preview(window, cx);
        cx.notify();
    }

    /// Takes the pasted link to the download screen of its site.
    pub(crate) fn download_from_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let link = self
            .library_ui
            .link_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if !link.is_empty() {
            let Some(platform) = MediaPlatform::detect_from_url(&link) else {
                self.toast_error(tr(self.lang, "ui.link.unknown"), window, cx);
                return;
            };
            self.download_ui.platform = platform;
        }
        self.navigate_to(PageId::Download, window, cx);
        if !link.is_empty() {
            self.download_ui
                .url_input
                .update(cx, |input, cx| input.set_value(link, window, cx));
            self.library_ui
                .link_input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    fn move_clip(
        &mut self,
        asset: &MediaAsset,
        vault_id: i64,
        category_id: Option<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = Path::new(&asset.file_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&asset.title)
            .to_string();
        let id = asset.id;
        self.halt_session_if(|a| a.id == id, cx);
        match self
            .backend
            .edit_asset_full(id, &name, Some(&name), category_id, Some(vault_id))
        {
            Ok(()) => {
                self.reload_snapshot();
                self.toast_success(tr(self.lang, "ui.clip.moved"), window, cx);
            }
            Err(err) => self.toast_error(err, window, cx),
        }
    }

    fn copy_text(
        &mut self,
        value: String,
        done: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.write_to_clipboard(ClipboardItem::new_string(value));
        self.toast_success(tr(self.lang, done), window, cx);
    }

    fn ask_to_delete_clip(&mut self, asset: &MediaAsset, cx: &mut Context<Self>) {
        self.active_modal = Some(ActiveModal::ConfirmDeleteAsset {
            asset_id: asset.id,
            title: asset.title.clone(),
            file_name: asset.file_name.clone(),
        });
        cx.notify();
    }

    fn set_menu_open(&mut self, owner: MenuOwner, open: bool, cx: &mut Context<Self>) {
        self.library_ui.menu_open = open.then_some(owner);
        cx.notify();
    }

    fn reveal(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(err) = reveal_in_explorer(path) {
            self.toast_error(err, window, cx);
        }
    }
}

/// Opens a native image picker on its own thread (a Win32 COM dialog must not re-enter GPUI) and
/// imports the chosen cover.
pub fn pick_and_import_playlist_cover(
    app: &mut DoClipApp,
    vault_id: i64,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    let lang = app.lang;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("doclip-pick-playlist-cover".into())
        .spawn(move || {
            let picked = rfd::FileDialog::new()
                .set_title(tr(lang, "ui.pick.cover"))
                .add_filter("PNG, JPG, WebP", &["png", "jpg", "jpeg", "webp"])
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
            Ok(_) => {
                app.reload_snapshot();
                app.toast_success(tr(app.lang, "ui.toast.cover_saved"), window, cx);
            }
            Err(err) => app.toast_error(err, window, cx),
        });
    })
    .detach();
}

/// Removes a playlist's own cover.
pub fn clear_playlist_cover(
    app: &mut DoClipApp,
    vault_id: i64,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    match app.backend.clear_vault_cover(vault_id) {
        Ok(()) => {
            app.reload_snapshot();
            app.toast_success(tr(app.lang, "ui.toast.cover_removed"), window, cx);
        }
        Err(err) => app.toast_error(err, window, cx),
    }
}

/// Picks a video or audio file on its own thread and imports it into the playlist, compressing it
/// in the background.
pub fn pick_and_upload_media(
    app: &mut DoClipApp,
    vault_id: Option<i64>,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    if app.uploading_media {
        app.toast_warning(tr(app.lang, "ui.toast.upload_running"), window, cx);
        return;
    }

    let lang = app.lang;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("doclip-pick-upload-media".into())
        .spawn(move || {
            let picked = rfd::FileDialog::new()
                .set_title(tr(lang, "ui.pick.media"))
                .add_filter(
                    "MP4, MOV, MKV, WebM, MP3, WAV, M4A",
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
            app.toast_success(tr(app.lang, "ui.toast.uploading"), window, cx);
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
                    let done = tr(app.lang, "ui.toast.uploaded")
                        .replace("{name}", &asset.title)
                        .replace("{playlist}", &asset.vault_name)
                        .replace("{size}", &format_bytes(asset.size_bytes));
                    app.toast_success(done, window, cx);
                    app.select_and_play_asset(asset, window, cx);
                }
                Err(err) => app.toast_error(err, window, cx),
            }
            cx.notify();
        });
    })
    .detach();
}

/// Compresses every clip of the playlist, or of the library, that is not compressed yet.
pub fn run_batch_compress_media(
    app: &mut DoClipApp,
    vault_id: Option<i64>,
    window: &mut Window,
    cx: &mut Context<DoClipApp>,
) {
    if app.compressing_media {
        app.toast_warning(tr(app.lang, "ui.toast.compress_running"), window, cx);
        return;
    }
    let pending = uncompressed(&app.snapshot.assets, vault_id);
    if pending == 0 {
        app.toast_success(tr(app.lang, "ui.lib.all_compressed"), window, cx);
        return;
    }

    app.compressing_media = true;
    app.toast_success(
        counted(
            app.lang,
            pending,
            "ui.toast.compress_one",
            "ui.toast.compress_many",
        ),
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
                        Ok(summary) => {
                            let done = tr(app.lang, "ui.toast.compressed")
                                .replace("{n}", &summary.compressed_count.to_string())
                                .replace("{size}", &format_bytes(summary.saved_bytes));
                            app.toast_success(done, window, cx);
                        }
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

fn uncompressed(assets: &[MediaAsset], vault: Option<i64>) -> usize {
    assets
        .iter()
        .filter(|a| vault.is_none_or(|id| a.vault_id == id) && !a.compressed)
        .count()
}

/// The title, the link bar, the upload button and the menu of the library.
pub(crate) fn render_library_header(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let pad = look.px(app.view().pad);
    let view = cx.entity();
    let vault = app.library_ui.selected_vault_id;

    h_flex()
        .h(look.px(92.0))
        .w_full()
        .flex_shrink_0()
        .px(pad)
        .gap(pad)
        .child(
            look.text(text::TITLE, look.ui.text, tr(lang, "nav.library"))
                .flex_shrink_0()
                .min_w(look.px(156.0))
                .font_bold(),
        )
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .gap(look.px(8.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .max_w(look.px(860.0))
                        .child(look.input(&app.library_ui.link_input, Some(LucideIcon::Link))),
                )
                .child(
                    look.button(
                        "lib-download",
                        ButtonKind::Primary,
                        Some(LucideIcon::Download),
                        tr(lang, "ui.download"),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.download_from_link(window, cx);
                    })),
                ),
        )
        .child(
            look.button(
                "lib-send-file",
                ButtonKind::Secondary,
                Some(LucideIcon::Upload),
                tr(lang, "ui.send_file"),
            )
            .loading(app.uploading_media)
            .on_click(cx.listener(move |this, _, window, cx| {
                pick_and_upload_media(this, vault, window, cx);
            })),
        )
        .child(
            look.icon_button("lib-more", tr(lang, "ui.more"), LucideIcon::Ellipsis)
                .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                    library_menu(menu, &view, lang, vault)
                }),
        )
}

fn library_menu(
    menu: PopupMenu,
    view: &Entity<DoClipApp>,
    lang: Lang,
    vault: Option<i64>,
) -> PopupMenu {
    let menu = menu
        .item(Look::menu_item(
            tr(lang, "ui.lib.new_playlist"),
            LucideIcon::Plus,
            view,
            |this: &mut DoClipApp, window, cx| this.open_create_vault_modal(window, cx),
        ))
        .item(Look::menu_item(
            tr(lang, "ui.lib.new_category"),
            LucideIcon::Tag,
            view,
            |this: &mut DoClipApp, window, cx| this.open_create_category_modal(window, cx),
        ))
        .item(Look::menu_item(
            tr(lang, "ui.lib.manage"),
            LucideIcon::Settings2,
            view,
            move |this: &mut DoClipApp, window, cx| {
                this.open_manage_library_modal(ManageTab::Playlists, vault, None, window, cx);
            },
        ))
        .separator()
        .item(Look::menu_item(
            tr(lang, "ui.lib.compress"),
            LucideIcon::HardDrive,
            view,
            move |this: &mut DoClipApp, window, cx| {
                run_batch_compress_media(this, vault, window, cx);
            },
        ));
    match vault {
        Some(id) => menu.item(Look::menu_item(
            tr(lang, "ui.lib.scan_folder"),
            LucideIcon::RefreshCw,
            view,
            move |this: &mut DoClipApp, window, cx| this.scan_vault(id, window, cx),
        )),
        None => menu,
    }
}

/// The three columns under the header.
pub(crate) fn render_library_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let listed = Rc::new(app.listed(cx));
    let pad = look.px(app.view().pad);

    h_flex()
        .size_full()
        .items_stretch()
        .gap(pad)
        .child(render_side_column(app, cx))
        .child(render_clip_list(app, Rc::clone(&listed), cx))
        .child(render_clip_panel(app, &listed, cx))
}

/// Heading of a section of the left column, with its button to add one.
fn side_heading(look: Look, title: &'static str, add: Button) -> Div {
    h_flex()
        .w_full()
        .flex_shrink_0()
        .justify_between()
        .pl(look.px(18.0))
        .pr(look.px(8.0))
        .py(look.px(6.0))
        .child(look.text(text::BODY, look.ui.text, title).font_semibold())
        .child(add)
}

/// Keeps a press on a button inside a row from choosing the row.
fn inside_row() -> Div {
    div()
        .flex_shrink_0()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

fn render_side_column(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let ui = look.ui;
    let selected = app.library_ui.selected_vault_id;
    let pending = uncompressed(&app.snapshot.assets, selected);
    let compressing = app.compressing_media;

    let all = playlist_row(
        look,
        "lib-pl-all".into(),
        selected.is_none(),
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(LucideIcon::LayoutGrid)
                    .size(look.px(20.0))
                    .text_color(ui.accent),
            )
            .into_any_element(),
        tr(lang, "ui.lib.all").into(),
        format!(
            "{} · {}",
            counted(
                lang,
                app.snapshot.assets.len(),
                "ui.lib.clips_one",
                "ui.lib.clips_many"
            ),
            format_bytes(app.snapshot.total_size_bytes)
        ),
    )
    .on_click(cx.listener(|this, _, window, cx| this.choose_playlist(None, window, cx)));

    let playlists: Vec<AnyElement> = app
        .snapshot
        .vaults
        .iter()
        .enumerate()
        .map(|(index, vault)| render_playlist(app, index, vault, cx))
        .collect();

    let categories: Vec<AnyElement> = app
        .snapshot
        .categories
        .iter()
        .map(|category| render_category(app, category, cx))
        .collect();

    look.panel()
        .w(look.px(app.view().playlists))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .child(side_heading(
            look,
            tr(lang, "lib.playlists"),
            look.icon_button(
                "lib-new-playlist",
                tr(lang, "ui.lib.new_playlist"),
                LucideIcon::Plus,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_create_vault_modal(window, cx);
            })),
        ))
        .child(
            div().flex_1().min_h_0().child(
                v_flex()
                    .size_full()
                    .overflow_y_scrollbar()
                    .px(look.px(8.0))
                    .pb(look.px(8.0))
                    .gap(look.px(2.0))
                    .child(all)
                    .children(playlists)
                    .child(
                        div()
                            .w_full()
                            .mt(look.px(8.0))
                            .border_t_1()
                            .border_color(ui.line)
                            .child(side_heading(
                                look,
                                tr(lang, "ui.lib.categories"),
                                look.icon_button(
                                    "lib-new-category",
                                    tr(lang, "ui.lib.new_category"),
                                    LucideIcon::Plus,
                                )
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.open_create_category_modal(window, cx);
                                    },
                                )),
                            )),
                    )
                    .children(categories),
            ),
        )
        .child(
            v_flex()
                .w_full()
                .flex_shrink_0()
                .p(look.px(16.0))
                .gap(look.px(10.0))
                .border_t_1()
                .border_color(ui.line)
                .child(look.text(
                    text::LABEL,
                    ui.muted,
                    if pending == 0 {
                        tr(lang, "ui.lib.all_compressed").to_string()
                    } else {
                        counted(lang, pending, "ui.lib.free_one", "ui.lib.free_many")
                    },
                ))
                .child(
                    look.button(
                        "lib-compress",
                        ButtonKind::Secondary,
                        Some(LucideIcon::HardDrive),
                        tr(
                            lang,
                            if compressing {
                                "ui.lib.compressing"
                            } else {
                                "ui.lib.compress"
                            },
                        ),
                    )
                    .w_full()
                    .loading(compressing)
                    .disabled(pending == 0 || compressing)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        run_batch_compress_media(this, selected, window, cx);
                    })),
                ),
        )
}

fn playlist_row(
    look: Look,
    id: SharedString,
    selected: bool,
    cover: AnyElement,
    name: SharedString,
    detail: String,
) -> Stateful<Div> {
    look.row(ElementId::from(id.clone()), selected)
        .group(id)
        .h(look.px(56.0))
        .flex_shrink_0()
        .items_center()
        .gap(look.px(12.0))
        .pl(look.px(12.0))
        .pr(look.px(4.0))
        .child(
            div()
                .size(look.px(40.0))
                .flex_shrink_0()
                .rounded(look.px(5.0))
                .overflow_hidden()
                .bg(look.ui.raised)
                .child(cover),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    look.text(text::BODY, look.ui.text, name)
                        .truncate()
                        .font_semibold(),
                )
                .child(look.text(text::LABEL, look.ui.muted, detail).truncate()),
        )
}

fn render_playlist(
    app: &DoClipApp,
    index: usize,
    vault: &VaultFolder,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let id = vault.id;
    let selected = app.library_ui.selected_vault_id == Some(id);
    let menu_open = app.library_ui.menu_open == Some(MenuOwner::Playlist(id));
    let group: SharedString = format!("lib-pl-{id}").into();
    let has_cover = !vault.cover_image_path.is_empty();
    let cover_path = has_cover
        .then(|| PathBuf::from(&vault.cover_image_path))
        .filter(|p| p.is_file());
    let cover = match cover_path {
        Some(path) => img(path)
            .size_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element(),
        None => {
            let color =
                parse_hex_color(playlist_color(&vault.name, index, &app.snapshot.categories))
                    .unwrap_or(look.ui.muted);
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .border_b_4()
                .border_color(color)
                .child(
                    look.text(text::LABEL, look.ui.text, monogram(&vault.name))
                        .font_bold(),
                )
                .into_any_element()
        }
    };

    let view = cx.entity();
    let view_open = cx.entity();
    let can_delete = app.session_delete_enabled;
    let edited = vault.clone();
    let more = look
        .icon_button(
            ElementId::from(SharedString::from(format!("lib-pl-more-{id}"))),
            tr(lang, "ui.lib.playlist_actions"),
            LucideIcon::Ellipsis,
        )
        .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, _| {
            playlist_menu(menu, &view, lang, &edited, can_delete)
        })
        .on_open_change(move |open, _, cx| {
            let open = *open;
            view_open.update(cx, |this, cx| {
                this.set_menu_open(MenuOwner::Playlist(id), open, cx);
            });
        });

    playlist_row(
        look,
        group.clone(),
        selected,
        cover,
        vault.name.clone().into(),
        format!(
            "{} · {}",
            counted(
                lang,
                vault.asset_count,
                "ui.lib.clips_one",
                "ui.lib.clips_many"
            ),
            format_bytes(vault.size_bytes)
        ),
    )
    .on_click(cx.listener(move |this, _, window, cx| {
        this.choose_playlist(Some(id), window, cx);
    }))
    .child(
        inside_row()
            .when(!selected && !menu_open, |el| {
                el.invisible().group_hover(group, |s| s.visible())
            })
            .child(more),
    )
    .into_any_element()
}

fn playlist_menu(
    menu: PopupMenu,
    view: &Entity<DoClipApp>,
    lang: Lang,
    vault: &VaultFolder,
    can_delete: bool,
) -> PopupMenu {
    let id = vault.id;
    let edited = vault.clone();
    let folder = vault.folder_path.clone();
    let mut menu = menu
        .item(Look::menu_item(
            tr(lang, "ui.lib.edit_playlist"),
            LucideIcon::Pencil,
            view,
            move |this: &mut DoClipApp, window, cx| {
                this.open_edit_vault_modal(edited.clone(), window, cx);
            },
        ))
        .item(Look::menu_item(
            tr(lang, "ui.lib.change_cover"),
            LucideIcon::Image,
            view,
            move |this: &mut DoClipApp, window, cx| {
                pick_and_import_playlist_cover(this, id, window, cx);
            },
        ));
    if !vault.cover_image_path.is_empty() {
        menu = menu.item(Look::menu_item(
            tr(lang, "ui.lib.remove_cover"),
            LucideIcon::X,
            view,
            move |this: &mut DoClipApp, window, cx| clear_playlist_cover(this, id, window, cx),
        ));
    }
    menu = menu
        .item(Look::menu_item(
            tr(lang, "ui.lib.scan_folder"),
            LucideIcon::RefreshCw,
            view,
            move |this: &mut DoClipApp, window, cx| this.scan_vault(id, window, cx),
        ))
        .item(Look::menu_item(
            tr(lang, "ui.lib.copy_folder_path"),
            LucideIcon::Copy,
            view,
            move |this: &mut DoClipApp, window, cx| {
                let full = std::path::absolute(&folder)
                    .unwrap_or_else(|_| PathBuf::from(&folder))
                    .display()
                    .to_string();
                this.copy_text(full, "ui.clip.path_copied", window, cx);
            },
        ))
        .item(Look::menu_item(
            tr(lang, "ui.lib.move_or_delete"),
            LucideIcon::ArrowRight,
            view,
            move |this: &mut DoClipApp, window, cx| {
                this.open_manage_library_modal(ManageTab::Playlists, Some(id), None, window, cx);
            },
        ));
    if can_delete {
        let doomed = vault.clone();
        menu = menu.separator().item(
            Look::menu_item(
                tr(lang, "ui.lib.delete_playlist"),
                LucideIcon::Trash,
                view,
                move |this: &mut DoClipApp, _, cx| {
                    this.active_modal = Some(ActiveModal::ConfirmDeleteVault {
                        vault_id: doomed.id,
                        name: doomed.name.clone(),
                        folder_path: doomed.folder_path.clone(),
                        also_delete_disk: false,
                    });
                    cx.notify();
                },
            )
            .danger(),
        );
    }
    menu
}

fn render_category(
    app: &DoClipApp,
    category: &Category,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let id = category.id;
    let selected = app.library_ui.selected_category_id == Some(id);
    let count = app
        .snapshot
        .assets
        .iter()
        .filter(|a| a.category_id == Some(id))
        .count();
    let dot = parse_hex_color(&category.color).unwrap_or(look.ui.muted);

    look.row(
        ElementId::from(SharedString::from(format!("lib-cat-{id}"))),
        selected,
    )
    .h(look.px(38.0))
    .flex_shrink_0()
    .items_center()
    .gap(look.px(12.0))
    .pl(look.px(14.0))
    .pr(look.px(10.0))
    .on_click(cx.listener(move |this, _, window, cx| this.toggle_category(id, window, cx)))
    .child(
        div()
            .size(look.px(11.0))
            .flex_shrink_0()
            .rounded_full()
            .bg(dot),
    )
    .child(
        look.text(text::BODY, look.ui.text, category_title(&category.name))
            .flex_1()
            .truncate(),
    )
    .child(look.text(text::SUPPORT, look.ui.muted, count.to_string()))
    .when(selected, |row| {
        row.child(
            inside_row().child(
                look.icon_button(
                    ElementId::from(SharedString::from(format!("lib-cat-manage-{id}"))),
                    tr(lang, "ui.lib.manage_category"),
                    LucideIcon::Settings2,
                )
                .h(look.px(32.0))
                .w(look.px(32.0))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_manage_library_modal(
                        ManageTab::Categories,
                        None,
                        Some(id),
                        window,
                        cx,
                    );
                })),
            ),
        )
    })
    .into_any_element()
}

fn render_clip_list(app: &DoClipApp, listed: Rc<Vec<usize>>, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let ui = look.ui;
    let library = &app.library_ui;
    let columns = Columns::fitting(app.view().list);

    let playlist = library
        .selected_vault_id
        .and_then(|id| app.snapshot.vaults.iter().find(|v| v.id == id));
    let title = playlist.map_or_else(
        || tr(lang, "lib.all_playlists").to_string(),
        |v| v.name.clone(),
    );
    let clips = listed.iter().filter_map(|&i| app.snapshot.assets.get(i));
    let audios = clips.clone().filter(|a| is_audio(a)).count();
    let videos = listed.len() - audios;
    let seconds: f64 = clips.map(|a| a.duration_secs.max(0.0)).sum();
    let mut detail = format!(
        "{} · {} · {} · {}",
        counted(lang, listed.len(), "ui.lib.clips_one", "ui.lib.clips_many"),
        counted(lang, videos, "ui.lib.videos_one", "ui.lib.videos_many"),
        counted(lang, audios, "ui.lib.audios_one", "ui.lib.audios_many"),
        total_time(seconds)
    );
    if let Some(description) = playlist
        .map(|v| v.description.trim())
        .filter(|d| !d.is_empty())
    {
        detail = format!("{detail} · {description}");
    }

    let playing = app.preview.playing;
    let first = listed.first().map(|&i| app.snapshot.assets[i].clone());
    let play = look
        .button(
            "lib-play",
            ButtonKind::Secondary,
            Some(if playing {
                LucideIcon::Pause
            } else {
                LucideIcon::Play
            }),
            tr(
                lang,
                if playing {
                    "ui.lib.pause"
                } else {
                    "ui.lib.play"
                },
            ),
        )
        .disabled(!playing && first.is_none())
        .on_click(cx.listener(move |this, _, window, cx| {
            if this.preview.playing {
                if this.preview.is_audio() {
                    this.toggle_audio_play_pause(window, cx);
                } else {
                    this.toggle_video_play_pause(window, cx);
                }
            } else if let Some(clip) = first.clone() {
                this.select_and_play_asset(clip, window, cx);
            }
        }));

    let active_format = FormatFilter::ALL
        .iter()
        .position(|f| *f == library.format_filter)
        .unwrap_or(0);
    let view = cx.entity();
    let formats = look.segmented(
        "lib-format",
        &[
            tr(lang, "ui.lib.tab_all").into(),
            tr(lang, "ui.lib.tab_videos").into(),
            tr(lang, "ui.lib.tab_audios").into(),
        ],
        active_format,
        move |index, window, cx| {
            view.update(cx, |this, cx| {
                this.choose_format(FormatFilter::ALL[index], window, cx);
            });
        },
    );

    let category = library
        .selected_category_id
        .and_then(|id| app.snapshot.categories.iter().find(|c| c.id == id));
    let category_chip = category.map(|category| {
        let id = category.id;
        let label =
            tr(lang, "ui.lib.category_filter").replace("{name}", &category_title(&category.name));
        look.chip("lib-category-chip", label, true)
            .child(Icon::new(LucideIcon::X).size(look.px(16.0)))
            .tooltip(tr(lang, "ui.lib.clear_filter"))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.toggle_category(id, window, cx);
            }))
    });

    let heading = |label: &'static str, width: f32| {
        look.text(text::LABEL, ui.muted, label)
            .w(look.px(width))
            .flex_shrink_0()
            .font_semibold()
    };
    let column_heads = h_flex()
        .w_full()
        .flex_shrink_0()
        .h(look.px(38.0))
        .px(look.px(19.0))
        .border_b_1()
        .border_color(ui.line)
        .child(
            look.text(text::LABEL, ui.muted, tr(lang, "ui.col.name"))
                .flex_1()
                .font_semibold(),
        )
        .when(columns.source, |h| {
            h.child(heading(tr(lang, "ui.col.source"), SOURCE_W))
        })
        .when(columns.category, |h| {
            h.child(heading(tr(lang, "ui.col.category"), CATEGORY_W))
        })
        .when(columns.duration, |h| {
            h.child(heading(tr(lang, "ui.col.duration"), DURATION_W))
        })
        .child(heading(tr(lang, "ui.col.size"), SIZE_W))
        .when(columns.quality, |h| {
            h.child(heading(tr(lang, "ui.col.quality"), QUALITY_W))
        });

    let body = if listed.is_empty() {
        let (message, hint) = if app.snapshot.assets.is_empty() {
            ("ui.lib.empty", Some("ui.lib.empty_hint"))
        } else if playlist.is_some_and(|v| v.asset_count == 0) {
            ("ui.lib.empty_playlist", Some("ui.lib.empty_hint"))
        } else {
            ("ui.lib.no_match", None)
        };
        v_flex()
            .flex_1()
            .min_h_0()
            .items_center()
            .justify_center()
            .gap(look.px(8.0))
            .p(look.px(24.0))
            .child(
                look.text(text::BODY, ui.text, tr(lang, message))
                    .font_semibold(),
            )
            .when_some(hint, |el, hint| {
                el.child(look.text(text::SUPPORT, ui.muted, tr(lang, hint)))
            })
            .into_any_element()
    } else {
        let rows = Rc::clone(&listed);
        uniform_list(
            "lib-clips",
            listed.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|position| rows.get(position))
                    .filter_map(|&index| this.snapshot.assets.get(index))
                    .map(|asset| render_clip_row(this, asset, columns, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&library.scroll)
        .flex_1()
        .min_h_0()
        .into_any_element()
    };

    look.panel()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(
            h_flex()
                .w_full()
                .flex_shrink_0()
                .justify_between()
                .gap(look.px(16.0))
                .px(look.px(20.0))
                .pt(look.px(16.0))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            look.text(text::SECTION, ui.text, title)
                                .truncate()
                                .font_bold(),
                        )
                        .child(look.text(text::SUPPORT, ui.muted, detail).truncate()),
                )
                .child(play),
        )
        .child(
            h_flex()
                .w_full()
                .flex_shrink_0()
                .gap(look.px(12.0))
                .px(look.px(20.0))
                .py(look.px(12.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(look.input(&library.search_input, Some(LucideIcon::Search))),
                )
                .child(formats),
        )
        .when_some(category_chip, |panel, chip| {
            panel.child(
                h_flex()
                    .flex_shrink_0()
                    .px(look.px(20.0))
                    .pb(look.px(8.0))
                    .child(chip),
            )
        })
        .child(column_heads)
        .child(body)
}

/// Picture of a clip, or what kind it is when there is none.
fn thumbnail(look: Look, asset: &MediaAsset, show_duration: bool) -> Div {
    let picture = (!asset.thumbnail_path.is_empty())
        .then(|| PathBuf::from(&asset.thumbnail_path))
        .filter(|p| p.is_file());
    div()
        .relative()
        .w(look.px(THUMB_W))
        .h(look.px(THUMB_H))
        .flex_shrink_0()
        .rounded(look.px(5.0))
        .overflow_hidden()
        .bg(look.ui.raised)
        .flex()
        .items_center()
        .justify_center()
        .child(match picture {
            Some(path) => img(path)
                .size_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            None => Icon::new(if is_audio(asset) {
                LucideIcon::AudioLines
            } else {
                LucideIcon::Film
            })
            .size(look.px(26.0))
            .text_color(look.ui.muted)
            .into_any_element(),
        })
        .when(show_duration, |el| {
            el.child(
                div()
                    .absolute()
                    .right(look.px(4.0))
                    .bottom(look.px(4.0))
                    .px(look.px(5.0))
                    .rounded(look.px(4.0))
                    .bg(hsla(0.0, 0.0, 0.0, 0.8))
                    .child(look.text(
                        text::LABEL,
                        gpui_kit::white(),
                        crate::domain::format_duration(asset.duration_secs),
                    )),
            )
        })
}

fn render_clip_row(
    app: &DoClipApp,
    asset: &MediaAsset,
    columns: Columns,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let ui = look.ui;
    let id = asset.id;
    let selected = app.preview.asset.as_ref().is_some_and(|a| a.id == id);
    let menu_open = app.library_ui.menu_open == Some(MenuOwner::Clip(id));
    let group: SharedString = format!("lib-clip-{id}").into();

    let cell = |width: f32, value: String| {
        look.text(text::SUPPORT, ui.muted, value)
            .w(look.px(width))
            .flex_shrink_0()
            .truncate()
    };
    let cells = h_flex()
        .flex_shrink_0()
        .when(menu_open, |el| el.invisible())
        .group_hover(group.clone(), |s| s.invisible())
        .when(columns.source, |el| {
            el.child(cell(SOURCE_W, source_label(asset, lang).into()))
        })
        .when(columns.category, |el| {
            let dot = parse_hex_color(&asset.category_color).unwrap_or(ui.muted);
            el.child(
                h_flex()
                    .w(look.px(CATEGORY_W))
                    .flex_shrink_0()
                    .gap(look.px(8.0))
                    .child(
                        div()
                            .size(look.px(10.0))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(dot),
                    )
                    .child(
                        look.text(text::SUPPORT, ui.text, category_title(&asset.category_name))
                            .truncate(),
                    ),
            )
        })
        .when(columns.duration, |el| {
            el.child(cell(
                DURATION_W,
                crate::domain::format_duration(asset.duration_secs),
            ))
        })
        .child(
            h_flex()
                .w(look.px(SIZE_W))
                .flex_shrink_0()
                .gap(look.px(6.0))
                .child(look.text(text::SUPPORT, ui.muted, format_bytes(asset.size_bytes)))
                .when(asset.compressed, |el| {
                    let tip = tr(lang, "ui.clip.compressed");
                    el.child(
                        div()
                            .id(ElementId::from(SharedString::from(format!(
                                "lib-compressed-{id}"
                            ))))
                            .child(
                                Icon::new(LucideIcon::Check)
                                    .size(look.px(14.0))
                                    .text_color(ui.ok),
                            )
                            .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx)),
                    )
                }),
        )
        .when(columns.quality, |el| {
            el.child(cell(QUALITY_W, quality_label(asset)))
        });

    let view = cx.entity();
    let view_open = cx.entity();
    let can_delete = app.session_delete_enabled;
    let menu_asset = asset.clone();
    let more = look
        .icon_button(
            ElementId::from(SharedString::from(format!("lib-clip-more-{id}"))),
            tr(lang, "ui.clip.actions"),
            LucideIcon::Ellipsis,
        )
        .bg(ui.card)
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            clip_menu(menu, &view, lang, &menu_asset, can_delete)
        })
        .on_open_change(move |open, _, cx| {
            let open = *open;
            view_open.update(cx, |this, cx| {
                this.set_menu_open(MenuOwner::Clip(id), open, cx);
            });
        });
    let video = !is_audio(asset);
    let long = asset.duration_secs > SPLIT_CHUNK_SECS;
    let actions = inside_row()
        .absolute()
        .right(look.px(12.0))
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .gap(look.px(2.0))
        .when(!menu_open, |el| {
            el.invisible().group_hover(group.clone(), |s| s.visible())
        })
        .when(video, |el| {
            el.child(
                look.icon_button(
                    ElementId::from(SharedString::from(format!("lib-clip-edit-{id}"))),
                    tr(lang, "ui.clip.edit_video"),
                    LucideIcon::Scissors,
                )
                .bg(ui.card)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_asset_in_editor(id, PageId::EditVideo, window, cx);
                })),
            )
        })
        .when(video && long, |el| {
            el.child(
                look.icon_button(
                    ElementId::from(SharedString::from(format!("lib-clip-split-{id}"))),
                    tr(lang, "ui.clip.split"),
                    LucideIcon::Timer,
                )
                .bg(ui.card)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_asset_in_editor(id, PageId::Split60, window, cx);
                })),
            )
        })
        .child(more);

    let clip = asset.clone();
    div()
        .w_full()
        .h(look.px(ROW_H))
        .px(look.px(4.0))
        .py(look.px(2.0))
        .child(
            look.row(ElementId::from(group.clone()), selected)
                .group(group)
                .h_full()
                .items_center()
                .gap(look.px(16.0))
                .px(look.px(14.0))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_and_play_asset(clip.clone(), window, cx);
                }))
                .child(thumbnail(look, asset, !columns.duration))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            look.text(text::BODY, ui.text, asset.title.clone())
                                .truncate()
                                .font_semibold(),
                        )
                        .child(
                            look.text(text::SUPPORT, ui.muted, asset.vault_name.clone())
                                .truncate(),
                        ),
                )
                .child(cells)
                .child(actions),
        )
        .into_any_element()
}

fn clip_menu(
    menu: PopupMenu,
    view: &Entity<DoClipApp>,
    lang: Lang,
    asset: &MediaAsset,
    can_delete: bool,
) -> PopupMenu {
    let id = asset.id;
    let renamed = asset.clone();
    let mut menu = menu.item(Look::menu_item(
        tr(lang, "ui.clip.rename"),
        LucideIcon::Pencil,
        view,
        move |this: &mut DoClipApp, window, cx| {
            this.open_edit_asset_modal(renamed.clone(), window, cx);
        },
    ));
    if !is_audio(asset) {
        menu = menu.item(Look::menu_item(
            tr(lang, "ui.clip.save_mp3"),
            LucideIcon::Music,
            view,
            move |this: &mut DoClipApp, window, cx| {
                this.extract_preview_audio_mp3(id, window, cx);
            },
        ));
    }
    let shown = PathBuf::from(&asset.file_path);
    let copied = asset.file_path.clone();
    let external = shown.clone();
    menu = menu
        .item(Look::menu_item(
            tr(lang, "ui.clip.open_folder"),
            LucideIcon::Folder,
            view,
            move |this: &mut DoClipApp, window, cx| this.reveal(&shown, window, cx),
        ))
        .item(Look::menu_item(
            tr(lang, "ui.player.external"),
            LucideIcon::ExternalLink,
            view,
            move |this: &mut DoClipApp, window, cx| {
                if let Err(err) = open_in_native_player(&external) {
                    this.toast_error(err, window, cx);
                }
            },
        ))
        .item(Look::menu_item(
            tr(lang, "ui.clip.copy_path"),
            LucideIcon::Copy,
            view,
            move |this: &mut DoClipApp, window, cx| {
                this.copy_text(copied.clone(), "ui.clip.path_copied", window, cx);
            },
        ));
    if can_delete {
        let doomed = asset.clone();
        menu = menu.separator().item(
            Look::menu_item(
                tr(lang, "ui.clip.delete"),
                LucideIcon::Trash,
                view,
                move |this: &mut DoClipApp, _, cx| this.ask_to_delete_clip(&doomed, cx),
            )
            .danger(),
        );
    }
    menu
}

/// Previous and next clip of the list around the chosen one; `next` wraps to the first.
fn neighbors(app: &DoClipApp, listed: &[usize]) -> Stepping {
    let assets = &app.snapshot.assets;
    let current = app
        .preview
        .asset
        .as_ref()
        .and_then(|a| listed.iter().position(|&i| assets[i].id == a.id));
    let at = |position: usize| listed.get(position).map(|&i| assets[i].clone());
    Stepping {
        previous: current.and_then(|p| p.checked_sub(1)).and_then(at),
        next: current.and_then(|p| at(p + 1)).or_else(|| at(0)),
    }
}

impl DoClipApp {
    /// Plays a neighbor of the chosen clip and keeps its row on screen.
    pub(crate) fn step_library(
        &mut self,
        asset: MediaAsset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(position) = self
            .listed(cx)
            .iter()
            .position(|&i| self.snapshot.assets[i].id == asset.id)
        {
            self.library_ui
                .scroll
                .scroll_to_item(position, ScrollStrategy::Nearest);
        }
        self.select_and_play_asset(asset, window, cx);
    }
}

fn detail_row(look: Look, label: &'static str, value: String, action: Option<AnyElement>) -> Div {
    h_flex()
        .w_full()
        .flex_shrink_0()
        .h(look.px(48.0))
        .gap(look.px(8.0))
        .border_t_1()
        .border_color(look.ui.line)
        .child(
            look.text(text::SUPPORT, look.ui.muted, label)
                .w(look.px(96.0))
                .flex_shrink_0(),
        )
        .child(
            look.text(text::SUPPORT, look.ui.text, value)
                .flex_1()
                .truncate(),
        )
        .children(action)
}

fn render_clip_panel(app: &DoClipApp, listed: &[usize], cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let ui = look.ui;
    let view_layout = app.view();
    let width = look.px(view_layout.aside);
    let panel = look
        .panel()
        .w(width)
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col();

    let Some(asset) = app.preview.asset.clone() else {
        return panel.items_center().justify_center().child(look.text(
            text::BODY,
            ui.muted,
            tr(lang, "ui.lib.no_clip"),
        ));
    };
    let player_height = look.px((view_layout.aside * 9.0 / 16.0).round());
    let stepping = neighbors(app, listed);
    let player = render_player(app, stepping, width - px(2.0), player_height, cx);

    let id = asset.id;
    let video = !is_audio(&asset);
    let mut meta = vec![quality_label(&asset), format_bytes(asset.size_bytes)];
    if !asset.created_at.is_empty() {
        meta.push(tr(lang, "ui.clip.added").replace("{date}", &asset.created_at));
    }

    let renamed = asset.clone();
    let external = PathBuf::from(&asset.file_path);
    let title_row = h_flex()
        .w_full()
        .gap(look.px(8.0))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    look.text(text::SECTION, ui.text, asset.title.clone())
                        .truncate()
                        .font_bold(),
                )
                .child(look.text(text::SUPPORT, ui.muted, meta.join(" · "))),
        )
        .child(
            look.icon_button(
                "lib-clip-rename",
                tr(lang, "ui.clip.rename"),
                LucideIcon::Pencil,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_edit_asset_modal(renamed.clone(), window, cx);
            })),
        )
        .child(
            look.icon_button(
                "lib-clip-external",
                tr(lang, "ui.player.external"),
                LucideIcon::ExternalLink,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Err(err) = open_in_native_player(&external) {
                    this.toast_error(err, window, cx);
                }
            })),
        );

    let folder = PathBuf::from(&asset.file_path);
    let action = |button: Button| div().flex_1().min_w_0().child(button.w_full());
    let mut actions: Vec<Div> = Vec::new();
    if video {
        actions.push(action(
            look.button(
                "lib-clip-edit",
                ButtonKind::Secondary,
                Some(LucideIcon::Scissors),
                tr(lang, "ui.clip.edit"),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_asset_in_editor(id, PageId::EditVideo, window, cx);
            })),
        ));
        if asset.duration_secs > SPLIT_CHUNK_SECS {
            actions.push(action(
                look.button(
                    "lib-clip-split",
                    ButtonKind::Secondary,
                    Some(LucideIcon::Timer),
                    tr(lang, "ui.clip.split"),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_asset_in_editor(id, PageId::Split60, window, cx);
                })),
            ));
        }
        let extracting = app.preview.extracting_mp3;
        actions.push(action(
            look.button(
                "lib-clip-mp3",
                ButtonKind::Secondary,
                Some(LucideIcon::Music),
                tr(
                    lang,
                    if extracting {
                        "ui.clip.saving_mp3"
                    } else {
                        "ui.clip.save_mp3"
                    },
                ),
            )
            .loading(extracting)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.extract_preview_audio_mp3(id, window, cx);
            })),
        ));
    }
    actions.push(action(
        look.button(
            "lib-clip-folder",
            ButtonKind::Secondary,
            Some(LucideIcon::Folder),
            tr(lang, "ui.clip.open_folder"),
        )
        .on_click(cx.listener(move |this, _, window, cx| this.reveal(&folder, window, cx))),
    ));
    let mut grid = v_flex().w_full().gap(look.px(10.0));
    let mut buttons = actions.into_iter();
    while let Some(first) = buttons.next() {
        grid = grid.child(
            h_flex()
                .w_full()
                .gap(look.px(10.0))
                .child(first)
                .children(buttons.next()),
        );
    }

    let small = |button: Button| button.w(look.px(40.0)).h(look.px(40.0)).into_any_element();

    let view = cx.entity();
    let moved = asset.clone();
    let vaults: Vec<(i64, String)> = app
        .snapshot
        .vaults
        .iter()
        .map(|v| (v.id, v.name.clone()))
        .collect();
    let playlist_button = look
        .icon_button(
            "lib-clip-playlist",
            tr(lang, "ui.clip.move_playlist"),
            LucideIcon::ChevronDown,
        )
        .w(look.px(40.0))
        .h(look.px(40.0))
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            vaults
                .iter()
                .fold(menu.scrollable(true), |menu, (vid, name)| {
                    let vid = *vid;
                    let current = vid == moved.vault_id;
                    let view = view.clone();
                    let moved = moved.clone();
                    menu.item(PopupMenuItem::new(name.clone()).checked(current).on_click(
                        move |_, window, cx| {
                            if !current {
                                view.update(cx, |this, cx| {
                                    this.move_clip(&moved, vid, moved.category_id, window, cx);
                                });
                            }
                        },
                    ))
                })
        });

    let view = cx.entity();
    let moved = asset.clone();
    let categories: Vec<(i64, String)> = app
        .snapshot
        .categories
        .iter()
        .map(|c| (c.id, category_title(&c.name)))
        .collect();
    let category_button = look
        .icon_button(
            "lib-clip-category",
            tr(lang, "ui.clip.change_category"),
            LucideIcon::ChevronDown,
        )
        .w(look.px(40.0))
        .h(look.px(40.0))
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            categories
                .iter()
                .fold(menu.scrollable(true), |menu, (cid, name)| {
                    let cid = *cid;
                    let current = moved.category_id == Some(cid);
                    let view = view.clone();
                    let moved = moved.clone();
                    menu.item(PopupMenuItem::new(name.clone()).checked(current).on_click(
                        move |_, window, cx| {
                            if !current {
                                view.update(cx, |this, cx| {
                                    this.move_clip(&moved, moved.vault_id, Some(cid), window, cx);
                                });
                            }
                        },
                    ))
                })
        });

    let source_url = asset.source_url.clone();
    let source = if source_url.is_empty() {
        source_label(&asset, lang).into()
    } else {
        short_url(&source_url).to_string()
    };
    let copy_link = (!source_url.is_empty()).then(|| {
        small(
            look.icon_button(
                "lib-clip-link",
                tr(lang, "ui.clip.copy_link"),
                LucideIcon::Copy,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.copy_text(source_url.clone(), "ui.clip.link_copied", window, cx);
            })),
        )
    });
    let full_path = asset.file_path.clone();
    let copy_path = small(
        look.icon_button(
            "lib-clip-path",
            tr(lang, "ui.clip.copy_path"),
            LucideIcon::Copy,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.copy_text(full_path.clone(), "ui.clip.path_copied", window, cx);
        })),
    );

    let doomed = asset.clone();
    let delete = app.session_delete_enabled.then(|| {
        h_flex()
            .w_full()
            .flex_shrink_0()
            .border_t_1()
            .border_color(ui.line)
            .pt(look.px(6.0))
            .child(
                look.button(
                    "lib-clip-delete",
                    ButtonKind::Quiet,
                    Some(LucideIcon::Trash),
                    tr(lang, "ui.clip.delete"),
                )
                .text_color(ui.danger)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.ask_to_delete_clip(&doomed, cx);
                })),
            )
    });

    let category_name = category_title(&asset.category_name);
    panel.child(player).child(
        div().flex_1().min_h_0().child(
            v_flex()
                .size_full()
                .overflow_y_scrollbar()
                .p(look.px(20.0))
                .gap(look.px(14.0))
                .child(title_row)
                .child(grid)
                .child(
                    v_flex()
                        .w_full()
                        .child(detail_row(
                            look,
                            tr(lang, "ui.clip.playlist"),
                            asset.vault_name.clone(),
                            Some(playlist_button.into_any_element()),
                        ))
                        .child(detail_row(
                            look,
                            tr(lang, "ui.col.category"),
                            category_name,
                            Some(category_button.into_any_element()),
                        ))
                        .child(detail_row(
                            look,
                            tr(lang, "ui.col.source"),
                            source,
                            copy_link,
                        ))
                        .child(detail_row(
                            look,
                            tr(lang, "ui.clip.file"),
                            short_path(&asset.file_path),
                            Some(copy_path),
                        ))
                        .children(delete),
                ),
        ),
    )
}

#[cfg(test)]
mod tests {
    // Not `super::*`, which would pull in GPUI's `test` attribute.
    use super::{
        Columns, FormatFilter, category_title, existing, listed_clips, monogram, quality_label,
        short_path, short_url, total_time,
    };
    use crate::domain::MediaAsset;

    fn asset(id: i64, vault_id: i64, category: i64, title: &str, format: &str) -> MediaAsset {
        MediaAsset {
            id,
            vault_id,
            vault_name: "games".into(),
            category_id: Some(category),
            category_name: "SCI FI".into(),
            category_color: String::new(),
            title: title.into(),
            file_name: format!("{title}.{format}"),
            file_path: format!("{title}.{format}"),
            format: format.into(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: 60.0,
            width: 1920,
            height: 1080,
            size_bytes: 1,
            thumbnail_path: String::new(),
            compressed: false,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn the_list_follows_playlist_category_kind_and_search() {
        let assets = [
            asset(1, 1, 7, "boss_fight", "mp4"),
            asset(2, 2, 7, "boss_theme", "mp3"),
            asset(3, 1, 8, "cat_jump", "mp4"),
        ];
        let list =
            |vault, category, format, query| listed_clips(&assets, vault, category, format, query);

        assert_eq!(list(None, None, FormatFilter::All, ""), [0, 1, 2]);
        assert_eq!(list(Some(1), None, FormatFilter::All, ""), [0, 2]);
        assert_eq!(list(None, Some(7), FormatFilter::All, ""), [0, 1]);
        assert_eq!(list(None, None, FormatFilter::Audio, ""), [1]);
        assert_eq!(list(None, None, FormatFilter::Video, ""), [0, 2]);
        assert_eq!(list(None, None, FormatFilter::All, " BOSS "), [0, 1]);
        assert_eq!(
            list(Some(2), Some(8), FormatFilter::All, ""),
            [] as [usize; 0]
        );
        // The category name is searched too.
        assert_eq!(list(None, None, FormatFilter::All, "sci"), [0, 1, 2]);
    }

    #[test]
    fn a_deleted_playlist_or_category_is_no_longer_chosen() {
        assert_eq!(existing(Some(2), [1, 2].into_iter()), Some(2));
        assert_eq!(existing(Some(3), [1, 2].into_iter()), None);
        assert_eq!(existing(None, [1, 2].into_iter()), None);
    }

    #[test]
    fn columns_leave_one_by_one_and_the_name_stays() {
        let columns = |width| {
            let c = Columns::fitting(width);
            [c.duration, c.category, c.source, c.quality]
        };
        assert_eq!(columns(600.0), [false, false, false, false]);
        assert_eq!(columns(724.0), [true, false, false, false]);
        assert_eq!(columns(900.0), [true, true, false, false]);
        assert_eq!(columns(1250.0), [true, true, true, false]);
        assert_eq!(columns(1500.0), [true, true, true, true]);
    }

    #[test]
    fn labels_are_written_for_people() {
        assert_eq!(category_title("SCI FI"), "Sci fi");
        assert_eq!(category_title(""), "");
        assert_eq!(total_time(3960.4), "1 h 06 min");
        assert_eq!(total_time(754.0), "12 min");
        assert_eq!(total_time(45.0), "45 s");
        assert_eq!(quality_label(&asset(1, 1, 1, "a", "mp4")), "1080p");
        assert_eq!(quality_label(&asset(1, 1, 1, "a", "mp3")), "MP3");
        assert_eq!(monogram("memes/top_ten"), "TO");
        assert_eq!(
            short_url("https://www.youtube.com/watch?v=x"),
            "youtube.com/watch?v=x"
        );
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(
            short_path("C:/DoClip/exports/games/video/boss.mp4"),
            format!("games{sep}video{sep}boss.mp4")
        );
    }
}
