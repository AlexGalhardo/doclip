//! Export a single playlist or an entire artist/parent folder (with all child playlists)
//! into a portable `.zip` (native streaming pure-Rust) or `.rar` (native `rar`/WinRAR CLI) archive.

use std::fmt;
use std::fs::{self, File};
use std::io::{BufWriter, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::domain::{MediaAsset, VaultFolder, vault_scope_ids};
use crate::history_export::crc32_update;
use crate::media::{self, list_clip_subtitles};

#[cfg(windows)]
use std::os::windows::process::CommandExt as _;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Supported archive formats for playlist and artist collection exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArchiveFormat {
    Zip,
    Rar,
}

impl ArchiveFormat {
    /// Lowercase file extension without leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::Rar => "rar",
        }
    }

    /// Standard HTTP `Content-Type` header.
    #[must_use]
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Zip => "application/zip",
            Self::Rar => "application/vnd.rar",
        }
    }

    /// Default filename for a playlist or artist collection archive.
    #[must_use]
    pub fn default_filename(self, vault_name: &str) -> String {
        let slug: String = vault_name
            .trim()
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        let clean = slug.trim_matches('_');
        let base = if clean.is_empty() { "playlist" } else { clean };
        format!("doclip-{base}.{}", self.extension())
    }
}

impl fmt::Display for ArchiveFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.extension())
    }
}

impl FromStr for ArchiveFormat {
    type Err = String;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "zip" => Ok(Self::Zip),
            "rar" => Ok(Self::Rar),
            other => Err(format!(
                "Unsupported archive format '{other}'. Use zip or rar."
            )),
        }
    }
}

/// Summary returned after creating a playlist or artist collection archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveExportSummary {
    pub format: ArchiveFormat,
    pub archive_path: String,
    pub root_name: String,
    pub vault_count: usize,
    pub asset_count: usize,
    pub file_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug)]
struct PlannedFile {
    /// Forward-slash relative path inside the archive (e.g. `artist/album/video/clip.mp4`).
    archive_rel: String,
    source: EntrySource,
}

#[derive(Debug)]
enum EntrySource {
    Disk(PathBuf),
    Memory(Vec<u8>),
}

#[derive(Serialize)]
struct ArchiveManifest<'a> {
    app: &'static str,
    root_folder: &'a str,
    playlists: Vec<ManifestPlaylist<'a>>,
    clips: Vec<ManifestClip<'a>>,
}

#[derive(Serialize)]
struct ManifestPlaylist<'a> {
    id: i64,
    name: &'a str,
    description: &'a str,
}

#[derive(Serialize)]
struct ManifestClip<'a> {
    id: i64,
    playlist: &'a str,
    title: &'a str,
    file_name: &'a str,
    format: &'a str,
    platform: &'a str,
    source_url: &'a str,
    category: &'a str,
    duration_secs: f64,
    size_bytes: u64,
}

