//! Library pickers, trim, 60s split, History cards and the mini player state.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

use slint::{Image, Model as _, ModelRc, SharedString, VecModel};

use super::{ActiveWindow, PickedVideo, PlatformBridge, UiController, build_split_part_rows};
use crate::domain::{
    HistoryEntry, MAX_ASSET_NAME_LEN, MediaAsset, SPLIT_CHUNK_SECS, TrimRange, VaultSnapshot,
    format_bytes, format_duration, parse_timestamp, plan_60s_splits, sanitize_filename,
    validate_asset_name, validate_duration, vault_folder_to_category_name, vault_media_subdir,
};
use crate::i18n::{Lang, tr};
use crate::media::unique_output_path;
use crate::{
    DoClipWindow, FilterChipData, HistoryItemData, MediaCardData, MediaText, SplitPartData,
};

const TAB_EDIT: i32 = 6;
const TAB_SPLIT: i32 = 7;
/// Mirrors `STRIP_FRAMES` in `Thumbnails.java`.
const STRIP_FRAMES: usize = 8;
const RECENT_LIMIT: usize = 12;

/// Which videos the library picker lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PickerFilter {
    #[default]
    Recent,
    All,
    Vault(i64),
}

impl PickerFilter {
    /// Decodes the chip id used by the UI: `-1` recent, `0` all, otherwise a vault id.
    #[must_use]
    pub fn from_chip_id(id: i32) -> Self {
        match id {
            -1 => Self::Recent,
            0 => Self::All,
            vault => Self::Vault(i64::from(vault)),
        }
    }
}

/// State of the redesigned media screens that outlives a single callback.
#[derive(Default)]
pub(super) struct MediaState {
    filter: PickerFilter,
    search: String,
    edit_vault_id: i64,
    split_vault_id: i64,
    thumbs: HashMap<String, Image>,
    requested: RefCell<HashSet<String>>,
}

impl MediaState {
    /// A later video may be saved with the path of a deleted one and must not show its poster.
    pub(super) fn forget_missing_posters(&mut self, assets: &[MediaAsset]) {
        let paths: HashSet<&str> = assets.iter().map(|a| a.file_path.as_str()).collect();
        self.thumbs.retain(|path, _| paths.contains(path.as_str()));
        self.requested
            .get_mut()
            .retain(|path| paths.contains(path.as_str()));
    }
}

/// Videos (never `.mp3`) offered by a picker, newest first as the snapshot orders them.
/// `longer_than_secs` restricts the list to sources that can actually be split.
#[must_use]
pub fn picker_assets<'a>(
    assets: &'a [MediaAsset],
    filter: PickerFilter,
    search: &str,
    longer_than_secs: Option<f64>,
) -> Vec<&'a MediaAsset> {
    let query = search.trim().to_lowercase();
    let limit = if filter == PickerFilter::Recent && query.is_empty() {
        RECENT_LIMIT
    } else {
        usize::MAX
    };
    assets
        .iter()
        .filter(|a| is_video(a))
        .filter(|a| longer_than_secs.is_none_or(|min| a.duration_secs > min))
        .filter(|a| match filter {
            PickerFilter::Vault(id) => a.vault_id == id,
            PickerFilter::Recent | PickerFilter::All => true,
        })
        .filter(|a| query.is_empty() || a.title.to_lowercase().contains(&query))
        .take(limit)
        .collect()
}

fn is_video(asset: &MediaAsset) -> bool {
    !asset.format.eq_ignore_ascii_case("mp3")
}

/// `1080p · 212 MB`, omitting the resolution when it was never probed.
#[must_use]
pub fn media_meta(width: u32, height: u32, size_bytes: u64) -> String {
    let short_side = width.min(height);
    if short_side == 0 {
        format_bytes(size_bytes)
    } else {
        format!("{short_side}p · {}", format_bytes(size_bytes))
    }
}

/// `position / duration` label of the audio bar.
#[must_use]
pub fn player_clock(position_ms: i32, duration_ms: i32) -> String {
    let secs = |ms: i32| format_duration(f64::from(ms.max(0) / 1000));
    format!("{} / {}", secs(position_ms), secs(duration_ms))
}

/// Whether an asset already uses `name`; names are unique across all folders.
#[must_use]
pub fn name_taken(assets: &[MediaAsset], name: &str) -> bool {
    let wanted = name.to_lowercase();
    assets.iter().any(|a| a.title.to_lowercase() == wanted)
}