/// Collects every file belonging to `vault_id` (and all nested child playlists when `vault_id`
/// is an artist/parent folder) plus a structured `manifest.json`.
fn plan_vault_archive(
    vault_id: i64,
    vaults: &[VaultFolder],
    assets: &[MediaAsset],
) -> Result<(String, usize, usize, Vec<PlannedFile>), String> {
    let root_vault = vaults
        .iter()
        .find(|v| v.id == vault_id)
        .ok_or_else(|| format!("Playlist #{vault_id} not found."))?;
    let scope_ids = vault_scope_ids(vaults, vault_id);
    let scoped_vaults: Vec<&VaultFolder> = vaults
        .iter()
        .filter(|v| scope_ids.contains(&v.id))
        .collect();
    let scoped_assets: Vec<&MediaAsset> = assets
        .iter()
        .filter(|a| scope_ids.contains(&a.vault_id))
        .collect();

    let root_name = root_vault.name.replace('\\', "/");
    let mut entries: Vec<PlannedFile> = Vec::new();
    let mut seen_paths = std::collections::HashSet::new();

    for vault in &scoped_vaults {
        let vault_rel = vault.name.replace('\\', "/");
        if !vault.cover_image_path.trim().is_empty() {
            let cover = PathBuf::from(&vault.cover_image_path);
            if cover.is_file() {
                let ext = cover.extension().and_then(|s| s.to_str()).unwrap_or("png");
                let rel = format!("{vault_rel}/cover.{ext}");
                if seen_paths.insert(rel.clone()) {
                    entries.push(PlannedFile {
                        archive_rel: rel,
                        source: EntrySource::Disk(cover),
                    });
                }
            }
        }
    }

    let mut existing_asset_count = 0usize;
    for asset in &scoped_assets {
        let disk_path = PathBuf::from(&asset.file_path);
        if !disk_path.is_file() {
            continue;
        }
        existing_asset_count += 1;
        let vault_rel = scoped_vaults
            .iter()
            .find(|v| v.id == asset.vault_id)
            .map_or_else(|| root_name.clone(), |v| v.name.replace('\\', "/"));
        let subdir = if asset.is_audio() { "audio" } else { "video" };
        let rel = format!("{vault_rel}/{subdir}/{}", asset.file_name);
        if seen_paths.insert(rel.clone()) {
            entries.push(PlannedFile {
                archive_rel: rel,
                source: EntrySource::Disk(disk_path.clone()),
            });
        }
        for sub in list_clip_subtitles(&disk_path) {
            let sub_path = PathBuf::from(&sub.file_path);
            if sub_path.is_file() {
                let sub_rel = format!("{vault_rel}/{subdir}/{}", sub.file_name);
                if seen_paths.insert(sub_rel.clone()) {
                    entries.push(PlannedFile {
                        archive_rel: sub_rel,
                        source: EntrySource::Disk(sub_path),
                    });
                }
            }
        }
    }

    let manifest = ArchiveManifest {
        app: "DoClip",
        root_folder: &root_name,
        playlists: scoped_vaults
            .iter()
            .map(|v| ManifestPlaylist {
                id: v.id,
                name: &v.name,
                description: &v.description,
            })
            .collect(),
        clips: scoped_assets
            .iter()
            .map(|a| ManifestClip {
                id: a.id,
                playlist: &a.vault_name,
                title: &a.title,
                file_name: &a.file_name,
                format: &a.format,
                platform: &a.platform,
                source_url: &a.source_url,
                category: &a.category_name,
                duration_secs: a.duration_secs,
                size_bytes: a.size_bytes,
            })
            .collect(),
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|err| format!("Failed to serialize archive manifest: {err}"))?;
    entries.push(PlannedFile {
        archive_rel: format!("{root_name}/manifest.json"),
        source: EntrySource::Memory(manifest_bytes),
    });

    Ok((
        root_name,
        scoped_vaults.len(),
        existing_asset_count,
        entries,
    ))
}