/// First of `base`, `base_2`, `base_3`, ... accepted by `is_free`.
fn first_free(base: &str, is_free: impl Fn(&str) -> bool) -> String {
    if is_free(base) {
        return base.to_string();
    }
    (2..=999)
        .map(|n| format!("{base}_{n}"))
        .find(|candidate| is_free(candidate))
        .unwrap_or_else(|| base.to_string())
}

/// Leaves room for `reserved` suffix characters inside the asset name limit.
fn name_stem(raw: &str, reserved: usize) -> String {
    sanitize_filename(raw, "video")
        .chars()
        .take(MAX_ASSET_NAME_LEN - reserved)
        .collect()
}

/// Default name for a trimmed copy of `title` that does not collide with the library.
#[must_use]
pub fn free_asset_name(assets: &[MediaAsset], title: &str) -> String {
    let base = format!("{}_edit", name_stem(title, 9));
    first_free(&base, |name| !name_taken(assets, name))
}

/// Default base name whose `_parteNN` files do not collide with an earlier split.
#[must_use]
pub fn free_split_base(assets: &[MediaAsset], title: &str) -> String {
    first_free(&name_stem(title, 14), |base| {
        let prefix = format!("{base}_parte").to_lowercase();
        !assets
            .iter()
            .any(|a| a.title.to_lowercase().starts_with(&prefix))
    })
}

/// Vault (and its linked category) that owns a file written to `<vault>/video/`.
///
/// Jobs finish asynchronously, so the destination comes from the produced file rather than from
/// whatever folder happens to be selected by then.
#[must_use]
pub fn output_destination(snapshot: &VaultSnapshot, file_path: &str) -> Option<(i64, Option<i64>)> {
    let folder = Path::new(file_path).parent()?.parent()?;
    let vault = snapshot
        .vaults
        .iter()
        .find(|v| Path::new(&v.folder_path) == folder)?;
    let category_name = vault_folder_to_category_name(&vault.name);
    let category = snapshot
        .categories
        .iter()
        .find(|c| c.name == category_name)
        .map(|c| c.id);
    Some((vault.id, category))
}

/// Path written by a finished native job: a trim reports `file_path`, a split a list of clips and
/// a download `local_file_path`.
#[must_use]
pub fn job_output(payload: &serde_json::Value) -> Option<&str> {
    payload["local_file_path"]
        .as_str()
        .or_else(|| payload["file_path"].as_str())
        .or_else(|| payload["clips"][0]["file_path"].as_str())
}