/// Discovers a trusted `rar` / WinRAR CLI executable on this machine, if installed.
#[must_use]
pub fn find_rar_executable() -> Option<PathBuf> {
    if let Some(path) = media::find_on_path("rar") {
        return Some(path);
    }
    #[cfg(windows)]
    {
        for candidate in [
            r"C:\Program Files\WinRAR\Rar.exe",
            r"C:\Program Files (x86)\WinRAR\Rar.exe",
        ] {
            let path = PathBuf::from(candidate);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    #[cfg(not(windows))]
    {
        for candidate in [
            "/usr/bin/rar",
            "/usr/local/bin/rar",
            "/opt/homebrew/bin/rar",
        ] {
            let path = PathBuf::from(candidate);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

/// Exports a single playlist or an entire artist/parent folder (with every child playlist)
/// to `dest_path` as `.zip` (native pure-Rust) or `.rar` (via installed `rar`/WinRAR CLI).
///
/// # Errors
/// Returns an error if the playlist does not exist, destination cannot be written, or `.rar`
/// was requested without `rar` / WinRAR installed.
pub fn export_vault_archive(
    vault_id: i64,
    vaults: &[VaultFolder],
    assets: &[MediaAsset],
    format: ArchiveFormat,
    dest_path: &Path,
) -> Result<ArchiveExportSummary, String> {
    let (root_name, vault_count, asset_count, entries) =
        plan_vault_archive(vault_id, vaults, assets)?;
    if let Some(parent) = dest_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Failed to create destination folder: {err}"))?;
    }

    let file_count = entries.len();
    match format {
        ArchiveFormat::Zip => write_streaming_zip(&entries, dest_path)?,
        ArchiveFormat::Rar => write_rar_archive(&entries, &root_name, dest_path)?,
    }

    let total_bytes = fs::metadata(dest_path).map(|m| m.len()).unwrap_or(0);
    Ok(ArchiveExportSummary {
        format,
        archive_path: dest_path.display().to_string(),
        root_name,
        vault_count,
        asset_count,
        file_count,
        total_bytes,
    })
}

struct TempFileGuard(PathBuf);
impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

struct TempDirGuard(PathBuf);
impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct ZipRecord {
    name: Vec<u8>,
    crc: u32,
    size: u64,
    offset: u64,
}

/// Streams files directly into a ZIP archive (Store method 0 with ZIP64 fallback when >4 GiB)
/// using a fixed 64 KiB buffer so multi-gigabyte video playlists never spike RAM.
fn write_streaming_zip(entries: &[PlannedFile], dest_path: &Path) -> Result<(), String> {
    let tmp_name = format!(
        ".doclip_zip_{}_{}.tmp",
        media::unique_token(),
        dest_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("archive.zip")
    );
    let tmp_path = dest_path
        .parent()
        .map_or_else(|| PathBuf::from(&tmp_name), |p| p.join(&tmp_name));
    let _guard = TempFileGuard(tmp_path.clone());

    let file = File::create(&tmp_path)
        .map_err(|err| format!("Failed to create temporary ZIP file: {err}"))?;
    let mut writer = BufWriter::with_capacity(64 * 1024, file);
    let mut offset: u64 = 0;
    let mut records: Vec<ZipRecord> = Vec::with_capacity(entries.len());
    let mut buf = vec![0u8; 64 * 1024];

    for entry in entries {
        let name = entry.archive_rel.as_bytes().to_vec();
        let name_len = u16::try_from(name.len())
            .map_err(|_| format!("Archive entry path too long: {}", entry.archive_rel))?;

        let (size, crc) = match &entry.source {
            EntrySource::Memory(bytes) => {
                let len = u64::try_from(bytes.len()).unwrap_or(0);
                let c = !crc32_update(!0u32, bytes);
                (len, c)
            }
            EntrySource::Disk(path) => {
                let mut f = File::open(path)
                    .map_err(|err| format!("Failed to read '{}': {err}", path.display()))?;
                let mut crc_acc = !0u32;
                let mut total = 0u64;
                loop {
                    let read = f
                        .read(&mut buf)
                        .map_err(|err| format!("Failed to read '{}': {err}", path.display()))?;
                    if read == 0 {
                        break;
                    }
                    crc_acc = crc32_update(crc_acc, &buf[..read]);
                    total += u64::try_from(read).unwrap_or(0);
                }
                (total, !crc_acc)
            }
        };

        let needs_zip64_size = size >= u64::from(u32::MAX);
        let version_needed: u16 = if needs_zip64_size { 45 } else { 20 };
        let size32 = if needs_zip64_size {
            u32::MAX
        } else {
            u32::try_from(size).unwrap_or(u32::MAX)
        };
        let extra: Vec<u8> = if needs_zip64_size {
            let mut ex = Vec::with_capacity(20);
            ex.extend_from_slice(&0x0001u16.to_le_bytes()); // ZIP64 tag
            ex.extend_from_slice(&16u16.to_le_bytes()); // payload size
            ex.extend_from_slice(&size.to_le_bytes());
            ex.extend_from_slice(&size.to_le_bytes());
            ex
        } else {
            Vec::new()
        };
        let extra_len = u16::try_from(extra.len()).unwrap_or(0);

        let entry_offset = offset;
        let write_err = |err: std::io::Error| format!("Failed writing ZIP archive: {err}");
        writer
            .write_all(&0x0403_4b50u32.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&version_needed.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&0x0800u16.to_le_bytes())
            .map_err(write_err)?;
        writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
        writer
            .write_all(&0x599Du16.to_le_bytes())
            .map_err(write_err)?;
        writer.write_all(&crc.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&size32.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&size32.to_le_bytes()).map_err(write_err)?;
        writer
            .write_all(&name_len.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&extra_len.to_le_bytes())
            .map_err(write_err)?;
        writer.write_all(&name).map_err(write_err)?;
        writer.write_all(&extra).map_err(write_err)?;
        offset += 30 + u64::from(name_len) + u64::from(extra_len);

        match &entry.source {
            EntrySource::Memory(bytes) => {
                writer.write_all(bytes).map_err(write_err)?;
                offset += size;
            }
            EntrySource::Disk(path) => {
                let mut f = File::open(path)
                    .map_err(|err| format!("Failed to read '{}': {err}", path.display()))?;
                loop {
                    let read = f
                        .read(&mut buf)
                        .map_err(|err| format!("Failed to read '{}': {err}", path.display()))?;
                    if read == 0 {
                        break;
                    }
                    writer.write_all(&buf[..read]).map_err(write_err)?;
                    offset += u64::try_from(read).unwrap_or(0);
                }
            }
        }

        records.push(ZipRecord {
            name,
            crc,
            size,
            offset: entry_offset,
        });
    }

    let cd_start = offset;
    let mut cd_size: u64 = 0;
    let write_err = |err: std::io::Error| format!("Failed writing ZIP central directory: {err}");
    let mut any_zip64 = cd_start >= u64::from(u32::MAX) || records.len() >= usize::from(u16::MAX);

    for rec in &records {
        let name_len = u16::try_from(rec.name.len()).unwrap_or(u16::MAX);
        let need_size64 = rec.size >= u64::from(u32::MAX);
        let need_off64 = rec.offset >= u64::from(u32::MAX);
        let mut extra = Vec::new();
        if need_size64 || need_off64 {
            any_zip64 = true;
            let mut payload = Vec::new();
            if need_size64 {
                payload.extend_from_slice(&rec.size.to_le_bytes());
                payload.extend_from_slice(&rec.size.to_le_bytes());
            }
            if need_off64 {
                payload.extend_from_slice(&rec.offset.to_le_bytes());
            }
            extra.extend_from_slice(&0x0001u16.to_le_bytes());
            extra.extend_from_slice(&u16::try_from(payload.len()).unwrap_or(0).to_le_bytes());
            extra.extend_from_slice(&payload);
        }
        let version_needed: u16 = if extra.is_empty() { 20 } else { 45 };
        let size32 = if need_size64 {
            u32::MAX
        } else {
            u32::try_from(rec.size).unwrap_or(u32::MAX)
        };
        let off32 = if need_off64 {
            u32::MAX
        } else {
            u32::try_from(rec.offset).unwrap_or(u32::MAX)
        };
        let extra_len = u16::try_from(extra.len()).unwrap_or(0);

        writer
            .write_all(&0x0201_4b50u32.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&version_needed.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&version_needed.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&0x0800u16.to_le_bytes())
            .map_err(write_err)?;
        writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
        writer
            .write_all(&0x599Du16.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&rec.crc.to_le_bytes())
            .map_err(write_err)?;
        writer.write_all(&size32.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&size32.to_le_bytes()).map_err(write_err)?;
        writer
            .write_all(&name_len.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&extra_len.to_le_bytes())
            .map_err(write_err)?;
        writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&0u32.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&off32.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&rec.name).map_err(write_err)?;
        writer.write_all(&extra).map_err(write_err)?;
        cd_size += 46 + u64::from(name_len) + u64::from(extra_len);
    }

    if cd_size >= u64::from(u32::MAX) {
        any_zip64 = true;
    }

    let total_entries = u64::try_from(records.len()).unwrap_or(0);
    if any_zip64 {
        let zip64_eocd_offset = cd_start + cd_size;
        // ZIP64 End of Central Directory Record
        writer
            .write_all(&0x0606_4b50u32.to_le_bytes())
            .map_err(write_err)?;
        writer.write_all(&44u64.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&45u16.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&45u16.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&0u32.to_le_bytes()).map_err(write_err)?;
        writer.write_all(&0u32.to_le_bytes()).map_err(write_err)?;
        writer
            .write_all(&total_entries.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&total_entries.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&cd_size.to_le_bytes())
            .map_err(write_err)?;
        writer
            .write_all(&cd_start.to_le_bytes())
            .map_err(write_err)?;

        // ZIP64 End of Central Directory Locator
        writer
            .write_all(&0x0706_4b50u32.to_le_bytes())
            .map_err(write_err)?;
        writer.write_all(&0u32.to_le_bytes()).map_err(write_err)?;
        writer
            .write_all(&zip64_eocd_offset.to_le_bytes())
            .map_err(write_err)?;
        writer.write_all(&1u32.to_le_bytes()).map_err(write_err)?;
    }

    let eocd_count = u16::try_from(records.len()).unwrap_or(u16::MAX);
    let eocd_cd_size = u32::try_from(cd_size).unwrap_or(u32::MAX);
    let eocd_cd_offset = u32::try_from(cd_start).unwrap_or(u32::MAX);

    writer
        .write_all(&0x0605_4b50u32.to_le_bytes())
        .map_err(write_err)?;
    writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
    writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
    writer
        .write_all(&eocd_count.to_le_bytes())
        .map_err(write_err)?;
    writer
        .write_all(&eocd_count.to_le_bytes())
        .map_err(write_err)?;
    writer
        .write_all(&eocd_cd_size.to_le_bytes())
        .map_err(write_err)?;
    writer
        .write_all(&eocd_cd_offset.to_le_bytes())
        .map_err(write_err)?;
    writer.write_all(&0u16.to_le_bytes()).map_err(write_err)?;
    writer
        .flush()
        .map_err(|err| format!("Failed flushing ZIP archive: {err}"))?;
    drop(writer);

    if dest_path.exists() {
        let _ = fs::remove_file(dest_path);
    }
    fs::rename(&tmp_path, dest_path)
        .map_err(|err| format!("Failed to finalize ZIP archive: {err}"))?;
    Ok(())
}

fn write_rar_archive(
    entries: &[PlannedFile],
    root_name: &str,
    dest_path: &Path,
) -> Result<(), String> {
    let rar_exe = find_rar_executable().ok_or_else(|| {
        "Creating .rar archives requires WinRAR or the 'rar' CLI installed on this machine. Install WinRAR or export as .zip (works offline everywhere)."
            .to_string()
    })?;

    let stage_dir = std::env::temp_dir().join(format!("doclip_rar_{}", media::unique_token()));
    fs::create_dir_all(&stage_dir)
        .map_err(|err| format!("Failed to create RAR staging folder: {err}"))?;
    let _stage_guard = TempDirGuard(stage_dir.clone());

    for entry in entries {
        let target = stage_dir.join(&entry.archive_rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| format!("Failed to stage archive subfolder: {err}"))?;
        }
        match &entry.source {
            EntrySource::Memory(bytes) => {
                fs::write(&target, bytes)
                    .map_err(|err| format!("Failed to stage manifest.json: {err}"))?;
            }
            EntrySource::Disk(src) => {
                if fs::hard_link(src, &target).is_err() {
                    fs::copy(src, &target).map_err(|err| {
                        format!("Failed to stage '{}' for RAR: {err}", src.display())
                    })?;
                }
            }
        }
    }

    let tmp_rar = stage_dir.join("output.rar");
    let top_segment = root_name.split('/').next().unwrap_or(root_name);
    let mut cmd = Command::new(&rar_exe);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let output = cmd
        .current_dir(&stage_dir)
        .args(["a", "-r", "-m0", "-idq", "-y", "--"])
        .arg(&tmp_rar)
        .arg(top_segment)
        .output()
        .map_err(|err| format!("Failed to run '{}': {err}", rar_exe.display()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "RAR archiver exited with {}: {} {}",
            output.status,
            stderr.trim(),
            stdout.trim()
        ));
    }

    if dest_path.exists() {
        let _ = fs::remove_file(dest_path);
    }
    if fs::rename(&tmp_rar, dest_path).is_err() {
        fs::copy(&tmp_rar, dest_path).map_err(|err| {
            format!(
                "Failed to save RAR archive to '{}': {err}",
                dest_path.display()
            )
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_artist_folder_and_nested_playlists_to_zip_and_rar_when_available() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let clip_a = tmp.path().join("clip_a.mp4");
        let clip_b = tmp.path().join("song_b.mp3");
        let cover = tmp.path().join("cover.png");
        fs::write(&clip_a, b"FAKE_MP4_BYTES_1234567890").expect("write clip_a");
        fs::write(&clip_b, b"FAKE_MP3_BYTES_ABCDEFGHIJ").expect("write clip_b");
        fs::write(&cover, b"\x89PNG\r\n\x1a\nFAKEPNG").expect("write cover");

        let vaults = vec![
            VaultFolder {
                id: 1,
                name: "artist_one".into(),
                description: "Parent artist".into(),
                folder_path: tmp.path().display().to_string(),
                cover_image_path: cover.display().to_string(),
                asset_count: 1,
                size_bytes: 25,
                created_at: String::new(),
                updated_at: String::new(),
            },
            VaultFolder {
                id: 2,
                name: "artist_one/album_a".into(),
                description: "Child playlist".into(),
                folder_path: tmp.path().display().to_string(),
                cover_image_path: String::new(),
                asset_count: 1,
                size_bytes: 25,
                created_at: String::new(),
                updated_at: String::new(),
            },
        ];
        let assets = vec![
            MediaAsset {
                id: 10,
                vault_id: 1,
                vault_name: "artist_one".into(),
                category_id: None,
                category_name: String::new(),
                category_color: String::new(),
                title: "clip_a".into(),
                file_name: "clip_a.mp4".into(),
                file_path: clip_a.display().to_string(),
                format: "mp4".into(),
                platform: "youtube".into(),
                source_url: "https://www.youtube.com/watch?v=123".into(),
                duration_secs: 10.0,
                width: 1280,
                height: 720,
                size_bytes: 25,
                thumbnail_path: String::new(),
                compressed: true,
                created_at: String::new(),
                updated_at: String::new(),
            },
            MediaAsset {
                id: 11,
                vault_id: 2,
                vault_name: "artist_one/album_a".into(),
                category_id: None,
                category_name: String::new(),
                category_color: String::new(),
                title: "song_b".into(),
                file_name: "song_b.mp3".into(),
                file_path: clip_b.display().to_string(),
                format: "mp3".into(),
                platform: "soundcloud".into(),
                source_url: "https://soundcloud.com/artist/song".into(),
                duration_secs: 20.0,
                width: 0,
                height: 0,
                size_bytes: 25,
                thumbnail_path: String::new(),
                compressed: true,
                created_at: String::new(),
                updated_at: String::new(),
            },
        ];

        let zip_out = tmp.path().join("artist_one.zip");
        let summary = export_vault_archive(1, &vaults, &assets, ArchiveFormat::Zip, &zip_out)
            .expect("zip export");
        assert_eq!(summary.vault_count, 2);
        assert_eq!(summary.asset_count, 2);
        assert_eq!(summary.file_count, 4); // cover + clip_a + song_b + manifest.json
        assert!(summary.total_bytes > 0);
        let bytes = fs::read(&zip_out).expect("read zip");
        assert!(bytes.starts_with(b"PK\x03\x04"));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("artist_one/video/clip_a.mp4"));
        assert!(text.contains("artist_one/album_a/audio/song_b.mp3"));
        assert!(text.contains("artist_one/manifest.json"));

        if find_rar_executable().is_some() {
            let rar_out = tmp.path().join("artist_one.rar");
            let rar_summary =
                export_vault_archive(1, &vaults, &assets, ArchiveFormat::Rar, &rar_out)
                    .expect("rar export");
            assert_eq!(rar_summary.vault_count, 2);
            assert_eq!(rar_summary.asset_count, 2);
            let rar_bytes = fs::read(&rar_out).expect("read rar");
            assert!(rar_bytes.starts_with(b"Rar!"), "valid RAR magic header");
        }
    }
}