/// 1-based numbers of the checked parts, in the format `splitVideo60Local` parses.
#[must_use]
pub fn selected_parts_csv(parts: &[SplitPartData]) -> String {
    parts
        .iter()
        .filter(|p| p.selected)
        .map(|p| p.index.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// Localized strings of the redesigned screens and the mini player.
#[must_use]
pub(super) fn media_text(lang: Lang) -> MediaText {
    let t = |key: &str| SharedString::from(tr(lang, key));
    MediaText {
        edit_subtitle: t("mobile.edit_subtitle"),
        split_subtitle: t("mobile.split_subtitle"),
        search: t("mobile.search"),
        upload: t("mobile.upload"),
        only_long: t("mobile.only_long"),
        empty: t("mobile.empty"),
        trim_title: t("mobile.trim_title"),
        change: t("mobile.change"),
        fullscreen: t("player.fullscreen"),
        start: t("mobile.start"),
        end: t("mobile.end"),
        original: t("mobile.original"),
        crop_note: t("mobile.crop_note"),
        new_name: t("mobile.new_name"),
        save_to: t("mobile.save_to"),
        processing: t("mobile.processing"),
        base_name: t("mobile.base_name"),
        parts_title: t("mobile.parts_title"),
        parts_hint: t("mobile.parts_hint"),
        history_all: t("mobile.history_all"),
        history_downloads: t("mobile.history_downloads"),
        history_edits: t("mobile.history_edits"),
        history_splits: t("mobile.history_splits"),
        history_folders: t("mobile.history_folders"),
        history_deletions: t("mobile.history_deletions"),
        history_empty: t("mobile.history_empty"),
        edit: t("mobile.edit"),
        cut60: t("mobile.cut60"),
        view: t("mobile.view"),
        copy_link: t("mobile.copy_link"),
        show_folder: t("mobile.show_folder"),
        refresh: t("mobile.refresh"),
        play: t("btn.play"),
        pause: t("btn.pause"),
        stop: t("mobile.stop_playback"),
        expand: t("mobile.expand_player"),
    }
}

fn show_error(ui: &DoClipWindow, message: impl Into<SharedString>) {
    ui.app().set_status_is_error(true);
    ui.app().set_status_message(message.into());
}

fn current_lang(ui: &DoClipWindow) -> Lang {
    Lang::from_code(ui.app().get_lang().as_str())
}

fn update_clip_label(ui: &DoClipWindow) {
    let start = parse_timestamp(&ui.app().get_edit_start());
    let end = parse_timestamp(&ui.app().get_edit_end());
    let length = match (start, end) {
        (Ok(start), Ok(end)) if end > start => format_duration(end - start),
        _ => "--:--".into(),
    };
    let label = tr(current_lang(ui), "mobile.export_clip").replace("{}", &length);
    ui.app().set_edit_clip_label(label.into());
}

fn update_split_labels(ui: &DoClipWindow) {
    let lang = current_lang(ui);
    let parts = ui.app().get_split_parts();
    let selected = parts.iter().filter(|p| p.selected).count();
    ui.app().set_split_plan_summary(
        tr(lang, "mobile.parts_summary")
            .replace("{}", &parts.row_count().to_string())
            .into(),
    );
    ui.app()
        .set_split_selected_count(i32::try_from(selected).unwrap_or(0));
    ui.app().set_split_generate_label(
        tr(lang, "mobile.generate")
            .replace("{}", &selected.to_string())
            .into(),
    );
}

/// Rebuilds the part rows for the typed base name, keeping what the user unchecked.
fn refresh_split_parts(ui: &DoClipWindow, duration_secs: f64) {
    let previous = ui.app().get_split_parts();
    let unchecked: HashSet<i32> = previous
        .iter()
        .filter(|p| !p.selected)
        .map(|p| p.index)
        .collect();
    let mut rows = build_split_part_rows(&ui.app().get_split_base_name(), duration_secs);
    for row in &mut rows {
        row.selected = !unchecked.contains(&row.index);
    }
    ui.app().set_split_parts(ModelRc::new(VecModel::from(rows)));
    update_split_labels(ui);
}

impl PickedVideo {
    fn from_asset(asset: &MediaAsset) -> Self {
        Self {
            path: asset.file_path.clone(),
            title: asset.title.clone(),
            duration_secs: asset.duration_secs,
            size_bytes: asset.size_bytes,
            vault_id: Some(asset.vault_id),
        }
    }
}

impl UiController {
    /// Cached poster of a video, asking the platform for it the first time.
    pub(super) fn thumbnail(&self, path: &str) -> (bool, Image) {
        if let Some(image) = self.media.thumbs.get(path) {
            return (true, image.clone());
        }
        if self.media.requested.borrow_mut().insert(path.to_string()) {
            self.bridge.request_thumbnail("grid", path);
        }
        (false, Image::default())
    }

    fn folder_path(&self, vault_id: i64) -> Option<String> {
        self.snapshot
            .vaults
            .iter()
            .find(|v| v.id == vault_id)
            .map(|v| v.folder_path.clone())
            .or_else(|| self.active_target_vault().map(|(_, path)| path))
    }

    /// Selects the source of the trim (`tab` 6) or split (`tab` 7) screen.
    pub(super) fn load_source(
        &mut self,
        ui: &DoClipWindow,
        tab: i32,
        source: PickedVideo,
    ) -> Result<(), String> {
        validate_duration(source.duration_secs)?;
        let vault_id = source
            .vault_id
            .or_else(|| self.active_target_vault().map(|(id, _)| id))
            .unwrap_or(0);
        let (has_thumb, thumb) = self.thumbnail(&source.path);
        if tab == TAB_SPLIT {
            plan_60s_splits(source.duration_secs)?;
            self.media.split_vault_id = vault_id;
            ui.app().set_split_source_label(source.title.clone().into());
            ui.app().set_split_source_meta(
                format!(
                    "{} · {}",
                    format_duration(source.duration_secs),
                    format_bytes(source.size_bytes)
                )
                .into(),
            );
            ui.app().set_split_has_thumb(has_thumb);
            ui.app().set_split_thumb(thumb);
            ui.app()
                .set_split_base_name(free_split_base(&self.snapshot.assets, &source.title).into());
            ui.app()
                .set_split_parts(ModelRc::new(VecModel::from(Vec::<SplitPartData>::new())));
            refresh_split_parts(ui, source.duration_secs);
            ui.app().set_split_ready(true);
            self.split_source = Some(source);
        } else {
            self.media.edit_vault_id = vault_id;
            ui.app().set_edit_source_label(source.title.clone().into());
            ui.app().set_edit_has_thumb(has_thumb);
            ui.app().set_edit_thumb(thumb);
            ui.app()
                .set_edit_duration_label(format_duration(source.duration_secs).into());
            ui.app().set_edit_start("00:00".into());
            ui.app()
                .set_edit_end(format_duration(source.duration_secs).into());
            ui.app().set_edit_trim_start_frac(0.0);
            ui.app().set_edit_trim_end_frac(1.0);
            ui.app().set_edit_crop_pos_x(0.5);
            ui.app().set_edit_crop_pos_y(0.5);
            ui.app()
                .set_edit_output_name(free_asset_name(&self.snapshot.assets, &source.title).into());
            ui.app().set_strip_frames(ModelRc::new(VecModel::from(vec![
                Image::default();
                STRIP_FRAMES
            ])));
            self.bridge.request_thumbnail("strip", &source.path);
            update_clip_label(ui);
            ui.app().set_edit_ready(true);
            self.edit_source = Some(source);
        }
        Ok(())
    }

    pub(super) fn clear_edit_source(&mut self, ui: &DoClipWindow) {
        self.edit_source = None;
        ui.app().set_edit_ready(false);
        ui.app().set_edit_source_label("".into());
        ui.app().set_edit_start("00:00".into());
        ui.app().set_edit_end("00:30".into());
        ui.app().set_edit_trim_start_frac(0.0);
        ui.app().set_edit_trim_end_frac(1.0);
        ui.app().set_edit_crop_pos_x(0.5);
        ui.app().set_edit_crop_pos_y(0.5);
        ui.app().set_edit_output_name("".into());
        ui.app()
            .set_strip_frames(ModelRc::new(VecModel::from(Vec::<Image>::new())));
    }

    pub(super) fn clear_split_source(&mut self, ui: &DoClipWindow) {
        self.split_source = None;
        ui.app().set_split_ready(false);
        ui.app().set_split_source_label("".into());
        ui.app().set_split_plan_summary("".into());
        ui.app().set_split_base_name("".into());
        ui.app()
            .set_split_parts(ModelRc::new(VecModel::from(Vec::<SplitPartData>::new())));
    }

    pub(super) fn reset_picker(&mut self, ui: &DoClipWindow) {
        self.media.filter = PickerFilter::Recent;
        self.media.search.clear();
        ui.app().set_picker_search("".into());
        ui.app().set_target_open(false);
    }

    /// Returns from the trim or split screen to its picker. `false` when there was nothing to leave.
    pub(super) fn leave_source(&mut self, ui: &DoClipWindow) -> bool {
        match ui.app().get_active_tab() {
            TAB_EDIT if self.edit_source.is_some() && !ui.app().get_edit_busy() => {
                self.clear_edit_source(ui);
            }
            TAB_SPLIT if self.split_source.is_some() && !ui.app().get_split_busy() => {
                self.clear_split_source(ui);
            }
            _ => return false,
        }
        ui.app().set_target_open(false);
        self.sync_window(ui);
        true
    }

    /// Picker grid, folder chips, destination dropdown and translated action labels.
    pub(super) fn sync_media(&self, ui: &DoClipWindow) {
        let lang = current_lang(ui);
        let tab = ui.app().get_active_tab();
        let longer_than = (tab == TAB_SPLIT).then_some(SPLIT_CHUNK_SECS);
        let assets = &self.snapshot.assets;

        let eligible = picker_assets(assets, PickerFilter::All, "", longer_than);
        let chip = |id: i64, name: &str, filter: PickerFilter| FilterChipData {
            id: i32::try_from(id).unwrap_or(0),
            name: name.into(),
            active: self.media.filter == filter,
        };
        let mut chips = vec![chip(-1, tr(lang, "mobile.recent"), PickerFilter::Recent)];
        chips.extend(
            self.snapshot
                .vaults
                .iter()
                .filter(|v| eligible.iter().any(|a| a.vault_id == v.id))
                .map(|v| chip(v.id, &v.name, PickerFilter::Vault(v.id))),
        );
        chips.push(chip(0, tr(lang, "mobile.all"), PickerFilter::All));
        ui.app()
            .set_picker_filters(ModelRc::new(VecModel::from(chips)));

        let picking = (tab == TAB_EDIT && self.edit_source.is_none())
            || (tab == TAB_SPLIT && self.split_source.is_none());
        let cards: Vec<MediaCardData> = if picking {
            picker_assets(assets, self.media.filter, &self.media.search, longer_than)
                .into_iter()
                .filter(|a| Path::new(&a.file_path).is_file())
                .map(|a| {
                    let (has_thumb, thumb) = self.thumbnail(&a.file_path);
                    MediaCardData {
                        id: i32::try_from(a.id).unwrap_or(0),
                        title: a.title.clone().into(),
                        folder: a.vault_name.clone().into(),
                        duration: format_duration(a.duration_secs).into(),
                        has_thumb,
                        thumb,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        ui.app()
            .set_picker_cards(ModelRc::new(VecModel::from(cards)));

        let target = match tab {
            TAB_SPLIT => self.media.split_vault_id,
            _ => self.media.edit_vault_id,
        };
        let folder_label = |name: &str| format!("{name} / video");
        let folders: Vec<FilterChipData> = self
            .snapshot
            .vaults
            .iter()
            .map(|v| FilterChipData {
                id: i32::try_from(v.id).unwrap_or(0),
                name: folder_label(&v.name).into(),
                active: v.id == target,
            })
            .collect();
        ui.app()
            .set_target_folders(ModelRc::new(VecModel::from(folders)));
        ui.app().set_target_folder_label(
            self.snapshot
                .vaults
                .iter()
                .find(|v| v.id == target)
                .map(|v| folder_label(&v.name))
                .unwrap_or_default()
                .into(),
        );

        if self.edit_source.is_some() {
            update_clip_label(ui);
        }
        if self.split_source.is_some() {
            update_split_labels(ui);
        }
    }

    pub(super) fn history_card(&self, entry: &HistoryEntry, visible: bool) -> HistoryItemData {
        let asset = entry
            .asset_id
            .filter(|_| entry.asset_exists)
            .and_then(|id| self.snapshot.assets.iter().find(|a| a.id == id));
        let video = asset.filter(|a| is_video(a));
        let (has_thumb, thumb) = match video {
            Some(a) if visible => self.thumbnail(&a.file_path),
            _ => (false, Image::default()),
        };
        HistoryItemData {
            id: i32::try_from(entry.id).unwrap_or(0),
            action: entry.action.clone().into(),
            title: entry.title.clone().into(),
            details: entry.details.clone().into(),
            source_url: entry.source_url.clone().into(),
            asset_id: entry
                .asset_id
                .and_then(|v| i32::try_from(v).ok())
                .unwrap_or(0),
            vault_id: entry
                .vault_id
                .and_then(|v| i32::try_from(v).ok())
                .unwrap_or(0),
            asset_exists: entry.asset_exists,
            created_at: entry.created_at.clone().into(),
            folder: asset
                .map(|a| a.vault_name.clone())
                .unwrap_or_default()
                .into(),
            meta: asset
                .map(|a| media_meta(a.width, a.height, a.size_bytes))
                .unwrap_or_default()
                .into(),
            duration: asset
                .map(|a| format_duration(a.duration_secs))
                .unwrap_or_default()
                .into(),
            is_video: video.is_some(),
            can_split: video.is_some_and(|a| a.duration_secs > SPLIT_CHUNK_SECS),
            has_thumb,
            thumb,
        }
    }
}

/// Picks a library asset for the trim or split screen.
fn pick_asset(ctrl: &mut UiController, ui: &DoClipWindow, tab: i32, asset_id: i64) {
    let Some(source) = ctrl
        .snapshot
        .assets
        .iter()
        .find(|a| a.id == asset_id)
        .map(PickedVideo::from_asset)
    else {
        return;
    };
    if !Path::new(&source.path).is_file() {
        show_error(ui, tr(current_lang(ui), "mobile.missing_file"));
        return;
    }
    ui.app().set_status_message("".into());
    if let Err(err) = ctrl.load_source(ui, tab, source) {
        show_error(ui, err);
    }
    ctrl.sync_window(ui);
}

struct TrimRequest {
    input: String,
    output: String,
    range: TrimRange,
}

fn trim_request(ctrl: &UiController, ui: &DoClipWindow) -> Result<TrimRequest, String> {
    let lang = current_lang(ui);
    let source = ctrl
        .edit_source
        .as_ref()
        .ok_or_else(|| tr(lang, "mobile.pick_first"))?;
    let folder = ctrl
        .folder_path(ctrl.media.edit_vault_id)
        .ok_or_else(|| tr(lang, "mobile.need_folder"))?;
    let range = TrimRange::try_new(
        parse_timestamp(&ui.app().get_edit_start())?,
        parse_timestamp(&ui.app().get_edit_end())?,
        source.duration_secs,
    )?;
    let name = validate_asset_name(&ui.app().get_edit_output_name())?;
    if name_taken(&ctrl.snapshot.assets, &name) {
        return Err(tr(lang, "mobile.name_taken").into());
    }
    let video_dir = vault_media_subdir(Path::new(&folder), "mp4");
    std::fs::create_dir_all(&video_dir).map_err(|err| err.to_string())?;
    Ok(TrimRequest {
        input: source.path.clone(),
        output: unique_output_path(&video_dir, &name, "mp4")
            .to_string_lossy()
            .to_string(),
        range,
    })
}

fn start_edit(ctrl: &UiController, bridge: &dyn PlatformBridge, ui: &DoClipWindow) {
    if ui.app().get_edit_busy() {
        return;
    }
    let request = match trim_request(ctrl, ui) {
        Ok(request) => request,
        Err(err) => return show_error(ui, err),
    };
    ui.app().set_edit_busy(true);
    ui.app().set_status_is_error(false);
    ui.app()
        .set_status_message(tr(current_lang(ui), "mobile.processing").into());
    if let Err(err) = bridge.trim_video(
        &request.input,
        &request.output,
        request.range.start_secs,
        request.range.end_secs,
    ) {
        ui.app().set_edit_busy(false);
        show_error(ui, err);
    }
}

struct SplitRequest {
    input: String,
    output_dir: String,
    base_name: String,
    duration_secs: f64,
    selected_csv: String,
}

fn split_request(ctrl: &UiController, ui: &DoClipWindow) -> Result<SplitRequest, String> {
    let lang = current_lang(ui);
    let source = ctrl
        .split_source
        .as_ref()
        .ok_or_else(|| tr(lang, "mobile.pick_first"))?;
    let folder = ctrl
        .folder_path(ctrl.media.split_vault_id)
        .ok_or_else(|| tr(lang, "mobile.need_folder"))?;
    plan_60s_splits(source.duration_secs)?;
    let parts: Vec<SplitPartData> = ui.app().get_split_parts().iter().collect();
    let selected_csv = selected_parts_csv(&parts);
    if selected_csv.is_empty() {
        return Err(tr(lang, "mobile.no_parts").into());
    }
    let video_dir = vault_media_subdir(Path::new(&folder), "mp4");
    std::fs::create_dir_all(&video_dir).map_err(|err| err.to_string())?;
    for part in parts.iter().filter(|p| p.selected) {
        let stem = part.file_name.trim_end_matches(".mp4");
        validate_asset_name(stem)?;
        // The native splitter writes straight to these names, overwriting what is there.
        if name_taken(&ctrl.snapshot.assets, stem)
            || video_dir.join(part.file_name.as_str()).exists()
        {
            return Err(tr(lang, "mobile.name_taken").into());
        }
    }
    Ok(SplitRequest {
        input: source.path.clone(),
        output_dir: video_dir.to_string_lossy().to_string(),
        base_name: sanitize_filename(&ui.app().get_split_base_name(), "reels"),
        duration_secs: source.duration_secs,
        selected_csv,
    })
}

fn start_split(ctrl: &UiController, bridge: &dyn PlatformBridge, ui: &DoClipWindow) {
    if ui.app().get_split_busy() {
        return;
    }
    let request = match split_request(ctrl, ui) {
        Ok(request) => request,
        Err(err) => return show_error(ui, err),
    };
    ui.app().set_split_busy(true);
    ui.app().set_status_is_error(false);
    ui.app()
        .set_status_message(tr(current_lang(ui), "mobile.processing").into());
    if let Err(err) = bridge.split_video_60(
        &request.input,
        &request.output_dir,
        &request.base_name,
        request.duration_secs,
        &request.selected_csv,
    ) {
        ui.app().set_split_busy(false);
        show_error(ui, err);
    }
}

/// Connects the callbacks of the redesigned screens and of the mini player.
pub(super) fn wire(
    window: &DoClipWindow,
    user: &ActiveWindow,
    state: &Rc<RefCell<UiController>>,
    bridge: &Rc<dyn PlatformBridge>,
) {
    {
        let st = Rc::clone(state);
        let weak = user.clone();
        window.app().on_pick_library_video(move |asset_id| {
            let Some(ui) = weak.upgrade() else { return };
            let tab = ui.app().get_active_tab();
            pick_asset(&mut st.borrow_mut(), &ui, tab, i64::from(asset_id));
        });
    }
    {
        let st = Rc::clone(state);
        let weak = user.clone();
        window.app().on_open_history_asset(move |asset_id, tab| {
            let Some(ui) = weak.upgrade() else { return };
            let mut ctrl = st.borrow_mut();
            ctrl.reload();
            let busy = if tab == TAB_SPLIT {
                ui.app().get_split_busy()
            } else {
                ui.app().get_edit_busy()
            };
            ctrl.reset_media_preview_context(&ui);
            ui.app().set_active_tab(tab);
            ui.app().set_status_message("".into());
            if busy {
                ctrl.sync_window(&ui);
            } else {
                pick_asset(&mut ctrl, &ui, tab, i64::from(asset_id));
            }
        });
    }
    {
        let st = Rc::clone(state);
        let weak = user.clone();
        window.app().on_media_search_changed(move |query| {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().media.search = query.to_string();
            st.borrow().sync_media(&ui);
        });
    }
    {
        let st = Rc::clone(state);
        let weak = user.clone();
        window.app().on_select_media_filter(move |id| {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().media.filter = PickerFilter::from_chip_id(id);
            st.borrow().sync_media(&ui);
        });
    }
    {
        let st = Rc::clone(state);
        let weak = user.clone();
        window.app().on_change_source(move || {
            let Some(ui) = weak.upgrade() else { return };
            st.borrow_mut().leave_source(&ui);
        });
    }
    {
        let st = Rc::clone(state);
        let weak = user.clone();
        window.app().on_select_target_vault(move |vault_id| {
            let Some(ui) = weak.upgrade() else { return };
            let mut ctrl = st.borrow_mut();
            if ui.app().get_active_tab() == TAB_SPLIT {
                ctrl.media.split_vault_id = i64::from(vault_id);
            } else {
                ctrl.media.edit_vault_id = i64::from(vault_id);
            }
            ui.app().set_target_open(false);
            ctrl.sync_media(&ui);
        });
    }
    {
        let st = Rc::clone(state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_preview_source(move |fullscreen| {
            let Some(ui) = weak.upgrade() else { return };
            let ctrl = st.borrow();
            let source = if ui.app().get_active_tab() == TAB_SPLIT {
                &ctrl.split_source
            } else {
                &ctrl.edit_source
            };
            let Some(source) = source else { return };
            let mut options = ctrl.backend.player_options();
            if fullscreen && let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&options)
            {
                value["startFullscreen"] = true.into();
                options = value.to_string();
            }
            if let Err(err) = br.play_video(&source.path, &source.title, &options) {
                show_error(&ui, err);
            }
        });
    }
    {
        let st = Rc::clone(state);
        let weak = user.clone();
        window
            .app()
            .on_edit_trim_changed(move |start_frac, end_frac| {
                let Some(ui) = weak.upgrade() else { return };
                let duration = st
                    .borrow()
                    .edit_source
                    .as_ref()
                    .map_or(30.0, |src| src.duration_secs.max(1.0));
                let start = f64::from(start_frac.clamp(0.0, 0.95)) * duration;
                let end = f64::from(end_frac.clamp(0.05, 1.0)) * duration;
                ui.app().set_edit_start(format_duration(start).into());
                ui.app()
                    .set_edit_end(format_duration(end.max(start + 0.5).min(duration)).into());
                update_clip_label(&ui);
            });
    }
    {
        let st = Rc::clone(state);
        let weak = user.clone();
        window.app().on_edit_range_typed(move || {
            let Some(ui) = weak.upgrade() else { return };
            let ctrl = st.borrow();
            let Some(source) = &ctrl.edit_source else {
                return;
            };
            if let (Ok(start), Ok(end)) = (
                parse_timestamp(&ui.app().get_edit_start()),
                parse_timestamp(&ui.app().get_edit_end()),
            ) && let Ok(trim) = TrimRange::try_new(start, end, source.duration_secs)
            {
                ui.app()
                    .set_edit_trim_start_frac((trim.start_secs / source.duration_secs) as f32);
                ui.app()
                    .set_edit_trim_end_frac((trim.end_secs / source.duration_secs) as f32);
            }
            update_clip_label(&ui);
        });
    }
    {
        let st = Rc::clone(state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_start_edit(move || {
            let Some(ui) = weak.upgrade() else { return };
            start_edit(&st.borrow(), br.as_ref(), &ui);
        });
    }
    {
        let st = Rc::clone(state);
        let weak = user.clone();
        window.app().on_split_name_edited(move || {
            let Some(ui) = weak.upgrade() else { return };
            if let Some(source) = &st.borrow().split_source {
                refresh_split_parts(&ui, source.duration_secs);
            }
        });
    }
    {
        let weak = user.clone();
        window.app().on_toggle_split_part(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let parts = ui.app().get_split_parts();
            if let Some((row, mut part)) = parts.iter().enumerate().find(|(_, p)| p.index == index)
            {
                part.selected = !part.selected;
                parts.set_row_data(row, part);
                update_split_labels(&ui);
            }
        });
    }
    {
        let st = Rc::clone(state);
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_start_split60(move || {
            let Some(ui) = weak.upgrade() else { return };
            start_split(&st.borrow(), br.as_ref(), &ui);
        });
    }
    {
        let br = Rc::clone(bridge);
        let weak = user.clone();
        window.app().on_player_command(move |command, value| {
            let Some(ui) = weak.upgrade() else { return };
            if let Err(err) = br.player_command(&command, &value) {
                show_error(&ui, err);
            }
        });
    }
}

/// Called by Android JNI whenever the playback session changes.
#[cfg(target_os = "android")]
pub(crate) fn handle_player_state(
    ui: &DoClipWindow,
    mode: i32,
    title: &str,
    playing: bool,
    position_ms: i32,
    duration_ms: i32,
) {
    ui.app().set_player_mode(mode);
    ui.app().set_player_title(title.into());
    ui.app().set_player_playing(playing);
    ui.app().set_player_progress(if duration_ms > 0 {
        (f64::from(position_ms) / f64::from(duration_ms)).clamp(0.0, 1.0) as f32
    } else {
        0.0
    });
    ui.app()
        .set_player_clock(player_clock(position_ms, duration_ms).into());
}

/// Called by Android JNI for each extracted frame.
#[cfg(target_os = "android")]
pub(crate) fn handle_thumbnail(
    ctrl_rc: &Rc<RefCell<UiController>>,
    ui: &DoClipWindow,
    kind: &str,
    video_path: &str,
    index: i32,
    image_path: &str,
) {
    let Ok(image) = Image::load_from_path(Path::new(image_path)) else {
        return;
    };
    let is_source =
        |source: &Option<PickedVideo>| source.as_ref().is_some_and(|s| s.path == video_path);
    let mut ctrl = ctrl_rc.borrow_mut();
    if kind == "strip" {
        let frames = ui.app().get_strip_frames();
        if is_source(&ctrl.edit_source)
            && let Ok(row) = usize::try_from(index)
            && row < frames.row_count()
        {
            frames.set_row_data(row, image);
        }
        return;
    }

    ctrl.media
        .thumbs
        .insert(video_path.to_string(), image.clone());
    if is_source(&ctrl.edit_source) {
        ui.app().set_edit_has_thumb(true);
        ui.app().set_edit_thumb(image.clone());
    }
    if is_source(&ctrl.split_source) {
        ui.app().set_split_has_thumb(true);
        ui.app().set_split_thumb(image.clone());
    }

    let ids: Vec<i32> = ctrl
        .snapshot
        .assets
        .iter()
        .filter(|a| a.file_path == video_path)
        .filter_map(|a| i32::try_from(a.id).ok())
        .collect();
    let rows = ui.app().get_assets();
    for (row, mut item) in rows.iter().enumerate() {
        if ids.contains(&item.id) {
            item.has_thumb = true;
            item.thumb = image.clone();
            rows.set_row_data(row, item);
        }
    }
    let mut sheet = ui.app().get_sheet_clip();
    if ids.contains(&sheet.id) {
        sheet.has_thumb = true;
        sheet.thumb = image.clone();
        ui.app().set_sheet_clip(sheet);
    }
    let cards = ui.app().get_picker_cards();
    for (row, mut card) in cards.iter().enumerate() {
        if ids.contains(&card.id) {
            card.has_thumb = true;
            card.thumb = image.clone();
            cards.set_row_data(row, card);
        }
    }
    let entries = ui.app().get_history_entries();
    for (row, mut entry) in entries.iter().enumerate() {
        if entry.is_video && ids.contains(&entry.asset_id) {
            entry.has_thumb = true;
            entry.thumb = image.clone();
            entries.set_row_data(row, entry);
        }
    }
}
