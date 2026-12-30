use std::fmt;
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Maximum accepted video duration in seconds (3 hours).
pub const MAX_DURATION_SECS: f64 = 10_800.0;

/// Smallest window (logical px) at which the three-column layouts still fit without overlapping.
pub const MIN_WINDOW_WIDTH: f32 = 1024.0;
pub const MIN_WINDOW_HEIGHT: f32 = 600.0;

/// Duration of each automatic Instagram Reels clip in seconds (1 minute).
pub const SPLIT_CHUNK_SECS: f64 = 60.0;

/// Maximum number of categories allowed in DoClip.
pub const MAX_CATEGORIES: usize = 100;

/// Maximum Vault folder nesting depth (`0: exports/`, `1: exports/games/`, `2: exports/games/gta6/`).
pub const MAX_VAULT_DEPTH: usize = 2;

/// Minimum length (in characters) for any video/audio asset name.
pub const MIN_ASSET_NAME_LEN: usize = 4;

/// Maximum length (in characters) for any video/audio asset name.
pub const MAX_ASSET_NAME_LEN: usize = 128;

/// Maximum file size for imported playlist cover/logo images (5 MB).
pub const PLAYLIST_COVER_MAX_BYTES: usize = 5 * 1024 * 1024;

/// Minimum width and height (in pixels) for imported playlist covers to keep square tiles sharp on HiDPI screens.
pub const PLAYLIST_COVER_MIN_DIM: u32 = 256;

/// Maximum width and height (in pixels) for imported playlist covers to prevent excess GPU/RAM usage.
pub const PLAYLIST_COVER_MAX_DIM: u32 = 4096;

/// Maximum aspect ratio (`max(w, h) / min(w, h)`) accepted for square playlist covers (allows 2:3 to 3:2, ideal 1:1).
pub const PLAYLIST_COVER_MAX_ASPECT_RATIO: f64 = 1.5;

/// Human-readable guidance displayed in the UI when importing a playlist cover/logo image.
pub const PLAYLIST_COVER_RECOMMENDATION: &str = "PNG, JPG, or WebP · 256×256 to 4096×4096 px (ideal 512×512 or 1024×1024 square 1:1) · max 5 MB · ratio ≤ 1.5:1";

/// Public open-source GitHub repository slug (`owner/repo`).
pub const GITHUB_REPO: &str = "AlexGalhardo/doclip";

/// Public GitHub Releases `latest` REST API endpoint.
pub const GITHUB_LATEST_RELEASE_API_URL: &str =
    "https://api.github.com/repos/AlexGalhardo/doclip/releases/latest";

/// Public GitHub Releases `latest` browser page URL.
pub const GITHUB_LATEST_RELEASE_PAGE_URL: &str =
    "https://github.com/AlexGalhardo/doclip/releases/latest";

/// Automatic background update check interval in seconds (1 hour).
pub const AUTO_UPGRADE_CHECK_INTERVAL_SECS: u64 = 3600;

/// Comparable Semantic Version (`major.minor.patch`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl SemVer {
    /// Parses a SemVer string such as `"v0.12.0"`, `"0.13.1"`, or `"v1.2.3-rc1"`.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().trim_start_matches(['v', 'V']);
        let core = trimmed.split(['-', '+']).next()?.trim();
        let mut parts = core.split('.');
        let major: u64 = parts.next()?.parse().ok()?;
        let minor: u64 = parts.next()?.parse().ok()?;
        let patch: u64 = parts.next().unwrap_or("0").parse().ok()?;
        Some(Self {
            major,
            minor,
            patch,
        })
    }
}

/// Newer release discovered on GitHub Releases (`latest`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteReleaseInfo {
    pub tag_name: String,
    pub version: String,
    pub html_url: String,
    pub download_url: String,
    pub asset_name: String,
}

#[derive(Deserialize)]
struct GitHubLatestPayload {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<GitHubLatestAsset>,
}

#[derive(Deserialize)]
struct GitHubLatestAsset {
    name: String,
    browser_download_url: String,
}

/// Parses a GitHub `/releases/latest` JSON response and returns `Some(RemoteReleaseInfo)`
/// strictly when the remote release SemVer is newer than `current_version`.
///
/// # Errors
/// Returns an error if the JSON response cannot be parsed.
pub fn parse_github_latest_release(
    json_body: &str,
    current_version: &str,
    preferred_asset_suffixes: &[&str],
) -> Result<Option<RemoteReleaseInfo>, String> {
    let payload: GitHubLatestPayload = serde_json::from_str(json_body)
        .map_err(|err| format!("Invalid GitHub latest release JSON: {err}"))?;
    if payload.draft {
        return Ok(None);
    }
    let Some(remote_ver) = SemVer::parse(&payload.tag_name) else {
        return Ok(None);
    };
    let Some(current_ver) = SemVer::parse(current_version) else {
        return Ok(None);
    };
    if remote_ver <= current_ver {
        return Ok(None);
    }

    let html_url = if payload.html_url.trim().is_empty() {
        GITHUB_LATEST_RELEASE_PAGE_URL.to_string()
    } else {
        payload.html_url
    };

    let matched_asset = preferred_asset_suffixes.iter().find_map(|suffix| {
        let lower_suffix = suffix.to_ascii_lowercase();
        payload
            .assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().ends_with(&lower_suffix))
    });

    let (asset_name, download_url) = match matched_asset {
        Some(a) => (a.name.clone(), a.browser_download_url.clone()),
        None => (String::new(), html_url.clone()),
    };

    Ok(Some(RemoteReleaseInfo {
        tag_name: payload.tag_name,
        version: format!(
            "{}.{}.{}",
            remote_ver.major, remote_ver.minor, remote_ver.patch
        ),
        html_url,
        download_url,
        asset_name,
    }))
}

/// Supported image formats for playlist cover artwork.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CoverImageFormat {
    Png,
    Jpeg,
    Webp,
}

impl CoverImageFormat {
    /// Canonical lowercase file extension without leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
        }
    }

    /// HTTP `Content-Type` MIME string.
    #[must_use]
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

/// Verified metadata for a playlist cover image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistCoverInfo {
    pub format: CoverImageFormat,
    pub width: u32,
    pub height: u32,
    pub size_bytes: usize,
}

fn parse_png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Some((w, h))
}

fn parse_jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut i = 2usize;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i] != 0xFF {
            i += 1;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let seg_len = usize::from(u16::from_be_bytes([bytes[i], bytes[i + 1]]));
        if seg_len < 2 || i + seg_len > bytes.len() {
            break;
        }
        let is_sof = matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        );
        if is_sof && seg_len >= 7 && i + 7 <= bytes.len() {
            let h = u32::from(u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]));
            let w = u32::from(u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]));
            return Some((w, h));
        }
        i += seg_len;
    }
    None
}

fn parse_webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 25 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
        return None;
    }
    match &bytes[12..16] {
        b"VP8X" if bytes.len() >= 30 => {
            let w = 1
                + (u32::from(bytes[24])
                    | (u32::from(bytes[25]) << 8)
                    | (u32::from(bytes[26]) << 16));
            let h = 1
                + (u32::from(bytes[27])
                    | (u32::from(bytes[28]) << 8)
                    | (u32::from(bytes[29]) << 16));
            Some((w, h))
        }
        b"VP8L" if bytes.len() >= 25 && bytes[20] == 0x2F => {
            let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
            let w = (bits & 0x3FFF) + 1;
            let h = ((bits >> 14) & 0x3FFF) + 1;
            Some((w, h))
        }
        b"VP8 "
            if bytes.len() >= 30 && bytes[23] == 0x9D && bytes[24] == 0x01 && bytes[25] == 0x2A =>
        {
            let w = u32::from(u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF);
            let h = u32::from(u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF);
            Some((w, h))
        }
        _ => None,
    }
}

/// Validates an imported playlist cover image strictly by file size, magic bytes (PNG/JPEG/WebP),
/// pixel dimensions (`256×256`..=`4096×4096`), and near-square aspect ratio (`<= 1.5:1`).
///
/// # Errors
/// Returns a clear user-facing validation message explaining which requirement failed.
pub fn validate_playlist_cover_bytes(bytes: &[u8]) -> Result<PlaylistCoverInfo, String> {
    if bytes.len() < 24 {
        return Err("Cover image file is empty or corrupted.".into());
    }
    if bytes.len() > PLAYLIST_COVER_MAX_BYTES {
        return Err(format!(
            "Cover image is too large ({}). Maximum allowed size is 5 MB.",
            format_bytes(bytes.len() as u64)
        ));
    }

    let (format, (width, height)) = if let Some(dims) = parse_png_dimensions(bytes) {
        (CoverImageFormat::Png, dims)
    } else if let Some(dims) = parse_jpeg_dimensions(bytes) {
        (CoverImageFormat::Jpeg, dims)
    } else if let Some(dims) = parse_webp_dimensions(bytes) {
        (CoverImageFormat::Webp, dims)
    } else {
        return Err(
            "Unsupported image format. Use a valid PNG, JPG/JPEG, or WebP file (recommended: 512×512 square)."
                .into(),
        );
    };

    if width == 0 || height == 0 {
        return Err("Cover image has invalid zero dimensions.".into());
    }
    if width < PLAYLIST_COVER_MIN_DIM || height < PLAYLIST_COVER_MIN_DIM {
        return Err(format!(
            "Cover image is too small ({width}×{height} px). Minimum is {PLAYLIST_COVER_MIN_DIM}×{PLAYLIST_COVER_MIN_DIM} px (ideal 512×512 or 1024×1024 square)."
        ));
    }
    if width > PLAYLIST_COVER_MAX_DIM || height > PLAYLIST_COVER_MAX_DIM {
        return Err(format!(
            "Cover image is too large ({width}×{height} px). Maximum is {PLAYLIST_COVER_MAX_DIM}×{PLAYLIST_COVER_MAX_DIM} px."
        ));
    }

    let long_side = f64::from(width.max(height));
    let short_side = f64::from(width.min(height));
    let ratio = long_side / short_side;
    if ratio > PLAYLIST_COVER_MAX_ASPECT_RATIO + 0.001 {
        return Err(format!(
            "Cover image aspect ratio ({width}×{height}, {ratio:.2}:1) is too wide or tall for a square playlist tile. Use a square 1:1 image (or at most 3:2 / 2:3)."
        ));
    }

    Ok(PlaylistCoverInfo {
        format,
        width,
        height,
        size_bytes: bytes.len(),
    })
}

/// Detects the HTTP MIME type of a cover image path by extension.
#[must_use]
pub fn cover_mime_from_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        _ => "image/png",
    }
}

/// Fresh open-source installs do not pre-create personal Vault folders inside `exports/`.
/// Each user creates their own playlists/folders (or lets uploads lazily create `exports/outros/`).
pub const DEFAULT_VAULTS: &[(&str, &str)] = &[];

/// Fresh open-source installs do not pre-create personal categories; users create their own
/// custom categories explicitly (up to `MAX_CATEGORIES = 100`). Creating a playlist does not
/// automatically create a category.
pub const DEFAULT_CATEGORIES: &[(&str, &str, &str)] = &[];

/// Palette used when auto-assigning colors to user-created categories.
pub const CATEGORY_COLOR_PALETTE: &[&str] = &[
    "#10b981", "#f59e0b", "#ec4899", "#14b8a6", "#3b82f6", "#8b5cf6", "#f43f5e", "#f97316",
    "#06b6d4", "#84cc16", "#eab308", "#6366f1", "#a855f7", "#0ea5e9", "#22c55e", "#ef4444",
];

fn fold_diacritic_ascii(ch: char) -> Option<char> {
    match ch {
        'a'..='z' | 'A'..='Z' | '0'..='9' => Some(ch),
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => Some('A'),
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => Some('E'),
        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => Some('I'),
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => Some('O'),
        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => Some('U'),
        'ç' | 'Ç' => Some('C'),
        'ñ' | 'Ñ' => Some('N'),
        _ => None,
    }
}

/// Validates and normalizes a category name to strictly UPPERCASE ASCII letters, digits, and single spaces.
/// Rejects any special characters (punctuation, symbols, underscores, etc.).
///
/// # Errors
/// Returns an error if the input is empty or contains forbidden special characters.
pub fn sanitize_category_name(raw: &str) -> Result<(String, String), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Category name cannot be empty.".into());
    }
    let mut upper = String::with_capacity(trimmed.len());
    let mut prev_space = true;
    for ch in trimmed.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                upper.push(' ');
                prev_space = true;
            }
            continue;
        }
        let Some(ascii) = fold_diacritic_ascii(ch) else {
            return Err(
                "Category name allows only letters and numbers (no special characters).".into(),
            );
        };
        upper.push(ascii.to_ascii_uppercase());
        prev_space = false;
    }
    let final_upper = upper.trim().to_string();
    if final_upper.is_empty() {
        return Err("Category name cannot be empty.".into());
    }
    if final_upper.chars().count() > 48 {
        return Err("Category name must be at most 48 characters.".into());
    }
    let slug = final_upper.to_ascii_lowercase().replace(' ', "-");
    Ok((final_upper, slug))
}

/// Returns the nesting depth of a Vault name (`"games"` -> `1`, `"games/gta6"` -> `2`).
#[must_use]
pub fn vault_depth(vault_name: &str) -> usize {
    vault_name
        .split(['/', '\\'])
        .filter(|seg| !seg.trim().is_empty())
        .count()
}

/// Parent folder name of a nested playlist (`"artist/album"` -> `Some("artist")`).
#[must_use]
pub fn vault_parent_name(vault_name: &str) -> Option<&str> {
    vault_name
        .split_once('/')
        .or_else(|| vault_name.split_once('\\'))
        .map(|(parent, _)| parent)
        .filter(|parent| !parent.is_empty())
}

/// Short leaf name of a playlist (`"artist/album"` -> `"album"`, `"artist"` -> `"artist"`).
#[must_use]
pub fn vault_leaf_name(vault_name: &str) -> &str {
    vault_name
        .rsplit_once('/')
        .or_else(|| vault_name.rsplit_once('\\'))
        .map_or(vault_name, |(_, leaf)| leaf)
}

/// All vault IDs covered when `selected_vault_id` is chosen: itself plus any direct child
/// playlists nested under it (`"parent/*"`).
#[must_use]
pub fn vault_scope_ids(vaults: &[VaultFolder], selected_vault_id: i64) -> Vec<i64> {
    let Some(selected) = vaults.iter().find(|v| v.id == selected_vault_id) else {
        return vec![selected_vault_id];
    };
    let mut ids = vec![selected.id];
    if vault_depth(&selected.name) == 1 {
        for v in vaults {
            if vault_parent_name(&v.name) == Some(selected.name.as_str()) {
                ids.push(v.id);
            }
        }
    }
    ids
}

/// One top-level artist/folder entry with its nested child playlists for accordion display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultGroup {
    pub parent: VaultFolder,
    pub children: Vec<VaultFolder>,
    /// Total clips in `parent` plus all its `children`.
    pub total_assets: usize,
}

/// Groups a flat vault list into top-level parent/artist folders with their nested child playlists.
#[must_use]
pub fn group_vaults(vaults: &[VaultFolder]) -> Vec<VaultGroup> {
    let mut groups: Vec<VaultGroup> = vaults
        .iter()
        .filter(|v| vault_depth(&v.name) <= 1)
        .cloned()
        .map(|parent| {
            let total_assets = parent.asset_count;
            VaultGroup {
                parent,
                children: Vec::new(),
                total_assets,
            }
        })
        .collect();

    for vault in vaults.iter().filter(|v| vault_depth(&v.name) > 1) {
        if let Some(parent_name) = vault_parent_name(&vault.name)
            && let Some(group) = groups.iter_mut().find(|g| g.parent.name == parent_name)
        {
            group.total_assets += vault.asset_count;
            group.children.push(vault.clone());
        } else {
            groups.push(VaultGroup {
                total_assets: vault.asset_count,
                parent: vault.clone(),
                children: Vec::new(),
            });
        }
    }

    groups
}

/// Converts a `snake_case` Vault folder name (e.g. `nao_acredito`, `games`, `games/gta6`) into its linked UPPERCASE category name.
#[must_use]
pub fn vault_folder_to_category_name(folder_name: &str) -> String {
    let spaced = folder_name.replace(['_', '/', '\\'], " ");
    sanitize_category_name(&spaced)
        .map(|(upper, _)| upper)
        .unwrap_or_else(|_| "OUTROS".to_string())
}

/// Validates and normalizes a video/audio asset name (enforcing 4..=128 chars and unified title == disk stem).
///
/// # Errors
/// Returns an error when the cleaned name has fewer than 4 or more than 128 characters.
pub fn validate_asset_name(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!(
            "Asset name is required ({MIN_ASSET_NAME_LEN} to {MAX_ASSET_NAME_LEN} characters)."
        ));
    }
    let without_ext = trimmed
        .strip_suffix(".mp4")
        .or_else(|| trimmed.strip_suffix(".MP4"))
        .or_else(|| trimmed.strip_suffix(".mp3"))
        .or_else(|| trimmed.strip_suffix(".MP3"))
        .unwrap_or(trimmed);

    let mut clean = String::with_capacity(without_ext.len());
    let mut prev_sep = false;
    for ch in without_ext.chars() {
        let forbidden = matches!(
            ch,
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0'..='\x1f'
        );
        if forbidden || ch.is_whitespace() {
            if !prev_sep && !clean.is_empty() {
                clean.push('_');
                prev_sep = true;
            }
        } else {
            clean.push(ch);
            prev_sep = false;
        }
    }
    let final_name = clean.trim_matches(['_', '.', ' ']).to_string();
    let len = final_name.chars().count();
    if len < MIN_ASSET_NAME_LEN {
        return Err(format!(
            "Asset name must have at least {MIN_ASSET_NAME_LEN} characters (got {len})."
        ));
    }
    if len > MAX_ASSET_NAME_LEN {
        return Err(format!(
            "Asset name must have at most {MAX_ASSET_NAME_LEN} characters (got {len})."
        ));
    }
    Ok(final_name)
}

/// Normalizes a Vault folder name to strict `snake_case` lowercase ASCII (no spaces or special chars).
///
/// # Errors
/// Returns an error if the normalized name would be empty.
pub fn sanitize_vault_folder_name(raw: &str) -> Result<String, String> {
    let mut out = String::with_capacity(raw.len());
    let mut prev_underscore = true;

    for ch in raw.trim().chars() {
        let mapped: Option<char> = match ch {
            'a'..='z' | '0'..='9' => Some(ch),
            'A'..='Z' => Some(ch.to_ascii_lowercase()),
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => Some('a'),
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => Some('e'),
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => Some('i'),
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => Some('o'),
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => Some('u'),
            'ç' | 'Ç' => Some('c'),
            'ñ' | 'Ñ' => Some('n'),
            ' ' | '-' | '_' | '.' | '/' | '\\' => None,
            _ => continue,
        };
        match mapped {
            Some(c) => {
                out.push(c);
                prev_underscore = false;
            }
            None => {
                if !prev_underscore {
                    out.push('_');
                    prev_underscore = true;
                }
            }
        }
    }

    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        return Err(
            "Folder name must use snake_case lowercase letters/numbers (e.g., games, nao_acredito)."
                .into(),
        );
    }
    Ok(trimmed)
}

/// Returns the `video/` or `audio/` subfolder inside a Vault folder (idempotent if already inside).
#[must_use]
pub fn vault_media_subdir(vault_folder: &Path, format: &str) -> std::path::PathBuf {
    let sub = if DownloadFormat::parse(format).is_some_and(DownloadFormat::is_audio) {
        "audio"
    } else {
        "video"
    };
    if vault_folder
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("video") || n.eq_ignore_ascii_case("audio"))
    {
        return vault_folder.to_path_buf();
    }
    vault_folder.join(sub)
}

/// Ensures both `video/` and `audio/` subfolders exist inside a Vault directory.
pub fn ensure_vault_subfolders(vault_folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(vault_folder.join("video"))?;
    std::fs::create_dir_all(vault_folder.join("audio"))?;
    Ok(())
}

/// High-level grouping for supported remote platforms (used by CLI `doclip sites` and docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SiteCategory {
    Video,
    Social,
    Audio,
    Stream,
}

impl SiteCategory {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Video => "Video & Live",
            Self::Social => "Social & Posts",
            Self::Audio => "Audio",
            Self::Stream => "Streams & Any Web Page",
        }
    }
}

/// Maximum duration (seconds) allowed for a single Video-to-GIF export (prevents accidental multi-GB GIFs).
pub const MAX_GIF_DURATION_SECS: f64 = 120.0;
pub const DEFAULT_GIF_WIDTH: u32 = 480;
pub const MIN_GIF_WIDTH: u32 = 120;
pub const MAX_GIF_WIDTH: u32 = 1280;
pub const DEFAULT_GIF_FPS: u32 = 12;
pub const MIN_GIF_FPS: u32 = 1;
pub const MAX_GIF_FPS: u32 = 30;

/// Partial time range for `--section` downloads (`start-end`, `start-`, or `-end`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SectionSpec {
    pub start_secs: Option<f64>,
    pub end_secs: Option<f64>,
}

impl SectionSpec {
    /// Formats this section for `yt-dlp --download-sections` (e.g. `*60.000-150.000` or `*60.000-inf`).
    #[must_use]
    pub fn to_ytdlp_arg(&self) -> String {
        let start = self.start_secs.unwrap_or(0.0);
        match self.end_secs {
            Some(end) => format!("*{start:.3}-{end:.3}"),
            None => format!("*{start:.3}-inf"),
        }
    }
}

/// Parameters for converting a video clip into a palette-optimized `.gif` via FFmpeg.
#[derive(Debug, Clone)]
pub struct GifRequest {
    pub input_path: std::path::PathBuf,
    pub output_path: std::path::PathBuf,
    pub start_secs: Option<f64>,
    pub end_secs: Option<f64>,
    pub width: u32,
    pub fps: u32,
}

/// Metadata of a completed Video-to-GIF conversion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GifResult {
    pub output_path: String,
    pub width: u32,
    pub fps: u32,
    pub duration_secs: f64,
    pub size_bytes: u64,
}

/// Parses a human timestamp (`90`, `12.5`, `1:30`, `1:02:15.5`) into non-negative seconds.
///
/// # Errors
/// Returns a message when the timestamp is empty, negative, non-finite, or malformed.
pub fn parse_timestamp_secs(raw: &str) -> Result<f64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Timestamp cannot be empty.".into());
    }
    let parts: Vec<&str> = trimmed.split(':').collect();
    let secs = match parts.as_slice() {
        [s] => s.parse::<f64>().map_err(|_| {
            format!("Invalid timestamp '{trimmed}'. Use seconds or MM:SS / HH:MM:SS.")
        })?,
        [m, s] => {
            let mins: f64 = m
                .parse()
                .map_err(|_| format!("Invalid minutes in timestamp '{trimmed}'."))?;
            let sec: f64 = s
                .parse()
                .map_err(|_| format!("Invalid seconds in timestamp '{trimmed}'."))?;
            if !(0.0..60.0).contains(&sec) || mins < 0.0 {
                return Err(format!("Invalid MM:SS timestamp '{trimmed}'."));
            }
            mins * 60.0 + sec
        }
        [h, m, s] => {
            let hours: f64 = h
                .parse()
                .map_err(|_| format!("Invalid hours in timestamp '{trimmed}'."))?;
            let mins: f64 = m
                .parse()
                .map_err(|_| format!("Invalid minutes in timestamp '{trimmed}'."))?;
            let sec: f64 = s
                .parse()
                .map_err(|_| format!("Invalid seconds in timestamp '{trimmed}'."))?;
            if hours < 0.0 || !(0.0..60.0).contains(&mins) || !(0.0..60.0).contains(&sec) {
                return Err(format!("Invalid HH:MM:SS timestamp '{trimmed}'."));
            }
            hours * 3600.0 + mins * 60.0 + sec
        }
        _ => {
            return Err(format!(
                "Invalid timestamp '{trimmed}'. Use seconds, MM:SS, or HH:MM:SS."
            ));
        }
    };
    if !secs.is_finite() || secs < 0.0 {
        return Err(format!(
            "Timestamp '{trimmed}' must be a non-negative finite time."
        ));
    }
    Ok(secs)
}

/// Parses a section range such as `1:00-2:30`, `0:15-`, or `-45`.
///
/// # Errors
/// Returns an error if both bounds are omitted, `end <= start`, or the span exceeds 2 hours.
pub fn parse_section_spec(raw: &str) -> Result<SectionSpec, String> {
    let trimmed = raw.trim();
    let Some((left, right)) = trimmed.split_once('-') else {
        return Err(format!(
            "Invalid section '{trimmed}'. Use START-END (e.g. 1:00-2:30 or 1:00-)."
        ));
    };
    let start_secs = if left.trim().is_empty() {
        None
    } else {
        Some(parse_timestamp_secs(left)?)
    };
    let end_secs = if right.trim().is_empty() {
        None
    } else {
        Some(parse_timestamp_secs(right)?)
    };
    if start_secs.is_none() && end_secs.is_none() {
        return Err("Section must specify at least a start or end time.".into());
    }
    if let (Some(s), Some(e)) = (start_secs, end_secs) {
        if e <= s {
            return Err("Section end time must be greater than start time.".into());
        }
        if (e - s) > MAX_DURATION_SECS {
            return Err("Section length exceeds the 2-hour maximum ceiling.".into());
        }
    }
    Ok(SectionSpec {
        start_secs,
        end_secs,
    })
}

/// Parses a 1-based comma-separated item selector such as `"1,3,5-7"` into sorted unique indices.
///
/// # Errors
/// Returns an error for empty input, index `0`, inverted ranges (`7-5`), or spans over 5,000 items.
pub fn parse_item_selection(raw: &str) -> Result<Vec<usize>, String> {
    const MAX_SELECTION: usize = 5_000;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Item selection cannot be empty (e.g. 1,3,5-7).".into());
    }
    let mut selected = std::collections::BTreeSet::new();
    for token in trimmed.split(',') {
        let part = token.trim();
        if part.is_empty() {
            return Err(format!("Invalid item list '{trimmed}'."));
        }
        if let Some((a, b)) = part.split_once('-') {
            let start: usize = a
                .trim()
                .parse()
                .map_err(|_| format!("Invalid range start in '{part}'."))?;
            let end: usize = b
                .trim()
                .parse()
                .map_err(|_| format!("Invalid range end in '{part}'."))?;
            if start == 0 || end < start {
                return Err(format!(
                    "Invalid range '{part}': indices are 1-based and start must be <= end."
                ));
            }
            if end - start + 1 > MAX_SELECTION || selected.len() + (end - start + 1) > MAX_SELECTION
            {
                return Err(format!(
                    "Item selection exceeds maximum of {MAX_SELECTION} entries."
                ));
            }
            for idx in start..=end {
                selected.insert(idx);
            }
        } else {
            let idx: usize = part
                .parse()
                .map_err(|_| format!("Invalid item number '{part}'."))?;
            if idx == 0 {
                return Err("Item numbers are 1-based (minimum 1).".into());
            }
            if selected.len() >= MAX_SELECTION {
                return Err(format!(
                    "Item selection exceeds maximum of {MAX_SELECTION} entries."
                ));
            }
            selected.insert(idx);
        }
    }
    Ok(selected.into_iter().collect())
}

/// Validates a `yt-dlp` bandwidth limit such as `500K`, `2M`, `1.5M`, or `250000`.
///
/// # Errors
/// Returns an error if the string contains invalid characters or zero/negative rates.
pub fn validate_rate_limit(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Rate limit cannot be empty (e.g. 500K, 2M).".into());
    }
    let (num_part, suffix) = match trimmed.chars().last() {
        Some(c) if matches!(c, 'K' | 'k' | 'M' | 'm' | 'G' | 'g') => {
            (&trimmed[..trimmed.len() - 1], Some(c.to_ascii_uppercase()))
        }
        _ => (trimmed, None),
    };
    let val: f64 = num_part
        .parse()
        .map_err(|_| format!("Invalid rate limit '{trimmed}'. Use e.g. 500K or 2M."))?;
    if !val.is_finite() || val <= 0.0 {
        return Err(format!("Rate limit '{trimmed}' must be greater than zero."));
    }
    match suffix {
        Some(s) => Ok(format!("{num_part}{s}")),
        None => Ok(num_part.to_string()),
    }
}

/// Validates an HTTP(S) or SOCKS proxy URL for `yt-dlp --proxy`.
///
/// # Errors
/// Returns an error when the scheme is unsupported or the URL contains control/whitespace chars.
pub fn validate_proxy_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Proxy URL must be a single valid URL without spaces.".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    let ok_scheme = lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("socks4://")
        || lower.starts_with("socks5://")
        || lower.starts_with("socks5h://");
    if !ok_scheme {
        return Err(
            "Proxy URL must start with http://, https://, socks4://, socks5://, or socks5h://."
                .into(),
        );
    }
    Ok(trimmed.to_string())
}

/// Validates comma-separated SponsorBlock categories for `yt-dlp --sponsorblock-remove`/`mark`.
///
/// # Errors
/// Returns an error when an unknown category name is supplied.
pub fn validate_sponsorblock_categories(raw: &str) -> Result<String, String> {
    const ALLOWED: &[&str] = &[
        "default",
        "all",
        "sponsor",
        "intro",
        "outro",
        "selfpromo",
        "preview",
        "filler",
        "interaction",
        "music_offtopic",
        "poi_highlight",
        "chapter",
    ];
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(
            "SponsorBlock categories cannot be empty (e.g. default or sponsor,intro).".into(),
        );
    }
    let mut cleaned = Vec::new();
    for part in trimmed.split(',') {
        let cat = part.trim().to_ascii_lowercase();
        if !ALLOWED.contains(&cat.as_str()) {
            return Err(format!(
                "Unknown SponsorBlock category '{cat}'. Allowed: {}.",
                ALLOWED.join(", ")
            ));
        }
        cleaned.push(cat);
    }
    Ok(cleaned.join(","))
}

/// Supported media platforms and local creation origins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaPlatform {
    YouTube,
    X,
    Reddit,
    Instagram,
    TikTok,
    Facebook,
    Threads,
    Bluesky,
    Tumblr,
    Pinterest,
    Imgur,
    Vimeo,
    Dailymotion,
    Twitch,
    Kick,
    Rumble,
    Odysee,
    PeerTube,
    Vk,
    Bilibili,
    Douyin,
    Xiaohongshu,
    Weibo,
    Kuaishou,
    Loom,
    Ted,
    InternetArchive,
    Streamable,
    SoundCloud,
    Mixcloud,
    Bandcamp,
    DirectStream,
    WebPage,
    Local,
    Edited,
    Split60,
}

fn host_matches(host: &str, domain: &str) -> bool {
    host == domain
        || (host.len() > domain.len()
            && host.ends_with(domain)
            && host.as_bytes()[host.len() - domain.len() - 1] == b'.')
}

fn host_matches_any(host: &str, domains: &[&str]) -> bool {
    domains.iter().any(|domain| host_matches(host, domain))
}

fn is_pinterest_host(host: &str) -> bool {
    if host == "pin.it" || host_matches(host, "pinterest.com") {
        return true;
    }
    // Country-code Pinterest domains such as `br.pinterest.com`, `pinterest.co.uk`, `pinterest.fr`.
    host.split('.').any(|label| label == "pinterest")
        && !host.ends_with(".pinterest.evil")
        && (host.starts_with("pinterest.") || host.contains(".pinterest."))
        && {
            let after = host
                .rsplit_once("pinterest.")
                .map_or("", |(_, suffix)| suffix);
            matches!(
                after,
                "com"
                    | "co.uk"
                    | "fr"
                    | "de"
                    | "es"
                    | "it"
                    | "jp"
                    | "ca"
                    | "com.au"
                    | "com.mx"
                    | "com.br"
                    | "pt"
                    | "nl"
                    | "at"
                    | "ch"
                    | "se"
                    | "dk"
                    | "ie"
                    | "nz"
                    | "ph"
                    | "ru"
                    | "cl"
                    | "co.kr"
            )
        }
}

fn is_peertube_url(host: &str, lower_url: &str) -> bool {
    const KNOWN_INSTANCES: &[&str] = &[
        "peertube.tv",
        "framatube.org",
        "tilvids.com",
        "spectra.video",
        "diode.zone",
        "makertube.net",
        "peertube.social",
    ];
    if host_matches_any(host, KNOWN_INSTANCES)
        || host.starts_with("peertube.")
        || host.contains(".peertube.")
    {
        return true;
    }
    if !is_public_https_url(lower_url) {
        return false;
    }
    url_path_only(lower_url).starts_with("/videos/watch/")
}

impl MediaPlatform {
    /// Canonical lowercase storage slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::YouTube => "youtube",
            Self::X => "x",
            Self::Reddit => "reddit",
            Self::Instagram => "instagram",
            Self::TikTok => "tiktok",
            Self::Facebook => "facebook",
            Self::Threads => "threads",
            Self::Bluesky => "bluesky",
            Self::Tumblr => "tumblr",
            Self::Pinterest => "pinterest",
            Self::Imgur => "imgur",
            Self::Vimeo => "vimeo",
            Self::Dailymotion => "dailymotion",
            Self::Twitch => "twitch",
            Self::Kick => "kick",
            Self::Rumble => "rumble",
            Self::Odysee => "odysee",
            Self::PeerTube => "peertube",
            Self::Vk => "vk",
            Self::Bilibili => "bilibili",
            Self::Douyin => "douyin",
            Self::Xiaohongshu => "xiaohongshu",
            Self::Weibo => "weibo",
            Self::Kuaishou => "kuaishou",
            Self::Loom => "loom",
            Self::Ted => "ted",
            Self::InternetArchive => "internet_archive",
            Self::Streamable => "streamable",
            Self::SoundCloud => "soundcloud",
            Self::Mixcloud => "mixcloud",
            Self::Bandcamp => "bandcamp",
            Self::DirectStream => "stream",
            Self::WebPage => "web",
            Self::Local => "local",
            Self::Edited => "edited",
            Self::Split60 => "split60",
        }
    }

    /// Human-readable label shown in UI tabs and badges.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::YouTube => "YouTube",
            Self::X => "X.com",
            Self::Reddit => "Reddit",
            Self::Instagram => "Instagram",
            Self::TikTok => "TikTok",
            Self::Facebook => "Facebook",
            Self::Threads => "Threads",
            Self::Bluesky => "Bluesky",
            Self::Tumblr => "Tumblr",
            Self::Pinterest => "Pinterest",
            Self::Imgur => "Imgur",
            Self::Vimeo => "Vimeo",
            Self::Dailymotion => "Dailymotion",
            Self::Twitch => "Twitch",
            Self::Kick => "Kick",
            Self::Rumble => "Rumble",
            Self::Odysee => "Odysee",
            Self::PeerTube => "PeerTube",
            Self::Vk => "VK",
            Self::Bilibili => "Bilibili",
            Self::Douyin => "Douyin",
            Self::Xiaohongshu => "Xiaohongshu",
            Self::Weibo => "Weibo",
            Self::Kuaishou => "Kuaishou",
            Self::Loom => "Loom",
            Self::Ted => "TED",
            Self::InternetArchive => "Internet Archive",
            Self::Streamable => "Streamable",
            Self::SoundCloud => "SoundCloud",
            Self::Mixcloud => "Mixcloud",
            Self::Bandcamp => "Bandcamp",
            Self::DirectStream => "HLS / DASH",
            Self::WebPage => "Web Page",
            Self::Local => "Local",
            Self::Edited => "Editado",
            Self::Split60 => "60s Reels",
        }
    }

    /// Grouping category for CLI `doclip sites` and reference listings.
    #[must_use]
    pub const fn site_category(self) -> Option<SiteCategory> {
        match self {
            Self::YouTube
            | Self::Vimeo
            | Self::Dailymotion
            | Self::Twitch
            | Self::Kick
            | Self::Rumble
            | Self::Odysee
            | Self::PeerTube
            | Self::Vk
            | Self::Bilibili
            | Self::Douyin
            | Self::Kuaishou
            | Self::Loom
            | Self::Ted
            | Self::InternetArchive
            | Self::Streamable => Some(SiteCategory::Video),
            Self::X
            | Self::Reddit
            | Self::Instagram
            | Self::TikTok
            | Self::Facebook
            | Self::Threads
            | Self::Bluesky
            | Self::Tumblr
            | Self::Pinterest
            | Self::Imgur
            | Self::Xiaohongshu
            | Self::Weibo => Some(SiteCategory::Social),
            Self::SoundCloud | Self::Mixcloud | Self::Bandcamp => Some(SiteCategory::Audio),
            Self::DirectStream | Self::WebPage => Some(SiteCategory::Stream),
            Self::Local | Self::Edited | Self::Split60 => None,
        }
    }

    /// Whether this platform represents a remote download origin (any supported site, stream, or webpage).
    #[must_use]
    pub const fn is_remote(self) -> bool {
        !matches!(self, Self::Local | Self::Edited | Self::Split60)
    }

    /// Example placeholder URL for download forms and CLI `doclip sites`.
    #[must_use]
    pub const fn url_placeholder(self) -> &'static str {
        match self {
            Self::YouTube => "https://www.youtube.com/watch?v=...",
            Self::X => "https://x.com/user/status/...",
            Self::Reddit => "https://www.reddit.com/r/.../comments/...",
            Self::Instagram => "https://www.instagram.com/reel/...",
            Self::TikTok => "https://www.tiktok.com/@user/video/...",
            Self::Facebook => "https://www.facebook.com/watch/?v=...",
            Self::Threads => "https://www.threads.net/@user/post/...",
            Self::Bluesky => "https://bsky.app/profile/.../post/...",
            Self::Tumblr => "https://www.tumblr.com/blog/...",
            Self::Pinterest => "https://www.pinterest.com/pin/...",
            Self::Imgur => "https://imgur.com/gallery/...",
            Self::Vimeo => "https://vimeo.com/...",
            Self::Dailymotion => "https://www.dailymotion.com/video/...",
            Self::Twitch => "https://www.twitch.tv/videos/...",
            Self::Kick => "https://kick.com/...",
            Self::Rumble => "https://rumble.com/v...",
            Self::Odysee => "https://odysee.com/@channel/...",
            Self::PeerTube => "https://framatube.org/videos/watch/...",
            Self::Vk => "https://vk.com/video...",
            Self::Bilibili => "https://www.bilibili.com/video/BV...",
            Self::Douyin => "https://www.douyin.com/video/...",
            Self::Xiaohongshu => "https://www.xiaohongshu.com/explore/...",
            Self::Weibo => "https://weibo.com/tv/show/...",
            Self::Kuaishou => "https://www.kuaishou.com/short-video/...",
            Self::Loom => "https://www.loom.com/share/...",
            Self::Ted => "https://www.ted.com/talks/...",
            Self::InternetArchive => "https://archive.org/details/...",
            Self::Streamable => "https://streamable.com/...",
            Self::SoundCloud => "https://soundcloud.com/artist/track",
            Self::Mixcloud => "https://www.mixcloud.com/user/show/",
            Self::Bandcamp => "https://artist.bandcamp.com/track/...",
            Self::DirectStream => "https://.../playlist.m3u8",
            Self::WebPage => "https://example.com/video-page",
            Self::Local | Self::Edited | Self::Split60 => "https://...",
        }
    }

    /// Core 5 featured social/video platforms (kept concise for compact UI summaries).
    #[must_use]
    pub const fn download_platforms() -> &'static [Self] {
        &[
            Self::YouTube,
            Self::X,
            Self::Reddit,
            Self::Instagram,
            Self::TikTok,
        ]
    }

    /// All 31 named remote sites supported natively alongside `DirectStream` and `WebPage`.
    #[must_use]
    pub const fn supported_sites() -> &'static [Self] {
        &[
            Self::YouTube,
            Self::Instagram,
            Self::Facebook,
            Self::X,
            Self::Threads,
            Self::Bluesky,
            Self::TikTok,
            Self::Reddit,
            Self::Tumblr,
            Self::Pinterest,
            Self::Imgur,
            Self::Vimeo,
            Self::Dailymotion,
            Self::Twitch,
            Self::Kick,
            Self::Rumble,
            Self::Odysee,
            Self::PeerTube,
            Self::Vk,
            Self::Bilibili,
            Self::Douyin,
            Self::Xiaohongshu,
            Self::Weibo,
            Self::Kuaishou,
            Self::Loom,
            Self::Ted,
            Self::InternetArchive,
            Self::SoundCloud,
            Self::Mixcloud,
            Self::Bandcamp,
            Self::Streamable,
        ]
    }

    /// All 33 remote platform variants (31 named sites + HLS/DASH + generic video web page).
    #[must_use]
    pub const fn all_remote_platforms() -> &'static [Self] {
        &[
            Self::YouTube,
            Self::Instagram,
            Self::Facebook,
            Self::X,
            Self::Threads,
            Self::Bluesky,
            Self::TikTok,
            Self::Reddit,
            Self::Tumblr,
            Self::Pinterest,
            Self::Imgur,
            Self::Vimeo,
            Self::Dailymotion,
            Self::Twitch,
            Self::Kick,
            Self::Rumble,
            Self::Odysee,
            Self::PeerTube,
            Self::Vk,
            Self::Bilibili,
            Self::Douyin,
            Self::Xiaohongshu,
            Self::Weibo,
            Self::Kuaishou,
            Self::Loom,
            Self::Ted,
            Self::InternetArchive,
            Self::SoundCloud,
            Self::Mixcloud,
            Self::Bandcamp,
            Self::Streamable,
            Self::DirectStream,
            Self::WebPage,
        ]
    }

    /// Validates that a URL belongs to this download platform.
    ///
    /// # Errors
    /// Returns a user-facing Portuguese error message when the URL is empty, malformed,
    /// points to a private/local address, or points to a different domain.
    pub fn validate_url(self, raw_url: &str) -> Result<String, String> {
        let url = raw_url.trim();
        if url.is_empty() {
            return Err("Informe o link do vídeo antes de baixar.".into());
        }
        if url.chars().any(char::is_control) {
            return Err("O link contém caracteres inválidos.".into());
        }
        let lower = url.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err("O link deve começar com http:// ou https://.".into());
        }

        let authority = lower
            .strip_prefix("https://")
            .or_else(|| lower.strip_prefix("http://"))
            .unwrap_or("")
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("");
        if authority.is_empty() || authority.contains('@') {
            return Err("O link informado é inválido.".into());
        }
        let host = if let Some(bracketed) = authority.strip_prefix('[') {
            bracketed.split(']').next().unwrap_or("")
        } else {
            authority.split(':').next().unwrap_or("")
        };

        let valid = match self {
            Self::YouTube => {
                host_matches_any(host, &["youtu.be", "youtube.com", "youtube-nocookie.com"])
            }
            Self::X => host_matches_any(
                host,
                &["x.com", "twitter.com", "fxtwitter.com", "vxtwitter.com"],
            ),
            Self::Reddit => host_matches_any(host, &["reddit.com", "redd.it"]),
            Self::Instagram => host_matches_any(host, &["instagram.com", "instagr.am"]),
            Self::TikTok => host_matches_any(host, &["tiktok.com"]),
            Self::Facebook => host_matches_any(host, &["facebook.com", "fb.watch", "fb.com"]),
            Self::Threads => host_matches_any(host, &["threads.net", "threads.com"]),
            Self::Bluesky => host_matches_any(host, &["bsky.app", "bsky.social"]),
            Self::Tumblr => host_matches_any(host, &["tumblr.com"]),
            Self::Pinterest => is_pinterest_host(host),
            Self::Imgur => host_matches_any(host, &["imgur.com"]),
            Self::Vimeo => host_matches_any(host, &["vimeo.com"]),
            Self::Dailymotion => host_matches_any(host, &["dailymotion.com", "dai.ly"]),
            Self::Twitch => host_matches_any(host, &["twitch.tv"]),
            Self::Kick => host_matches_any(host, &["kick.com"]),
            Self::Rumble => host_matches_any(host, &["rumble.com"]),
            Self::Odysee => host_matches_any(host, &["odysee.com", "lbry.tv"]),
            Self::PeerTube => is_peertube_url(host, &lower),
            Self::Vk => host_matches_any(host, &["vk.com", "vkvideo.ru", "vk.ru"]),
            Self::Bilibili => host_matches_any(host, &["bilibili.com", "b23.tv", "bilibili.tv"]),
            Self::Douyin => host_matches_any(host, &["douyin.com", "iesdouyin.com"]),
            Self::Xiaohongshu => host_matches_any(host, &["xiaohongshu.com", "xhslink.com"]),
            Self::Weibo => host_matches_any(host, &["weibo.com", "weibo.cn"]),
            Self::Kuaishou => {
                host_matches_any(host, &["kuaishou.com", "gifshow.com", "chenzhongtech.com"])
            }
            Self::Loom => host_matches_any(host, &["loom.com"]),
            Self::Ted => host_matches_any(host, &["ted.com"]),
            Self::InternetArchive => host_matches_any(host, &["archive.org"]),
            Self::Streamable => host_matches_any(host, &["streamable.com"]),
            Self::SoundCloud => host_matches_any(host, &["soundcloud.com", "snd.sc"]),
            Self::Mixcloud => host_matches_any(host, &["mixcloud.com"]),
            Self::Bandcamp => host_matches_any(host, &["bandcamp.com"]),
            Self::DirectStream => is_public_stream_manifest_url(&lower),
            Self::WebPage => is_public_https_url(&lower),
            Self::Local | Self::Edited | Self::Split60 => false,
        };

        if !valid {
            return Err(format!(
                "Este link não parece ser do {}. Verifique a aba escolhida ou o endereço informado.",
                self.display_name()
            ));
        }

        Ok(url.to_string())
    }

    /// Detects the platform from a shared URL: first tries all 31 named sites, then HLS/DASH
    /// manifests, and finally accepts any public `https://` page that plays video (`WebPage`).
    #[must_use]
    pub fn detect_from_url(raw_url: &str) -> Option<Self> {
        Self::supported_sites()
            .iter()
            .copied()
            .find(|platform| platform.validate_url(raw_url).is_ok())
            .or_else(|| {
                Self::DirectStream
                    .validate_url(raw_url)
                    .ok()
                    .map(|_| Self::DirectStream)
            })
            .or_else(|| {
                Self::WebPage
                    .validate_url(raw_url)
                    .ok()
                    .map(|_| Self::WebPage)
            })
    }
}

fn url_path_only(lower: &str) -> &str {
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or("");
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    rest.split(['?', '#'])
        .next()
        .unwrap_or("")
        .strip_prefix(authority)
        .unwrap_or("")
}

fn is_disallowed_ipv4(v4: std::net::Ipv4Addr) -> bool {
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        || (v4.octets()[0] == 100 && (v4.octets()[1] & 0b1100_0000) == 64)
}

/// Accepts public `https://` URLs while blocking loopback, link-local, CGNAT, and private
/// network hosts (SSRF protection for arbitrary web pages and stream manifests).
fn is_public_https_url(lower: &str) -> bool {
    let Some(rest) = lower.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let host = if let Some(bracketed) = authority.strip_prefix('[') {
        bracketed.split(']').next().unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    };
    if host.is_empty()
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.starts_with('.')
        || host.ends_with('.')
        || !host.contains('.')
    {
        return false;
    }
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        let disallowed = match ip {
            std::net::IpAddr::V4(v4) => is_disallowed_ipv4(v4),
            std::net::IpAddr::V6(v6) => {
                v6.is_loopback()
                    || v6.is_unspecified()
                    || v6.is_multicast()
                    || (v6.segments()[0] & 0xfe00) == 0xfc00
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
                    || v6.to_ipv4_mapped().is_some_and(is_disallowed_ipv4)
            }
        };
        if disallowed {
            return false;
        }
    }
    true
}

/// Accepts public `https://` HLS (`.m3u8`), MPEG-DASH (`.mpd`), or `.m3u` manifest URLs while
/// blocking loopback, link-local, and private network hosts (SSRF protection).
fn is_public_stream_manifest_url(lower: &str) -> bool {
    if !is_public_https_url(lower) {
        return false;
    }
    let path_only = url_path_only(lower);
    path_only.ends_with(".m3u8") || path_only.ends_with(".mpd") || path_only.ends_with(".m3u")
}

impl fmt::Display for MediaPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MediaPlatform {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "youtube" | "yt" => Ok(Self::YouTube),
            "x" | "x.com" | "twitter" => Ok(Self::X),
            "reddit" => Ok(Self::Reddit),
            "instagram" | "ig" | "reels" => Ok(Self::Instagram),
            "tiktok" => Ok(Self::TikTok),
            "facebook" | "fb" => Ok(Self::Facebook),
            "threads" => Ok(Self::Threads),
            "bluesky" | "bsky" => Ok(Self::Bluesky),
            "tumblr" => Ok(Self::Tumblr),
            "pinterest" | "pin" => Ok(Self::Pinterest),
            "imgur" => Ok(Self::Imgur),
            "vimeo" => Ok(Self::Vimeo),
            "dailymotion" | "dm" => Ok(Self::Dailymotion),
            "twitch" => Ok(Self::Twitch),
            "kick" => Ok(Self::Kick),
            "rumble" => Ok(Self::Rumble),
            "odysee" | "lbry" => Ok(Self::Odysee),
            "peertube" => Ok(Self::PeerTube),
            "vk" | "vkvideo" => Ok(Self::Vk),
            "bilibili" | "bili" => Ok(Self::Bilibili),
            "douyin" => Ok(Self::Douyin),
            "xiaohongshu" | "xhs" | "rednote" => Ok(Self::Xiaohongshu),
            "weibo" => Ok(Self::Weibo),
            "kuaishou" => Ok(Self::Kuaishou),
            "loom" => Ok(Self::Loom),
            "ted" => Ok(Self::Ted),
            "internet_archive" | "internet-archive" | "archive" | "archive.org" => {
                Ok(Self::InternetArchive)
            }
            "streamable" => Ok(Self::Streamable),
            "soundcloud" | "sc" => Ok(Self::SoundCloud),
            "mixcloud" => Ok(Self::Mixcloud),
            "bandcamp" => Ok(Self::Bandcamp),
            "stream" | "hls" | "dash" | "directstream" => Ok(Self::DirectStream),
            "web" | "webpage" | "page" | "any" => Ok(Self::WebPage),
            "local" => Ok(Self::Local),
            "edited" | "edit" => Ok(Self::Edited),
            "split60" | "60s" => Ok(Self::Split60),
            other => Err(format!("Plataforma desconhecida: '{other}'")),
        }
    }
}

/// Standard video quality tiers offered when supported by the probed remote video.
pub const STANDARD_VIDEO_HEIGHTS: [u32; 6] = [360, 480, 720, 1080, 1440, 2160];

/// One selectable video resolution probed from a remote URL before downloading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoQualityOption {
    pub height: u32,
    pub label: String,
    #[serde(default)]
    pub estimated_bytes: Option<u64>,
}

/// Typical audio encoding bitrate (kbps) used to estimate output file size before downloading.
#[must_use]
pub const fn estimated_audio_kbps(format: DownloadFormat) -> u32 {
    match format {
        DownloadFormat::Mp3 => 160,
        DownloadFormat::M4a | DownloadFormat::Aac => 144,
        DownloadFormat::Opus => 112,
        DownloadFormat::Ogg => 128,
        DownloadFormat::Flac => 900,
        DownloadFormat::Wav => 1411,
        DownloadFormat::Mp4 | DownloadFormat::Mkv | DownloadFormat::Webm | DownloadFormat::Mov => {
            128
        }
    }
}

/// Calibrated fallback combined (video + audio) bitrate (kbps) when a remote probe omits file size
/// and stream bitrate metadata.
#[must_use]
pub const fn fallback_video_total_kbps(height: u32) -> u32 {
    match height {
        2160.. => 20_000,
        1440..=2159 => 10_000,
        1080..=1439 => 5_000,
        720..=1079 => 2_500,
        480..=719 => 1_200,
        360..=479 => 700,
        _ => 400,
    }
}

/// Estimates audio download size in bytes for a clip of `duration_secs` in `format`.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn estimate_audio_size_bytes(duration_secs: f64, format: DownloadFormat) -> Option<u64> {
    if !duration_secs.is_finite() || duration_secs <= 0.0 {
        return None;
    }
    let bytes = (f64::from(estimated_audio_kbps(format)) * 1000.0 / 8.0 * duration_secs).round();
    (bytes >= 1.0).then_some(bytes as u64)
}

/// Estimates video download size in bytes for one quality tier, using the probed size when
/// available and falling back to calibrated resolution bitrate when metadata is absent.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn estimate_video_quality_bytes(
    duration_secs: f64,
    option: &VideoQualityOption,
) -> Option<u64> {
    if let Some(bytes) = option.estimated_bytes.filter(|&b| b > 0) {
        return Some(bytes);
    }
    if !duration_secs.is_finite() || duration_secs <= 0.0 {
        return None;
    }
    let bytes = (f64::from(fallback_video_total_kbps(option.height)) * 1000.0 / 8.0
        * duration_secs)
        .round();
    (bytes >= 1.0).then_some(bytes as u64)
}

/// Estimates download size in bytes for the currently selected format and optional max height.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn estimate_download_size_bytes(
    duration_secs: f64,
    qualities: &[VideoQualityOption],
    format: DownloadFormat,
    max_height: Option<u32>,
    fallback_height: u32,
) -> Option<u64> {
    if !format.is_video() {
        return estimate_audio_size_bytes(duration_secs, format);
    }
    let chosen = max_height
        .and_then(|h| qualities.iter().find(|q| q.height == h))
        .or_else(|| qualities.first());
    if let Some(option) = chosen {
        return estimate_video_quality_bytes(duration_secs, option);
    }
    if !duration_secs.is_finite() || duration_secs <= 0.0 {
        return None;
    }
    let height = if fallback_height > 0 {
        fallback_height
    } else {
        720
    };
    let bytes =
        (f64::from(fallback_video_total_kbps(height)) * 1000.0 / 8.0 * duration_secs).round();
    (bytes >= 1.0).then_some(bytes as u64)
}

/// Output subtitle format for separate or companion subtitle downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubtitleFormat {
    Srt,
    Vtt,
    Ass,
    Ssa,
}

impl SubtitleFormat {
    pub const ALL: [Self; 4] = [Self::Srt, Self::Vtt, Self::Ass, Self::Ssa];

    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Srt => "srt",
            Self::Vtt => "vtt",
            Self::Ass => "ass",
            Self::Ssa => "ssa",
        }
    }

    #[must_use]
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Srt => "application/x-subrip; charset=utf-8",
            Self::Vtt => "text/vtt; charset=utf-8",
            Self::Ass | Self::Ssa => "text/plain; charset=utf-8",
        }
    }

    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "srt" => Some(Self::Srt),
            "vtt" => Some(Self::Vtt),
            "ass" => Some(Self::Ass),
            "ssa" => Some(Self::Ssa),
            _ => None,
        }
    }
}

impl fmt::Display for SubtitleFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.extension())
    }
}

impl FromStr for SubtitleFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
            .ok_or_else(|| format!("Unsupported subtitle format '{s}'. Use srt, vtt, ass, or ssa."))
    }
}

/// Subtitle track advertised by a remote video during Stage 1 probing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubtitleTrack {
    pub lang: String,
    pub label: String,
    #[serde(default)]
    pub auto_generated: bool,
}

/// Companion subtitle file saved alongside a clip in the vault folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubtitleFile {
    pub file_name: String,
    pub file_path: String,
    pub lang: String,
    pub format: SubtitleFormat,
    pub size_bytes: u64,
}

/// Output format selected when downloading media.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadFormat {
    Mp4,
    Mkv,
    Webm,
    Mov,
    Mp3,
    M4a,
    Aac,
    Flac,
    Wav,
    Ogg,
    Opus,
}

impl DownloadFormat {
    /// Core video containers in priority order.
    pub const ALL_VIDEO: [Self; 4] = [Self::Mp4, Self::Mkv, Self::Webm, Self::Mov];

    /// Core audio formats in priority order.
    pub const ALL_AUDIO: [Self; 7] = [
        Self::Mp3,
        Self::M4a,
        Self::Aac,
        Self::Flac,
        Self::Wav,
        Self::Ogg,
        Self::Opus,
    ];

    /// All supported download formats.
    pub const ALL: [Self; 11] = [
        Self::Mp4,
        Self::Mkv,
        Self::Webm,
        Self::Mov,
        Self::Mp3,
        Self::M4a,
        Self::Aac,
        Self::Flac,
        Self::Wav,
        Self::Ogg,
        Self::Opus,
    ];

    /// Whether this format is a video container.
    #[must_use]
    pub const fn is_video(self) -> bool {
        matches!(self, Self::Mp4 | Self::Mkv | Self::Webm | Self::Mov)
    }

    /// Whether this format is audio-only.
    #[must_use]
    pub const fn is_audio(self) -> bool {
        !self.is_video()
    }

    /// Lossless audio formats are never passed through lossy re-compression.
    #[must_use]
    pub const fn is_lossless(self) -> bool {
        matches!(self, Self::Flac | Self::Wav)
    }

    /// Vault subfolder (`"video"` or `"audio"`).
    #[must_use]
    pub const fn media_subdir(self) -> &'static str {
        if self.is_audio() { "audio" } else { "video" }
    }

    /// File extension without leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Webm => "webm",
            Self::Mov => "mov",
            Self::Mp3 => "mp3",
            Self::M4a => "m4a",
            Self::Aac => "aac",
            Self::Flac => "flac",
            Self::Wav => "wav",
            Self::Ogg => "ogg",
            Self::Opus => "opus",
        }
    }

    /// Value passed to `yt-dlp --audio-format` when extracting audio.
    #[must_use]
    pub const fn yt_dlp_audio_format(self) -> Option<&'static str> {
        match self {
            Self::Mp3 => Some("mp3"),
            Self::M4a => Some("m4a"),
            Self::Aac => Some("aac"),
            Self::Flac => Some("flac"),
            Self::Wav => Some("wav"),
            Self::Ogg => Some("vorbis"),
            Self::Opus => Some("opus"),
            Self::Mp4 | Self::Mkv | Self::Webm | Self::Mov => None,
        }
    }

    /// HTTP `Content-Type` MIME string.
    #[must_use]
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Mp4 => "video/mp4",
            Self::Mkv => "video/x-matroska",
            Self::Webm => "video/webm",
            Self::Mov => "video/quicktime",
            Self::Mp3 => "audio/mpeg",
            Self::M4a => "audio/mp4",
            Self::Aac => "audio/aac",
            Self::Flac => "audio/flac",
            Self::Wav => "audio/wav",
            Self::Ogg => "audio/ogg",
            Self::Opus => "audio/opus",
        }
    }

    /// Parses a format string (with or without a leading dot, case-insensitive).
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "mp4" => Some(Self::Mp4),
            "mkv" => Some(Self::Mkv),
            "webm" => Some(Self::Webm),
            "mov" => Some(Self::Mov),
            "mp3" => Some(Self::Mp3),
            "m4a" => Some(Self::M4a),
            "aac" => Some(Self::Aac),
            "flac" => Some(Self::Flac),
            "wav" => Some(Self::Wav),
            "ogg" | "vorbis" => Some(Self::Ogg),
            "opus" => Some(Self::Opus),
            _ => None,
        }
    }
}

impl fmt::Display for DownloadFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.extension())
    }
}

impl FromStr for DownloadFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or_else(|| {
            format!(
                "Formato inválido '{s}'. Use mp4, mkv, webm, mov, mp3, m4a, aac, flac, wav, ogg ou opus."
            )
        })
    }
}

/// Asset classification category (e.g., Risadas, Danças, Games).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub color: String,
    pub sort_order: i64,
}

/// Managed local folder (Vault) that holds media assets on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultFolder {
    pub id: i64,
    pub name: String,
    pub folder_path: String,
    pub description: String,
    #[serde(default)]
    pub cover_image_path: String,
    pub asset_count: usize,
    pub size_bytes: u64,
    pub created_at: String,
    pub updated_at: String,
}

/// Supported popular video file extensions accepted for local upload (converted/compressed to `.mp4`).
pub const SUPPORTED_VIDEO_UPLOAD_EXTS: &[&str] =
    &["mp4", "mov", "mkv", "webm", "avi", "m4v", "flv", "wmv"];

/// Supported popular audio file extensions accepted for local upload (converted/compressed to `.mp3`).
pub const SUPPORTED_AUDIO_UPLOAD_EXTS: &[&str] =
    &["mp3", "wav", "m4a", "ogg", "flac", "aac", "opus"];

/// Detects whether an uploaded local media file is a supported video (`.mp4` target) or audio (`.mp3` target).
///
/// # Errors
/// Returns an error if the file extension is missing or unsupported.
pub fn detect_upload_format(path: &Path) -> Result<DownloadFormat, String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if SUPPORTED_VIDEO_UPLOAD_EXTS.contains(&ext.as_str()) {
        Ok(DownloadFormat::Mp4)
    } else if SUPPORTED_AUDIO_UPLOAD_EXTS.contains(&ext.as_str()) {
        Ok(DownloadFormat::Mp3)
    } else {
        Err(format!(
            "Unsupported media extension '.{ext}'. Supported videos: mp4, mov, mkv, webm, avi, m4v; audios: mp3, wav, m4a, ogg, flac."
        ))
    }
}

/// Saved video or audio asset inside a Vault.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaAsset {
    pub id: i64,
    pub vault_id: i64,
    pub vault_name: String,
    pub category_id: Option<i64>,
    pub category_name: String,
    pub category_color: String,
    pub title: String,
    pub file_name: String,
    pub file_path: String,
    pub format: String,
    pub platform: String,
    pub source_url: String,
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
    pub thumbnail_path: String,
    #[serde(default)]
    pub compressed: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl MediaAsset {
    /// Whether this clip's format is a video container.
    #[must_use]
    pub fn is_video(&self) -> bool {
        DownloadFormat::parse(&self.format).is_none_or(DownloadFormat::is_video)
    }

    /// Whether this clip's format is audio-only.
    #[must_use]
    pub fn is_audio(&self) -> bool {
        DownloadFormat::parse(&self.format).is_some_and(DownloadFormat::is_audio)
    }
}

/// Stored local user account (PBKDF2-HMAC-SHA256).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserAccount {
    pub id: i64,
    pub username: String,
    pub iterations: u32,
    pub salt: Vec<u8>,
    pub digest: Vec<u8>,
    pub is_admin: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Active authenticated session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSession {
    pub username: String,
    pub is_admin: bool,
    /// The account's session counter at sign-in. A password change raises it, which ends the
    /// sessions that carry an older one.
    #[serde(default)]
    pub session_version: u32,
    /// Signed in with [`crate::auth::OLD_PUBLIC_PASSWORD`].
    #[serde(default)]
    pub default_password: bool,
}

impl AuthSession {
    /// The session of a build with accounts turned off. No account has to exist: the name only
    /// labels what is shown.
    #[must_use]
    pub fn direct_access() -> Self {
        Self {
            username: "local".into(),
            is_admin: true,
            session_version: 0,
            default_password: false,
        }
    }
}

/// Global PC monitor resolution preset (StatCounter + Steam Hardware Survey top 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorSpec {
    pub code: &'static str,
    pub label: &'static str,
    pub width: u32,
    pub height: u32,
    pub tier: DisplayTier,
}

/// Adaptive desktop display tier derived automatically from monitor / viewport dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DisplayTier {
    /// `<= 1366px` wide (e.g. `1280×720`, `1366×768`).
    Compact,
    /// `1367..=1680px` wide (e.g. `1440×900`, `1536×864`, `1600×900`).
    Standard,
    /// `1681..=2200px` wide (e.g. `1920×1080`).
    FullHd,
    /// `2201..=3000px` wide (e.g. `2560×1440`, `2560×1600`).
    Qhd,
    /// `> 3000px` wide (e.g. `3440×1440`, `3840×2160`).
    UltraWide4k,
}

impl DisplayTier {
    /// Classifies a desktop display or viewport width into one of 5 harmonic UI tiers.
    #[must_use]
    pub const fn from_width(width: u32) -> Self {
        if width <= 1366 {
            Self::Compact
        } else if width <= 1680 {
            Self::Standard
        } else if width <= 2200 {
            Self::FullHd
        } else if width <= 3000 {
            Self::Qhd
        } else {
            Self::UltraWide4k
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Standard => "Standard",
            Self::FullHd => "Full HD",
            Self::Qhd => "QHD",
            Self::UltraWide4k => "4K / Ultra-Wide",
        }
    }
}

/// Top 10 worldwide PC monitor resolutions supported by DoClip's responsive layout engine.
pub const TOP_10_MONITOR_SPECS: &[MonitorSpec] = &[
    MonitorSpec {
        code: "1920x1080",
        label: "1920×1080 Full HD (16:9)",
        width: 1920,
        height: 1080,
        tier: DisplayTier::FullHd,
    },
    MonitorSpec {
        code: "1536x864",
        label: "1536×864 HiDPI 125% (16:9)",
        width: 1536,
        height: 864,
        tier: DisplayTier::Standard,
    },
    MonitorSpec {
        code: "1366x768",
        label: "1366×768 WXGA (16:9)",
        width: 1366,
        height: 768,
        tier: DisplayTier::Compact,
    },
    MonitorSpec {
        code: "2560x1440",
        label: "2560×1440 QHD (16:9)",
        width: 2560,
        height: 1440,
        tier: DisplayTier::Qhd,
    },
    MonitorSpec {
        code: "1280x720",
        label: "1280×720 HD (16:9)",
        width: 1280,
        height: 720,
        tier: DisplayTier::Compact,
    },
    MonitorSpec {
        code: "1440x900",
        label: "1440×900 WXGA+ (16:10)",
        width: 1440,
        height: 900,
        tier: DisplayTier::Standard,
    },
    MonitorSpec {
        code: "1600x900",
        label: "1600×900 HD+ (16:9)",
        width: 1600,
        height: 900,
        tier: DisplayTier::Standard,
    },
    MonitorSpec {
        code: "2560x1600",
        label: "2560×1600 WQXGA (16:10)",
        width: 2560,
        height: 1600,
        tier: DisplayTier::Qhd,
    },
    MonitorSpec {
        code: "3840x2160",
        label: "3840×2160 4K UHD (16:9)",
        width: 3840,
        height: 2160,
        tier: DisplayTier::UltraWide4k,
    },
    MonitorSpec {
        code: "3440x1440",
        label: "3440×1440 UWQHD (21:9)",
        width: 3440,
        height: 1440,
        tier: DisplayTier::UltraWide4k,
    },
];

/// Screens at least 2.3 times wider than tall (21:9 and beyond) get the ultrawide layout.
#[must_use]
pub const fn is_ultrawide(width: u32, height: u32) -> bool {
    height > 0 && width as u64 * 10 >= height as u64 * 23
}

/// Narrowest window that still fits the ultrawide sidebar, type scale and three columns.
pub const ULTRAWIDE_MIN_WIDTH: u32 = 1600;

/// The panels of the screens that still have fixed widths grow by this on ultrawide monitors.
const ULTRAWIDE_PANEL_SCALE: f32 = 1.2;

/// The monitors `design/v2` was drawn for, with the logical pixels one design unit takes on each.
const DESIGN_SCREENS: [(u32, u32, f32); 13] = [
    (1920, 1080, 0.92),
    (1536, 864, 0.85),
    (1366, 768, 0.82),
    (1280, 720, 0.8),
    (1280, 1200, 0.82),
    (2560, 1600, 1.1),
    (2560, 1440, 1.08),
    (2560, 1080, 1.0),
    (1440, 900, 0.85),
    (1280, 800, 0.8),
    (1600, 900, 0.87),
    (3440, 1440, 1.12),
    (3840, 2160, 1.6),
];
/// `(width, scale)` of the 16:9 monitors above, for the widths between them.
const SCALE_BY_WIDTH: [(u32, f32); 6] = [
    (1280, 0.8),
    (1366, 0.82),
    (1536, 0.85),
    (1600, 0.87),
    (1920, 0.92),
    (2560, 1.08),
];
/// Body text of the design, in design units.
const DESIGN_BODY: f32 = 17.0;
/// Narrowest clip list, in design units, before the panels around it give up width.
const MIN_LIST: f32 = 560.0;
const MIN_ASIDE: f32 = 300.0;
const MIN_PLAYLISTS: f32 = 200.0;
const COLLAPSED_SIDE: f32 = 72.0;
/// Windows narrower than this, in design units, get the collapsed sidebar.
const AUTO_COLLAPSE_BELOW: f32 = 1100.0;
/// A window smaller than this, in design units, gets smaller sizes than its monitor asks for.
const MIN_VIEW_WIDTH: f32 = 1500.0;
const MIN_VIEW_HEIGHT: f32 = 700.0;
/// The smallest scale of the design, used on a 1280 px screen.
const MIN_SCALE: f32 = 0.8;

/// Logical pixels per design unit on a monitor, given its size in logical pixels.
#[must_use]
pub fn design_scale(screen_width: u32, screen_height: u32) -> f32 {
    if let Some(&(_, _, scale)) = DESIGN_SCREENS
        .iter()
        .find(|(w, h, _)| (*w, *h) == (screen_width, screen_height))
    {
        return scale;
    }
    if screen_width > 2560 {
        return if screen_height > 1600 { 1.6 } else { 1.12 };
    }
    let (first_width, first_scale) = SCALE_BY_WIDTH[0];
    if screen_width <= first_width {
        return first_scale;
    }
    for pair in SCALE_BY_WIDTH.windows(2) {
        let [(from, low), (to, high)] = [pair[0], pair[1]];
        if screen_width <= to {
            let part = (screen_width - from) as f32 / (to - from) as f32;
            return low + (high - low) * part;
        }
    }
    1.08
}

/// The widths of a window in design units, as `View` of `design/v2/desktop.py` computes them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewLayout {
    /// Logical pixels per design unit, the interface zoom included.
    pub unit: f32,
    pub width: f32,
    pub height: f32,
    /// Sidebar.
    pub side: f32,
    /// Chosen by the user, or forced by a window too narrow for the labels.
    pub side_collapsed: bool,
    /// Space around and between the panels.
    pub pad: f32,
    /// Column of playlists and categories.
    pub playlists: f32,
    /// Panel on the right.
    pub aside: f32,
    /// What is left for the clip list between those two.
    pub list: f32,
}

/// Computed responsive layout dimensions and typography scale for a detected monitor / viewport.
/// Sidebar width is ~20% narrower than earlier releases across every tier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisplayProfile {
    pub width: u32,
    pub height: u32,
    pub tier: DisplayTier,
    pub ultrawide: bool,
    /// Logical pixels per unit of `design/v2` on this monitor, at 100% zoom.
    pub scale: f32,
    /// Body text of the design, the root size of the interface.
    pub base_font_px: f32,
    pub mono_font_px: f32,
    pub sidebar_w: f32,
    pub sidebar_min_w: f32,
    pub library_rail_w: f32,
    pub library_preview_w: f32,
    /// Preview + inspector panel on the Home screen.
    pub home_preview_w: f32,
    pub side_panel_w: f32,
    pub video_stage_h: f32,
    pub audio_stage_h: f32,
    pub page_pad_px: f32,
    pub content_max_w: f32,
}

impl DisplayProfile {
    /// Computes harmonic layout tokens and typography scale for the given screen/viewport size.
    #[must_use]
    pub fn for_resolution(width: u32, height: u32) -> Self {
        Self::for_window(width, height, width, height)
    }

    /// Layout for a window on a given monitor. Sizes follow the monitor, not the window, so a
    /// window that does not span an ultrawide screen keeps its text and three columns.
    #[must_use]
    pub fn for_window(width: u32, height: u32, screen_width: u32, screen_height: u32) -> Self {
        let mut profile = Self::tiered(width, height);
        if is_ultrawide(screen_width, screen_height) && profile.width >= ULTRAWIDE_MIN_WIDTH {
            profile = profile.widened();
        }
        let fitting = (profile.width as f32 / MIN_VIEW_WIDTH)
            .min(profile.height as f32 / MIN_VIEW_HEIGHT)
            .max(MIN_SCALE);
        profile.sized(design_scale(screen_width, screen_height).min(fitting))
    }

    fn sized(self, scale: f32) -> Self {
        let mut profile = Self {
            scale,
            base_font_px: DESIGN_BODY * scale,
            mono_font_px: 15.0 * scale,
            ..self
        };
        let view = profile.view(100, false);
        profile.sidebar_w = view.side * scale;
        profile.sidebar_min_w = COLLAPSED_SIDE * scale;
        profile.page_pad_px = view.pad * scale;
        profile
    }

    /// The widths of this window at the chosen zoom.
    #[must_use]
    pub fn view(self, zoom_pct: u16, side_collapsed: bool) -> ViewLayout {
        let unit = self.scale * f32::from(normalize_zoom_pct(zoom_pct)) / 100.0;
        let width = self.width as f32 / unit;
        let height = self.height as f32 / unit;
        let narrow = width < 1700.0;
        let side_collapsed = side_collapsed || width < AUTO_COLLAPSE_BELOW;
        let side = match (side_collapsed, narrow) {
            (true, _) => COLLAPSED_SIDE,
            (false, true) => 212.0,
            (false, false) => 236.0,
        };
        let pad = if narrow { 16.0 } else { 20.0 };
        let mut playlists: f32 = if narrow {
            244.0
        } else if width < 2400.0 {
            290.0
        } else {
            320.0
        };
        let mut aside = ((width - side) * 0.29).clamp(400.0, 780.0).round();
        let room = width - side - pad * 4.0;
        // A small window with a large zoom: the panels shrink before the clip names do.
        aside -= (MIN_LIST - (room - playlists - aside)).clamp(0.0, aside - MIN_ASIDE);
        playlists -= (MIN_LIST - (room - playlists - aside)).clamp(0.0, playlists - MIN_PLAYLISTS);
        ViewLayout {
            unit,
            width,
            height,
            side,
            side_collapsed,
            pad,
            playlists,
            aside,
            list: (room - playlists - aside).max(0.0),
        }
    }

    fn widened(self) -> Self {
        let scaled = |value: f32| value * ULTRAWIDE_PANEL_SCALE;
        Self {
            ultrawide: true,
            library_rail_w: scaled(self.library_rail_w),
            library_preview_w: scaled(self.library_preview_w),
            home_preview_w: scaled(self.home_preview_w),
            side_panel_w: scaled(self.side_panel_w),
            video_stage_h: scaled(self.video_stage_h),
            audio_stage_h: scaled(self.audio_stage_h),
            content_max_w: scaled(self.content_max_w),
            ..self
        }
    }

    fn tiered(width: u32, height: u32) -> Self {
        let w = width.max(800);
        let h = height.max(600);
        let tier = DisplayTier::from_width(w);
        let short_height = h <= 780;

        match tier {
            DisplayTier::Compact => {
                let extra_compact = w <= 1366 || h <= 730;
                Self {
                    width: w,
                    height: h,
                    tier,
                    ultrawide: false,
                    scale: 1.0,
                    base_font_px: if extra_compact { 13.0 } else { 13.5 },
                    mono_font_px: if extra_compact { 11.0 } else { 11.5 },
                    sidebar_w: if extra_compact { 162.0 } else { 168.0 },
                    sidebar_min_w: 52.0,
                    library_rail_w: if extra_compact { 184.0 } else { 196.0 },
                    library_preview_w: if extra_compact { 348.0 } else { 376.0 },
                    home_preview_w: if extra_compact { 378.0 } else { 405.0 },
                    side_panel_w: if extra_compact { 312.0 } else { 332.0 },
                    video_stage_h: if extra_compact { 196.0 } else { 216.0 },
                    audio_stage_h: if extra_compact { 136.0 } else { 150.0 },
                    page_pad_px: 12.0,
                    content_max_w: 980.0,
                }
            }
            DisplayTier::Standard => Self {
                width: w,
                height: h,
                tier,
                ultrawide: false,
                scale: 1.0,
                base_font_px: 14.5,
                mono_font_px: 12.0,
                sidebar_w: 182.0,
                sidebar_min_w: 56.0,
                library_rail_w: 208.0,
                library_preview_w: 445.0,
                home_preview_w: 485.0,
                side_panel_w: 380.0,
                video_stage_h: if short_height { 240.0 } else { 270.0 },
                audio_stage_h: if short_height { 160.0 } else { 178.0 },
                page_pad_px: 16.0,
                content_max_w: 960.0,
            },
            DisplayTier::FullHd => Self {
                width: w,
                height: h,
                tier,
                ultrawide: false,
                scale: 1.0,
                base_font_px: 15.5,
                mono_font_px: 12.5,
                sidebar_w: 190.0,
                sidebar_min_w: 58.0,
                library_rail_w: 228.0,
                library_preview_w: 510.0,
                home_preview_w: 555.0,
                side_panel_w: 430.0,
                video_stage_h: 310.0,
                audio_stage_h: 196.0,
                page_pad_px: 20.0,
                content_max_w: 1040.0,
            },
            DisplayTier::Qhd => Self {
                width: w,
                height: h,
                tier,
                ultrawide: false,
                scale: 1.0,
                base_font_px: 16.5,
                mono_font_px: 13.5,
                sidebar_w: 204.0,
                sidebar_min_w: 62.0,
                library_rail_w: 252.0,
                library_preview_w: 590.0,
                home_preview_w: 620.0,
                side_panel_w: 480.0,
                video_stage_h: 345.0,
                audio_stage_h: 215.0,
                page_pad_px: 24.0,
                content_max_w: 1120.0,
            },
            DisplayTier::UltraWide4k => Self {
                width: w,
                height: h,
                tier,
                ultrawide: false,
                scale: 1.0,
                base_font_px: 17.5,
                mono_font_px: 14.5,
                sidebar_w: 216.0,
                sidebar_min_w: 66.0,
                library_rail_w: 272.0,
                library_preview_w: 660.0,
                home_preview_w: 700.0,
                side_panel_w: 540.0,
                video_stage_h: 380.0,
                audio_stage_h: 230.0,
                page_pad_px: 24.0,
                content_max_w: 1220.0,
            },
        }
    }

    /// Computes an ideal centered initial window size (client area) that fits inside the detected
    /// taskbar-excluded work area with room for the native OS titlebar and window borders.
    #[must_use]
    pub fn initial_window_size(work_w: u32, work_h: u32) -> (f32, f32) {
        let max_w = work_w.saturating_sub(28).max(960);
        let max_h = work_h.saturating_sub(52).max(580);
        let target_w = ((work_w as f32) * 0.96).round() as u32;
        let target_h = ((work_h as f32) * 0.93).round() as u32;
        let w = target_w.min(max_w).clamp(MIN_WINDOW_WIDTH as u32, 1920);
        let h = target_h.min(max_h).clamp(580, 1100);
        (w as f32, h as f32)
    }

    /// Sidebar width follows the UI zoom, as its labels and icons do.
    #[must_use]
    pub fn sidebar_width(self, collapsed: bool, zoom_pct: u16) -> f32 {
        let view = self.view(zoom_pct, collapsed);
        view.side * view.unit
    }

    #[must_use]
    pub fn is_compact(self) -> bool {
        self.tier == DisplayTier::Compact
    }
}

impl Default for DisplayProfile {
    fn default() -> Self {
        Self::for_resolution(1366, 768)
    }
}

/// Supported YouTube-style video playback speeds (up to 2x).
pub const PLAYBACK_SPEEDS: &[f32] = &[0.5, 1.0, 1.25, 1.5, 2.0];

/// Normalizes UI zoom percentage to supported stops (80%, 100%, 120%).
#[must_use]
pub const fn normalize_zoom_pct(pct: u16) -> u16 {
    if pct <= 90 {
        80
    } else if pct >= 110 {
        120
    } else {
        100
    }
}

/// Allowed Auto-logout inactivity timeouts in minutes (`0` = Never, `30` = default).
pub const AUTO_LOGOUT_OPTIONS: &[u32] = &[0, 5, 15, 30, 60];

/// Default Auto-logout inactivity timeout (30 minutes).
pub const DEFAULT_AUTO_LOGOUT_MINS: u32 = 30;

/// Normalizes an auto-logout timeout to one of the supported options (`0, 5, 15, 30, 60`).
#[must_use]
pub const fn normalize_auto_logout_mins(mins: u32) -> u32 {
    match mins {
        0 => 0,
        1..=5 => 5,
        6..=15 => 15,
        16..=30 => 30,
        _ => 60,
    }
}

const fn default_auto_logout_mins() -> u32 {
    DEFAULT_AUTO_LOGOUT_MINS
}

/// Player volume used until the user picks one.
pub const DEFAULT_VOLUME_PCT: u8 = 85;

/// Clamps a player volume to `0..=100`.
#[must_use]
pub const fn normalize_volume_pct(pct: u8) -> u8 {
    if pct > 100 { 100 } else { pct }
}

const fn default_volume_pct() -> u8 {
    DEFAULT_VOLUME_PCT
}

/// Newly registered user session alongside its 5 one-time backup recovery codes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatedAccount {
    pub session: AuthSession,
    pub backup_codes: Vec<String>,
}

/// Accent painted on the player controls, Library highlights, badges and chips.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccentColor {
    #[default]
    Green,
    Blue,
    Red,
    Orange,
    /// White on the dark theme, black on the light theme.
    Mono,
    Purple,
}

/// `0xRRGGBB` colors of one accent in one theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentTone {
    pub accent: u32,
    /// Text and icons drawn on top of `accent`.
    pub foreground: u32,
    /// Background of selected rows and badges.
    pub soft: u32,
    /// Border of highlighted cards.
    pub outline: u32,
}

/// Both theme variants of an accent as CSS hex colors, for the web and Android pickers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccentSwatch {
    pub code: &'static str,
    pub dark: String,
    pub dark_foreground: String,
    /// Background of a selection.
    pub dark_soft: String,
    pub light: String,
    pub light_foreground: String,
    pub light_soft: String,
}

impl AccentColor {
    pub const ALL: [Self; 6] = [
        Self::Green,
        Self::Blue,
        Self::Red,
        Self::Orange,
        Self::Mono,
        Self::Purple,
    ];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Mono => "mono",
            Self::Purple => "purple",
        }
    }

    /// i18n key of the accent name.
    #[must_use]
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Green => "accent.green",
            Self::Blue => "accent.blue",
            Self::Red => "accent.red",
            Self::Orange => "accent.orange",
            Self::Mono => "accent.mono",
            Self::Purple => "accent.purple",
        }
    }

    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let code = raw.trim();
        Self::ALL
            .into_iter()
            .find(|accent| accent.code().eq_ignore_ascii_case(code))
    }

    /// Colors for the dark theme (also used over black video) or the light theme.
    #[must_use]
    pub const fn tone(self, dark: bool) -> AccentTone {
        const BLACK: u32 = 0x000000;
        const WHITE: u32 = 0xffffff;
        let (accent, foreground) = if dark {
            let accent = match self {
                Self::Green => 0x1db954,
                Self::Blue => 0x3b82f6,
                Self::Red => 0xef4444,
                Self::Orange => 0xf97316,
                Self::Mono => WHITE,
                Self::Purple => 0x9b72f7,
            };
            (accent, BLACK)
        } else {
            let accent = match self {
                Self::Green => 0x15803d,
                Self::Blue => 0x1d4ed8,
                Self::Red => 0xb91c1c,
                Self::Orange => 0xc2410c,
                Self::Mono => BLACK,
                Self::Purple => 0x7e22ce,
            };
            (accent, WHITE)
        };
        let (canvas, soft_pct, outline_pct) = if dark {
            (0x0a0a0a, 16, 32)
        } else {
            (WHITE, 7, 30)
        };
        AccentTone {
            accent,
            foreground,
            soft: mix_rgb(accent, canvas, soft_pct),
            outline: mix_rgb(accent, canvas, outline_pct),
        }
    }

    #[must_use]
    pub fn swatch(self) -> AccentSwatch {
        let dark = self.tone(true);
        let light = self.tone(false);
        AccentSwatch {
            code: self.code(),
            dark: hex_color(dark.accent),
            dark_foreground: hex_color(dark.foreground),
            dark_soft: hex_color(dark.soft),
            light: hex_color(light.accent),
            light_foreground: hex_color(light.foreground),
            light_soft: hex_color(light.soft),
        }
    }
}

/// Formats `0xRRGGBB` as a CSS `#rrggbb` color.
#[must_use]
pub fn hex_color(rgb: u32) -> String {
    format!("#{rgb:06x}")
}

const fn mix_rgb(top: u32, base: u32, top_pct: u32) -> u32 {
    let mut mixed = 0;
    let mut shift = 0;
    while shift <= 16 {
        let over = (top >> shift) & 0xff;
        let under = (base >> shift) & 0xff;
        mixed |= ((over * top_pct + under * (100 - top_pct) + 50) / 100) << shift;
        shift += 8;
    }
    mixed
}

const fn default_error_reports() -> bool {
    true
}

/// Persisted UI and tooling preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppPrefs {
    pub theme: String,
    pub lang: String,
    pub side_min: bool,
    pub zoom_pct: u16,
    pub fullscreen: bool,
    pub auto_upgrade: bool,
    #[serde(default = "default_auto_logout_mins")]
    pub auto_logout_mins: u32,
    #[serde(default = "default_volume_pct")]
    pub volume_pct: u8,
    #[serde(default)]
    pub accent: AccentColor,
    #[serde(default)]
    pub setup_completed: bool,
    /// Whether the players start the same video or audio again when it ends.
    #[serde(default)]
    pub repeat: bool,
    /// Automatic error reports (see `shared/telemetry.rs`). The GitHub token is not a preference.
    #[serde(default = "default_error_reports")]
    pub error_reports: bool,
    pub yt_dlp_path: String,
    pub ffmpeg_path: String,
    pub ffprobe_path: String,
    #[serde(default)]
    pub yt_dlp_cookies_browser: String,
    #[serde(default)]
    pub yt_dlp_cookies_file: String,
    pub default_vault_root: String,
    pub server_url: String,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            lang: "en".into(),
            side_min: false,
            zoom_pct: 100,
            fullscreen: false,
            auto_upgrade: true,
            auto_logout_mins: DEFAULT_AUTO_LOGOUT_MINS,
            volume_pct: DEFAULT_VOLUME_PCT,
            accent: AccentColor::Green,
            setup_completed: false,
            repeat: false,
            error_reports: true,
            yt_dlp_path: String::new(),
            ffmpeg_path: String::new(),
            ffprobe_path: String::new(),
            yt_dlp_cookies_browser: String::new(),
            yt_dlp_cookies_file: String::new(),
            default_vault_root: String::new(),
            server_url: String::new(),
        }
    }
}

/// Recorded user/agent activity entry shown in the History tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub action: String,
    pub entity_type: String,
    pub title: String,
    pub details: String,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub asset_id: Option<i64>,
    #[serde(default)]
    pub vault_id: Option<i64>,
    #[serde(default)]
    pub file_path: String,
    #[serde(default)]
    pub asset_exists: bool,
    pub created_at: String,
}

/// Complete read snapshot of the DoClip database.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VaultSnapshot {
    pub categories: Vec<Category>,
    pub vaults: Vec<VaultFolder>,
    pub assets: Vec<MediaAsset>,
    pub total_size_bytes: u64,
}

/// Validated video trim window (`start_secs` .. `end_secs`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TrimRange {
    pub start_secs: f64,
    pub end_secs: f64,
}

impl TrimRange {
    /// Validates a trim window against the source video duration and the 2-hour ceiling.
    ///
    /// # Errors
    /// Returns a Portuguese error when start/end are invalid, inverted, or exceed the source length.
    pub fn try_new(
        start_secs: f64,
        end_secs: f64,
        source_duration_secs: f64,
    ) -> Result<Self, String> {
        validate_duration(source_duration_secs)?;
        if !start_secs.is_finite() || start_secs < 0.0 {
            return Err("Tempo inicial inválido (deve ser >= 0).".into());
        }
        if !end_secs.is_finite() || end_secs <= start_secs {
            return Err("O tempo final deve ser maior que o tempo inicial.".into());
        }
        // `MM:SS` fields round to the nearest second, so the default end can overshoot by 0.5s.
        if end_secs > source_duration_secs + 0.5 {
            return Err(format!(
                "O tempo final ({}) ultrapassa a duração do vídeo ({}).",
                format_duration(end_secs),
                format_duration(source_duration_secs)
            ));
        }
        let clamped_end = end_secs.min(source_duration_secs);
        if clamped_end - start_secs < 0.2 {
            return Err("O recorte precisa ter pelo menos 0,2 segundos.".into());
        }
        Ok(Self {
            start_secs,
            end_secs: clamped_end,
        })
    }

    #[must_use]
    pub fn duration_secs(self) -> f64 {
        (self.end_secs - self.start_secs).max(0.0)
    }
}

/// Validated pixel crop rectangle (`x`, `y`, `width`, `height`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CropRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl CropRect {
    /// Validates crop dimensions against optional source video dimensions.
    ///
    /// # Errors
    /// Returns a Portuguese error if width/height are too small or exceed the video frame.
    pub fn try_new(
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        source_width: Option<u32>,
        source_height: Option<u32>,
    ) -> Result<Self, String> {
        if width < 16 || height < 16 {
            return Err("Largura e altura do crop devem ser de pelo menos 16 pixels.".into());
        }
        if let Some(sw) = source_width
            && sw > 0
            && x.saturating_add(width) > sw
        {
            return Err(format!(
                "Crop horizontal (x={x} + largura={width}) excede a largura do vídeo ({sw}px)."
            ));
        }
        if let Some(sh) = source_height
            && sh > 0
            && y.saturating_add(height) > sh
        {
            return Err(format!(
                "Crop vertical (y={y} + altura={height}) excede a altura do vídeo ({sh}px)."
            ));
        }
        // Ensure even dimensions for H.264 / yuv420p compatibility.
        let even_w = if width.is_multiple_of(2) {
            width
        } else {
            width - 1
        };
        let even_h = if height.is_multiple_of(2) {
            height
        } else {
            height - 1
        };
        Ok(Self {
            x,
            y,
            width: even_w.max(16),
            height: even_h.max(16),
        })
    }

    /// Formats the rectangle as an FFmpeg `crop=w:h:x:y` filter expression.
    #[must_use]
    pub fn ffmpeg_filter(self) -> String {
        format!("crop={}:{}:{}:{}", self.width, self.height, self.x, self.y)
    }
}

/// One planned 60-second output segment for Instagram Reels splitting.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SplitSegment {
    pub index: usize,
    pub start_secs: f64,
    pub end_secs: f64,
    pub duration_secs: f64,
}

/// Enforces the 3-hour (10800-second) maximum duration policy across DoClip.
///
/// # Errors
/// Returns a Portuguese error message when duration is non-positive or greater than 3 hours.
pub fn validate_duration(duration_secs: f64) -> Result<(), String> {
    if !duration_secs.is_finite() || duration_secs <= 0.0 {
        return Err("Não foi possível identificar uma duração válida para este vídeo.".into());
    }
    if duration_secs > MAX_DURATION_SECS {
        return Err(format!(
            "Vídeo com {} excede o limite máximo de 3 horas (03:00:00) aceito pelo DoClip.",
            format_duration(duration_secs)
        ));
    }
    Ok(())
}

/// File/title stem of one 60s part, padded to the width of the last part so names sort in order.
#[must_use]
pub fn split_part_stem(base: &str, index: usize, total: usize) -> String {
    let width = total.to_string().len().max(2);
    format!("{base}_parte{index:0width$}")
}

/// Plans automatic 60-second segments for videos longer than 1 minute and up to 3 hours.
///
/// Example: a 2m25s (145s) video produces 3 segments:
/// - Part 1: 0s..60s (60s)
/// - Part 2: 60s..120s (60s)
/// - Part 3: 120s..145s (25s)
///
/// # Errors
/// Returns a Portuguese error when the video is <= 60s or > 10800s.
pub fn plan_60s_splits(total_duration_secs: f64) -> Result<Vec<SplitSegment>, String> {
    validate_duration(total_duration_secs)?;
    if total_duration_secs <= SPLIT_CHUNK_SECS {
        return Err(format!(
            "Este vídeo tem {} (até 1 minuto). Envie um vídeo com mais de 1 minuto para cortar em partes de 60 segundos.",
            format_duration(total_duration_secs)
        ));
    }

    let mut segments = Vec::new();
    let mut cursor = 0.0;
    let mut index = 1usize;

    while cursor < total_duration_secs - 0.05 {
        let end = (cursor + SPLIT_CHUNK_SECS).min(total_duration_secs);
        let dur = end - cursor;
        if dur >= 0.25 {
            segments.push(SplitSegment {
                index,
                start_secs: cursor,
                end_secs: end,
                duration_secs: dur,
            });
            index += 1;
        }
        cursor = end;
    }

    Ok(segments)
}

/// Parses a timestamp string (`"90"`, `"1:30"`, `"01:30.5"`, or `"00:01:30"`) into seconds.
///
/// # Errors
/// Returns a Portuguese error if the timestamp format cannot be parsed.
pub fn parse_timestamp(raw: &str) -> Result<f64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Informe um tempo válido (ex.: 00:15 ou 15).".into());
    }

    let parts: Vec<&str> = trimmed.split(':').collect();
    let seconds = match parts.as_slice() {
        [sec] => sec
            .replace(',', ".")
            .parse::<f64>()
            .map_err(|_| format!("Tempo inválido: '{trimmed}'"))?,
        [min, sec] => {
            let m = min
                .parse::<f64>()
                .map_err(|_| format!("Minutos inválidos em '{trimmed}'"))?;
            let s = sec
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| format!("Segundos inválidos em '{trimmed}'"))?;
            if m < 0.0 || s < 0.0 || s >= 60.0 {
                return Err(format!("Tempo fora do intervalo em '{trimmed}'"));
            }
            m * 60.0 + s
        }
        [hour, min, sec] => {
            let h = hour
                .parse::<f64>()
                .map_err(|_| format!("Horas inválidas em '{trimmed}'"))?;
            let m = min
                .parse::<f64>()
                .map_err(|_| format!("Minutos inválidos em '{trimmed}'"))?;
            let s = sec
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| format!("Segundos inválidos em '{trimmed}'"))?;
            if h < 0.0 || m < 0.0 || m >= 60.0 || s < 0.0 || s >= 60.0 {
                return Err(format!("Tempo fora do intervalo em '{trimmed}'"));
            }
            h * 3600.0 + m * 60.0 + s
        }
        _ => {
            return Err(format!(
                "Formato de tempo inválido: '{trimmed}'. Use MM:SS ou segundos."
            ));
        }
    };

    if !seconds.is_finite() || seconds < 0.0 {
        return Err(format!("Tempo inválido: '{trimmed}'"));
    }
    Ok(seconds)
}

/// Formats a byte count into human-readable disk usage (e.g. `12.4 MB`).
#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;

    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Formats seconds as `MM:SS` (or `HH:MM:SS` when >= 1 hour).
#[must_use]
pub fn format_duration(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "00:00".into();
    }
    let total = secs.round() as u64;
    let hours = total / 3600;
    let mins = (total % 3600) / 60;
    let rem = total % 60;
    if hours > 0 {
        format!("{hours:02}:{mins:02}:{rem:02}")
    } else {
        format!("{mins:02}:{rem:02}")
    }
}

/// Produces a filesystem-safe filename stem (strips Windows/POSIX forbidden chars and extensions).
#[must_use]
pub fn sanitize_filename(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    let without_ext = trimmed
        .strip_suffix(".mp4")
        .or_else(|| trimmed.strip_suffix(".MP4"))
        .or_else(|| trimmed.strip_suffix(".mp3"))
        .or_else(|| trimmed.strip_suffix(".MP3"))
        .unwrap_or(trimmed);

    let mut clean = String::with_capacity(without_ext.len());
    let mut prev_sep = false;

    for ch in without_ext.chars() {
        let forbidden = matches!(
            ch,
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0'..='\x1f'
        );
        if forbidden || ch.is_whitespace() {
            if !prev_sep && !clean.is_empty() {
                clean.push('_');
                prev_sep = true;
            }
        } else {
            clean.push(ch);
            prev_sep = false;
        }
        if clean.chars().count() >= MAX_ASSET_NAME_LEN {
            break;
        }
    }

    let final_name = clean.trim_matches(['_', '.', ' ']).to_string();
    if final_name.is_empty() {
        fallback.to_string()
    } else {
        final_name
    }
}

/// Recursively calculates real disk usage in bytes for a vault directory.
#[must_use]
pub fn compute_directory_size(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                total = total.saturating_add(meta.len());
            } else if meta.is_dir() {
                total = total.saturating_add(compute_directory_size(&p));
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_platform_urls() {
        assert!(
            MediaPlatform::YouTube
                .validate_url("https://www.youtube.com/shorts/abc123")
                .is_ok()
        );
        assert!(
            MediaPlatform::YouTube
                .validate_url("https://youtu.be/abc123")
                .is_ok()
        );
        assert!(
            MediaPlatform::YouTube
                .validate_url("https://tiktok.com/@a/video/1")
                .is_err()
        );

        assert!(
            MediaPlatform::X
                .validate_url("https://x.com/user/status/123")
                .is_ok()
        );
        assert!(
            MediaPlatform::X
                .validate_url("https://twitter.com/user/status/123")
                .is_ok()
        );

        assert!(
            MediaPlatform::Reddit
                .validate_url("https://www.reddit.com/r/memes/comments/1/x")
                .is_ok()
        );
        assert!(
            MediaPlatform::Reddit
                .validate_url("https://v.redd.it/xyz")
                .is_ok()
        );

        assert!(
            MediaPlatform::Instagram
                .validate_url("https://www.instagram.com/reel/ABC/")
                .is_ok()
        );
        assert!(
            MediaPlatform::TikTok
                .validate_url("https://www.tiktok.com/@user/video/99")
                .is_ok()
        );
        assert!(
            MediaPlatform::TikTok
                .validate_url("https://vm.tiktok.com/ZM8/")
                .is_ok()
        );
        for not_a_site in [
            MediaPlatform::Local,
            MediaPlatform::Edited,
            MediaPlatform::Split60,
        ] {
            assert!(
                not_a_site
                    .validate_url("https://www.youtube.com/watch?v=abc123")
                    .is_err()
            );
        }
    }

    #[test]
    fn enforces_three_hour_limit_and_60s_split_math() {
        assert!(validate_duration(10_800.0).is_ok());
        assert!(validate_duration(10_800.1).is_err());
        assert!(validate_duration(0.0).is_err());

        // Example from TODO.md: 2m25s = 145s -> 3 videos (60s, 60s, 25s)
        let parts = plan_60s_splits(145.0).expect("2m25s should split into 3 parts");
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0].start_secs, 0.0);
        assert_eq!(parts[0].end_secs, 60.0);
        assert_eq!(parts[0].duration_secs, 60.0);
        assert_eq!(parts[1].start_secs, 60.0);
        assert_eq!(parts[1].end_secs, 120.0);
        assert_eq!(parts[1].duration_secs, 60.0);
        assert_eq!(parts[2].start_secs, 120.0);
        assert_eq!(parts[2].end_secs, 145.0);
        assert_eq!(parts[2].duration_secs, 25.0);

        // <= 60s is rejected for 60s split
        assert!(plan_60s_splits(59.0).is_err());
        assert!(plan_60s_splits(60.0).is_err());
        // > 3 hours is rejected
        assert!(plan_60s_splits(10_801.0).is_err());

        let max = plan_60s_splits(10_800.0).expect("3h splits into 180 parts");
        assert_eq!(max.len(), 180);
        assert_eq!(max[179].end_secs, 10_800.0);
    }

    #[test]
    fn estimates_video_quality_and_audio_format_sizes() {
        let qualities = vec![
            VideoQualityOption {
                height: 1080,
                label: "1080p".into(),
                estimated_bytes: Some(50_000_000),
            },
            VideoQualityOption {
                height: 720,
                label: "720p".into(),
                estimated_bytes: None,
            },
        ];
        // Probed video quality uses exact/probed bytes
        assert_eq!(
            estimate_download_size_bytes(120.0, &qualities, DownloadFormat::Mp4, Some(1080), 1080),
            Some(50_000_000)
        );
        // Unprobed video quality falls back to calibrated resolution bitrate
        let est_720 =
            estimate_download_size_bytes(120.0, &qualities, DownloadFormat::Mp4, Some(720), 1080)
                .expect("720p fallback size");
        assert_eq!(est_720, 37_500_000);
        // Audio estimates grow monotonically from OPUS -> MP3 -> FLAC -> WAV
        let opus = estimate_audio_size_bytes(180.0, DownloadFormat::Opus).expect("opus");
        let mp3 = estimate_audio_size_bytes(180.0, DownloadFormat::Mp3).expect("mp3");
        let flac = estimate_audio_size_bytes(180.0, DownloadFormat::Flac).expect("flac");
        let wav = estimate_audio_size_bytes(180.0, DownloadFormat::Wav).expect("wav");
        assert!(opus < mp3 && mp3 < flac && flac < wav);
    }

    #[test]
    fn pads_split_part_names_to_the_width_of_the_last_part() {
        assert_eq!(split_part_stem("clip", 1, 3), "clip_parte01");
        assert_eq!(split_part_stem("clip", 99, 99), "clip_parte99");
        assert_eq!(split_part_stem("clip", 1, 120), "clip_parte001");
        assert_eq!(split_part_stem("clip", 120, 120), "clip_parte120");
    }

    #[test]
    fn parses_timestamps_and_validates_trim_and_crop() {
        assert_eq!(parse_timestamp("45").unwrap(), 45.0);
        assert_eq!(parse_timestamp("02:25").unwrap(), 145.0);
        assert_eq!(parse_timestamp("00:01:30").unwrap(), 90.0);
        assert!(parse_timestamp("01:75").is_err());

        let trim = TrimRange::try_new(10.0, 45.0, 120.0).expect("valid trim");
        assert_eq!(trim.duration_secs(), 35.0);
        assert!(TrimRange::try_new(50.0, 40.0, 120.0).is_err());
        let rounded_up = TrimRange::try_new(0.0, 11.0, 10.6).expect("rounded MM:SS end");
        assert_eq!(rounded_up.end_secs, 10.6);
        assert!(TrimRange::try_new(0.0, 12.0, 10.6).is_err());
        assert!(TrimRange::try_new(0.0, 10_800.0, 10_800.0).is_ok());
        assert!(TrimRange::try_new(0.0, 10_900.0, 10_900.0).is_err());

        let crop =
            CropRect::try_new(100, 0, 607, 1080, Some(1920), Some(1080)).expect("valid crop");
        assert_eq!(crop.width, 606); // evened for H.264
        assert_eq!(crop.ffmpeg_filter(), "crop=606:1080:100:0");
        assert!(CropRect::try_new(1500, 0, 600, 1080, Some(1920), Some(1080)).is_err());
    }

    #[test]
    fn formats_bytes_duration_and_sanitizes_filenames() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.00 MB");
        assert_eq!(format_duration(145.0), "02:25");
        assert_eq!(
            sanitize_filename("Meu Meme: Top!!?.mp4", "clip"),
            "Meu_Meme_Top!!"
        );
        assert_eq!(sanitize_filename("   ", "fallback_clip"), "fallback_clip");
        assert_eq!(
            sanitize_vault_folder_name("Não Acredito!").unwrap(),
            "nao_acredito"
        );
        assert_eq!(sanitize_vault_folder_name("Dançando").unwrap(), "dancando");
        assert_eq!(
            sanitize_vault_folder_name("  Memes  Top 2026 ").unwrap(),
            "memes_top_2026"
        );
        assert!(sanitize_vault_folder_name("!!!").is_err());
        assert_eq!(
            vault_media_subdir(Path::new("exports/games"), "mp4"),
            Path::new("exports/games/video")
        );
        assert_eq!(
            vault_media_subdir(Path::new("exports/games"), "mp3"),
            Path::new("exports/games/audio")
        );

        // Category normalization (UPPERCASE, letters + numbers only, no special chars)
        assert_eq!(
            sanitize_category_name("nao acredito 2").unwrap(),
            ("NAO ACREDITO 2".to_string(), "nao-acredito-2".to_string())
        );
        assert_eq!(sanitize_category_name("Engraçado").unwrap().0, "ENGRACADO");
        assert!(sanitize_category_name("memes@2026!").is_err());
        assert_eq!(
            vault_folder_to_category_name("nao_acredito"),
            "NAO ACREDITO"
        );
        assert_eq!(vault_folder_to_category_name("games"), "GAMES");
        assert_eq!(vault_folder_to_category_name("games/gta6"), "GAMES GTA6");
        assert_eq!(vault_depth("games"), 1);
        assert_eq!(vault_depth("games/gta6"), 2);
        assert!(DEFAULT_VAULTS.is_empty());
        assert!(DEFAULT_CATEGORIES.is_empty());

        // Asset name 4..=128 char validation
        assert!(validate_asset_name("abc").is_err());
        assert_eq!(validate_asset_name("meme_top.mp4").unwrap(), "meme_top");
        let long_name = "a".repeat(129);
        assert!(validate_asset_name(&long_name).is_err());
        let max_ok = "a".repeat(128);
        assert_eq!(validate_asset_name(&max_ok).unwrap().len(), 128);
    }

    fn synthetic_png_header(w: u32, h: u32) -> Vec<u8> {
        let mut buf = Vec::with_capacity(32);
        buf.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        buf.extend_from_slice(&13u32.to_be_bytes());
        buf.extend_from_slice(b"IHDR");
        buf.extend_from_slice(&w.to_be_bytes());
        buf.extend_from_slice(&h.to_be_bytes());
        buf.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
        buf
    }

    #[test]
    fn validates_playlist_cover_format_dimensions_ratio_and_size() {
        let ok_512 = synthetic_png_header(512, 512);
        let info = validate_playlist_cover_bytes(&ok_512).expect("512x512 PNG valid");
        assert_eq!(info.format, CoverImageFormat::Png);
        assert_eq!((info.width, info.height), (512, 512));

        // 4:3 near-square (1.33:1 <= 1.5:1) is accepted
        let ok_4_3 = synthetic_png_header(800, 600);
        assert!(validate_playlist_cover_bytes(&ok_4_3).is_ok());

        // Too small (< 256px) rejected
        assert!(validate_playlist_cover_bytes(&synthetic_png_header(128, 128)).is_err());
        // Too large (> 4096px) rejected
        assert!(validate_playlist_cover_bytes(&synthetic_png_header(5000, 5000)).is_err());
        // Ultra-wide banner (4:1 > 1.5:1) rejected
        assert!(validate_playlist_cover_bytes(&synthetic_png_header(1200, 300)).is_err());
        // Invalid magic bytes rejected
        assert!(
            validate_playlist_cover_bytes(b"<svg xmlns='http://www.w3.org/2000/svg'></svg>")
                .is_err()
        );
        // Oversized (> 5 MB) rejected
        let mut huge = synthetic_png_header(512, 512);
        huge.resize(PLAYLIST_COVER_MAX_BYTES + 1, 0);
        assert!(validate_playlist_cover_bytes(&huge).is_err());
    }

    #[test]
    fn parses_semver_and_detects_newer_github_latest_release() {
        assert_eq!(
            SemVer::parse("v0.12.0"),
            Some(SemVer {
                major: 0,
                minor: 12,
                patch: 0
            })
        );
        assert!(SemVer::parse("v0.13.0") > SemVer::parse("0.12.0"));
        assert!(SemVer::parse("v0.12.0") == SemVer::parse("0.12.0"));

        let body = r#"{
            "tag_name": "v0.13.0",
            "html_url": "https://github.com/AlexGalhardo/doclip/releases/tag/v0.13.0",
            "draft": false,
            "assets": [
                {
                    "name": "doclip-setup-0.13.0-windows-x64.exe",
                    "browser_download_url": "https://github.com/AlexGalhardo/doclip/releases/download/v0.13.0/doclip-setup-0.13.0-windows-x64.exe"
                },
                {
                    "name": "doclip-android-arm64.apk",
                    "browser_download_url": "https://github.com/AlexGalhardo/doclip/releases/download/v0.13.0/doclip-android-arm64.apk"
                }
            ]
        }"#;
        let newer = parse_github_latest_release(body, "0.12.0", &[".exe"])
            .expect("valid json")
            .expect("newer release detected");
        assert_eq!(newer.tag_name, "v0.13.0");
        assert_eq!(newer.version, "0.13.0");
        assert_eq!(newer.asset_name, "doclip-setup-0.13.0-windows-x64.exe");

        // Same or older version returns None
        assert!(
            parse_github_latest_release(body, "0.13.0", &[".exe"])
                .expect("valid json")
                .is_none()
        );
        assert!(
            parse_github_latest_release(body, "0.14.0", &[".exe"])
                .expect("valid json")
                .is_none()
        );
    }

    #[test]
    fn detects_supported_video_and_audio_upload_extensions() {
        assert_eq!(
            detect_upload_format(Path::new("clip.mp4")).unwrap(),
            DownloadFormat::Mp4
        );
        assert_eq!(
            detect_upload_format(Path::new("capture.MOV")).unwrap(),
            DownloadFormat::Mp4
        );
        assert_eq!(
            detect_upload_format(Path::new("stream.mkv")).unwrap(),
            DownloadFormat::Mp4
        );
        assert_eq!(
            detect_upload_format(Path::new("web.webm")).unwrap(),
            DownloadFormat::Mp4
        );
        assert_eq!(
            detect_upload_format(Path::new("track.mp3")).unwrap(),
            DownloadFormat::Mp3
        );
        assert_eq!(
            detect_upload_format(Path::new("voice.m4a")).unwrap(),
            DownloadFormat::Mp3
        );
        assert_eq!(
            detect_upload_format(Path::new("studio.wav")).unwrap(),
            DownloadFormat::Mp3
        );
        assert!(detect_upload_format(Path::new("malware.exe")).is_err());
    }

    fn contrast_ratio(a: u32, b: u32) -> f64 {
        let luminance = |rgb: u32| {
            let channel = |shift: u32| {
                let value = f64::from((rgb >> shift) & 0xff) / 255.0;
                if value <= 0.040_45 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn parses_accent_codes_and_rejects_unknown_ones() {
        for accent in AccentColor::ALL {
            assert_eq!(AccentColor::parse(accent.code()), Some(accent));
            assert_eq!(
                serde_json::to_value(accent).expect("serialize accent"),
                accent.code()
            );
        }
        assert_eq!(AccentColor::parse(" BLUE "), Some(AccentColor::Blue));
        assert_eq!(AccentColor::parse("pink"), None);
        assert_eq!(AccentColor::default(), AccentColor::Green);
        assert_eq!(hex_color(AccentColor::Green.tone(true).accent), "#1db954");
        assert_eq!(hex_color(AccentColor::Green.tone(false).accent), "#15803d");
    }

    #[test]
    fn every_accent_keeps_wcag_aa_contrast() {
        for accent in AccentColor::ALL {
            for dark in [true, false] {
                let tone = accent.tone(dark);
                for (what, color) in [("foreground", tone.foreground), ("soft", tone.soft)] {
                    let ratio = contrast_ratio(tone.accent, color);
                    assert!(
                        ratio >= 4.5,
                        "{} {what} dark={dark}: {ratio:.2}",
                        accent.code()
                    );
                }
            }
        }
    }

    #[test]
    fn detects_ultrawide_screens_by_aspect_ratio() {
        assert!(is_ultrawide(2560, 1080));
        assert!(is_ultrawide(2560, 1032));
        assert!(is_ultrawide(3440, 1440));
        assert!(!is_ultrawide(1920, 1080));
        assert!(!is_ultrawide(2560, 1440));
        assert!(!is_ultrawide(1366, 768));
        assert!(!is_ultrawide(1920, 0));
    }

    #[test]
    fn every_monitor_of_the_design_gets_its_scale() {
        for (width, height, scale) in DESIGN_SCREENS {
            assert_eq!(design_scale(width, height), scale, "{width}x{height}");
            let profile = DisplayProfile::for_resolution(width, height);
            assert_eq!(profile.base_font_px, 17.0 * scale);
        }
        // Between and beyond the listed screens.
        assert!((0.8..=0.82).contains(&design_scale(1300, 700)));
        assert!((0.92..=1.08).contains(&design_scale(2048, 1152)));
        assert_eq!(design_scale(1024, 600), 0.8);
        assert_eq!(design_scale(5120, 1440), 1.12);
        assert_eq!(design_scale(5120, 2880), 1.6);
    }

    #[test]
    fn widths_match_the_views_of_the_design() {
        let wide = DisplayProfile::for_resolution(2560, 1080).view(100, false);
        assert_eq!((wide.side, wide.pad, wide.playlists), (236.0, 20.0, 320.0));
        assert_eq!((wide.aside, wide.list), (674.0, 1250.0));

        let full_hd = DisplayProfile::for_resolution(1920, 1080).view(100, false);
        assert_eq!((full_hd.side, full_hd.playlists), (236.0, 290.0));
        assert_eq!(full_hd.aside, 537.0);

        let small = DisplayProfile::for_resolution(1366, 768).view(100, false);
        assert_eq!(
            (small.side, small.pad, small.playlists),
            (212.0, 16.0, 244.0)
        );
        assert_eq!(small.aside, 422.0);

        let collapsed = DisplayProfile::for_resolution(1366, 768).view(100, true);
        assert_eq!(collapsed.side, 72.0);
        assert!(collapsed.list > small.list);
    }

    #[test]
    fn the_columns_fit_any_window_and_zoom() {
        let screens = [(1366, 768), (1920, 1080), (2560, 1080), (3840, 2160)];
        let windows = [(1024, 600), (1366, 728), (1920, 1032)];
        for (screen_w, screen_h) in screens {
            for (width, height) in windows {
                let profile = DisplayProfile::for_window(width, height, screen_w, screen_h);
                for (zoom, collapsed) in [(80, false), (100, false), (120, false), (120, true)] {
                    let v = profile.view(zoom, collapsed);
                    let case = format!("{width}x{height} on {screen_w}x{screen_h} @{zoom}%: {v:?}");
                    let used = v.side + v.pad * 4.0 + v.playlists + v.list + v.aside;
                    assert!((used - v.width).abs() < 0.01, "{case}");
                    assert!(v.playlists >= 200.0 && v.aside >= 300.0, "{case}");
                    assert!(v.list >= 200.0, "{case}");
                }
            }
        }
    }

    #[test]
    fn a_window_too_small_for_its_monitor_gets_smaller_sizes() {
        let short = DisplayProfile::for_window(3840, 600, 3840, 2160);
        assert!((short.scale - 0.857).abs() < 0.001);

        let narrow = DisplayProfile::for_window(1200, 1000, 3840, 2160);
        assert!((narrow.scale - 1200.0 / 1500.0).abs() < 0.001);
        assert!(!narrow.view(100, false).side_collapsed);
        // At the smallest window and the largest zoom the labels of the sidebar no longer fit.
        let smallest = DisplayProfile::for_window(1024, 600, 1280, 720);
        assert!(smallest.view(120, false).side_collapsed);
        assert_eq!(DisplayProfile::for_window(800, 600, 1280, 720).scale, 0.8);
    }

    #[test]
    fn sizes_follow_the_monitor_even_in_a_smaller_window() {
        // A window that does not span the monitor still counts, unless three columns cannot fit.
        assert!(DisplayProfile::for_window(1920, 991, 2560, 1080).ultrawide);
        assert!(!DisplayProfile::for_window(1280, 720, 2560, 1080).ultrawide);
        assert!(!DisplayProfile::for_window(1920, 800, 1920, 1080).ultrawide);

        for (w, h) in [(1920, 991), (2560, 1032)] {
            let window = DisplayProfile::for_window(w, h, 2560, 1080);
            assert_eq!(window.base_font_px, 17.0, "{w}x{h}");
        }
    }

    #[test]
    fn a_small_window_on_a_large_monitor_keeps_the_length_column() {
        for (w, h) in [(1280, 690), (1366, 730)] {
            let view = DisplayProfile::for_window(w, h, 2560, 1080).view(100, false);
            assert!(view.list >= 560.0, "{w}x{h}: {view:?}");
        }
    }

    #[test]
    fn sidebar_width_grows_with_the_interface_zoom() {
        let wide = DisplayProfile::for_resolution(2560, 1080);
        assert_eq!(wide.sidebar_w, 236.0);
        assert!((wide.sidebar_width(false, 100) - wide.sidebar_w).abs() < 0.001);
        assert!((wide.sidebar_width(false, 120) - wide.sidebar_w * 1.2).abs() < 0.001);
        assert!((wide.sidebar_width(false, 80) - wide.sidebar_w * 0.8).abs() < 0.001);
        assert!((wide.sidebar_width(true, 120) - wide.sidebar_min_w * 1.2).abs() < 0.001);
    }

    #[test]
    fn computes_responsive_display_profiles_for_top_10_monitors() {
        assert_eq!(TOP_10_MONITOR_SPECS.len(), 10);

        let p_1366 = DisplayProfile::for_resolution(1366, 768);
        assert_eq!(p_1366.tier, DisplayTier::Compact);
        assert!(p_1366.sidebar_w <= 176.0);
        assert!(p_1366.base_font_px < 15.0);

        let p_1920 = DisplayProfile::for_resolution(1920, 1080);
        assert_eq!(p_1920.tier, DisplayTier::FullHd);
        assert!(p_1920.sidebar_w < 220.0);
        assert!(p_1920.base_font_px > p_1366.base_font_px);

        let p_4k = DisplayProfile::for_resolution(3840, 2160);
        assert_eq!(p_4k.tier, DisplayTier::UltraWide4k);
        assert!(p_4k.base_font_px > p_1920.base_font_px);
        assert!(p_4k.library_preview_w > p_1920.library_preview_w);

        // Initial window on 1366x728 work area fits cleanly without overflowing taskbar
        let (win_w, win_h) = DisplayProfile::initial_window_size(1366, 728);
        assert!(win_w <= 1366.0);
        assert!(win_h <= 728.0);
    }

    #[test]
    fn core_download_and_subtitle_formats_round_trip() {
        assert_eq!(DownloadFormat::ALL.len(), 11);
        assert_eq!(DownloadFormat::ALL_VIDEO.len(), 4);
        assert_eq!(DownloadFormat::ALL_AUDIO.len(), 7);
        for fmt in DownloadFormat::ALL {
            assert_eq!(DownloadFormat::parse(fmt.extension()), Some(fmt));
            assert_eq!(
                DownloadFormat::parse(&format!(".{}", fmt.extension().to_uppercase())),
                Some(fmt)
            );
            assert!(!fmt.mime_type().is_empty());
            if fmt.is_video() {
                assert_eq!(fmt.media_subdir(), "video");
                assert!(fmt.yt_dlp_audio_format().is_none());
            } else {
                assert_eq!(fmt.media_subdir(), "audio");
                assert!(fmt.yt_dlp_audio_format().is_some());
            }
        }
        assert!(DownloadFormat::Flac.is_lossless());
        assert!(DownloadFormat::Wav.is_lossless());
        assert!(!DownloadFormat::Mp3.is_lossless());
        assert_eq!(DownloadFormat::Ogg.yt_dlp_audio_format(), Some("vorbis"));

        for sub in SubtitleFormat::ALL {
            assert_eq!(SubtitleFormat::parse(sub.extension()), Some(sub));
            assert!(!sub.mime_type().is_empty());
        }
    }

    #[test]
    fn direct_stream_manifest_urls_enforce_https_and_block_ssrf() {
        for good in [
            "https://cdn.example.com/live/master.m3u8",
            "https://media.example.org/stream/manifest.mpd?token=abc",
            "https://streams.example.net/list.m3u#top",
        ] {
            assert_eq!(
                MediaPlatform::detect_from_url(good),
                Some(MediaPlatform::DirectStream),
                "{good}"
            );
            assert!(
                MediaPlatform::DirectStream.validate_url(good).is_ok(),
                "{good}"
            );
        }
        for bad in [
            "http://cdn.example.com/master.m3u8",
            "https://localhost/master.m3u8",
            "https://127.0.0.1/master.m3u8",
            "https://10.0.0.5/master.m3u8",
            "https://192.168.1.10/master.mpd",
            "https://169.254.169.254/latest/meta.m3u8",
            "https://[::1]/master.m3u8",
            "https://[fe80::1]/master.m3u8",
            "https://server.local/master.m3u8",
            "https://api.internal/master.mpd",
            "https://user:pass@cdn.example.com/master.m3u8",
            "https://cdn.example.com/video.mp4",
        ] {
            assert!(
                MediaPlatform::DirectStream.validate_url(bad).is_err(),
                "must reject {bad}"
            );
        }
    }

    #[test]
    fn detects_all_26_new_named_sites_and_public_video_webpages() {
        let cases: &[(&str, MediaPlatform)] = &[
            (
                "https://www.facebook.com/watch/?v=123456",
                MediaPlatform::Facebook,
            ),
            ("https://fb.watch/abc123/", MediaPlatform::Facebook),
            (
                "https://www.threads.net/@user/post/ABC",
                MediaPlatform::Threads,
            ),
            (
                "https://www.threads.com/@user/post/ABC",
                MediaPlatform::Threads,
            ),
            (
                "https://bsky.app/profile/alice.bsky.social/post/123",
                MediaPlatform::Bluesky,
            ),
            (
                "https://www.tumblr.com/blog/view/123",
                MediaPlatform::Tumblr,
            ),
            (
                "https://www.pinterest.com/pin/123456/",
                MediaPlatform::Pinterest,
            ),
            (
                "https://br.pinterest.com/pin/123456/",
                MediaPlatform::Pinterest,
            ),
            ("https://pin.it/abc123", MediaPlatform::Pinterest),
            ("https://imgur.com/gallery/abc123", MediaPlatform::Imgur),
            ("https://vimeo.com/76979871", MediaPlatform::Vimeo),
            (
                "https://www.dailymotion.com/video/x8abc",
                MediaPlatform::Dailymotion,
            ),
            ("https://dai.ly/x8abc", MediaPlatform::Dailymotion),
            ("https://www.twitch.tv/videos/123456", MediaPlatform::Twitch),
            ("https://kick.com/channel/clip/123", MediaPlatform::Kick),
            ("https://rumble.com/v1abc-test.html", MediaPlatform::Rumble),
            (
                "https://odysee.com/@channel:1/video:2",
                MediaPlatform::Odysee,
            ),
            ("https://framatube.org/w/abc123", MediaPlatform::PeerTube),
            (
                "https://video.example.org/videos/watch/1234-5678",
                MediaPlatform::PeerTube,
            ),
            ("https://vk.com/video-123_456", MediaPlatform::Vk),
            ("https://vkvideo.ru/video-123_456", MediaPlatform::Vk),
            (
                "https://www.bilibili.com/video/BV1xx411c7mD",
                MediaPlatform::Bilibili,
            ),
            ("https://b23.tv/abc123", MediaPlatform::Bilibili),
            ("https://www.douyin.com/video/123456", MediaPlatform::Douyin),
            (
                "https://www.xiaohongshu.com/explore/123456",
                MediaPlatform::Xiaohongshu,
            ),
            ("https://xhslink.com/a/abc123", MediaPlatform::Xiaohongshu),
            (
                "https://weibo.com/tv/show/1034:123456",
                MediaPlatform::Weibo,
            ),
            (
                "https://www.kuaishou.com/short-video/123456",
                MediaPlatform::Kuaishou,
            ),
            (
                "https://www.loom.com/share/abcdef123456",
                MediaPlatform::Loom,
            ),
            ("https://www.ted.com/talks/sample_talk", MediaPlatform::Ted),
            (
                "https://archive.org/details/BigBuckBunny_124",
                MediaPlatform::InternetArchive,
            ),
            ("https://streamable.com/abc123", MediaPlatform::Streamable),
            (
                "https://soundcloud.com/artist/track",
                MediaPlatform::SoundCloud,
            ),
            (
                "https://www.mixcloud.com/user/show/",
                MediaPlatform::Mixcloud,
            ),
            (
                "https://artist.bandcamp.com/track/song",
                MediaPlatform::Bandcamp,
            ),
            (
                "https://video-site.example.org/watch/42",
                MediaPlatform::WebPage,
            ),
            (
                "https://youtube.com.evil.test/watch?v=1",
                MediaPlatform::WebPage,
            ),
        ];

        for &(url, expected) in cases {
            assert_eq!(MediaPlatform::detect_from_url(url), Some(expected), "{url}");
            assert!(expected.validate_url(url).is_ok(), "validate {url}");
            assert!(expected.is_remote(), "{expected:?} should be remote");
            assert_eq!(
                expected.as_str().parse::<MediaPlatform>(),
                Ok(expected),
                "round-trip {}",
                expected.as_str()
            );
        }

        // Verify exact count: 31 named sites + DirectStream + WebPage = 33 remote platforms
        assert_eq!(MediaPlatform::supported_sites().len(), 31);
        assert_eq!(MediaPlatform::all_remote_platforms().len(), 33);

        // SSRF and malformed links must NEVER be accepted as WebPage or any platform
        for blocked in [
            "",
            "youtube.com/watch?v=1",
            "ftp://example.com/video.mp4",
            "file:///C:/secret.mp4",
            "http://example.com/video",
            "https://localhost/video",
            "https://127.0.0.1/video",
            "https://10.0.0.1/video",
            "https://172.16.0.1/video",
            "https://192.168.0.1/video",
            "https://169.254.169.254/latest/meta-data",
            "https://100.64.0.1/video",
            "https://[::1]/video",
            "https://[::ffff:127.0.0.1]/video",
            "https://[fe80::1]/video",
            "https://server.local/video",
            "https://api.internal/video",
            "https://user:pass@example.com/video",
            "https://intranet/video",
        ] {
            assert_eq!(
                MediaPlatform::detect_from_url(blocked),
                None,
                "must refuse {blocked}"
            );
            assert!(
                MediaPlatform::WebPage.validate_url(blocked).is_err(),
                "WebPage must refuse {blocked}"
            );
        }
    }

    #[test]
    fn parses_timestamps_sections_items_rate_proxy_and_sponsorblock() {
        assert!((parse_timestamp_secs("45").expect("secs") - 45.0).abs() < 1e-6);
        assert!((parse_timestamp_secs("1:30").expect("mmss") - 90.0).abs() < 1e-6);
        assert!((parse_timestamp_secs("1:02:03.5").expect("hhmmss") - 3723.5).abs() < 1e-6);
        assert!(parse_timestamp_secs("-5").is_err());
        assert!(parse_timestamp_secs("1:65").is_err());

        let sec = parse_section_spec("1:00-2:30").expect("section");
        assert_eq!(sec.to_ytdlp_arg(), "*60.000-150.000");
        assert_eq!(
            parse_section_spec("1:00-")
                .expect("open end")
                .to_ytdlp_arg(),
            "*60.000-inf"
        );
        assert!(parse_section_spec("2:00-1:00").is_err());

        assert_eq!(
            parse_item_selection("1, 3, 5-7, 3").expect("items"),
            vec![1, 3, 5, 6, 7]
        );
        assert!(parse_item_selection("0").is_err());
        assert!(parse_item_selection("7-5").is_err());

        assert_eq!(validate_rate_limit("2m").expect("rate"), "2M");
        assert_eq!(validate_rate_limit("500K").expect("rate"), "500K");
        assert!(validate_rate_limit("0M").is_err());
        assert!(validate_rate_limit("--exec").is_err());

        assert_eq!(
            validate_proxy_url("socks5://127.0.0.1:1080").expect("proxy"),
            "socks5://127.0.0.1:1080"
        );
        assert!(validate_proxy_url("ftp://127.0.0.1:21").is_err());

        assert_eq!(
            validate_sponsorblock_categories("sponsor, intro").expect("sb"),
            "sponsor,intro"
        );
        assert!(validate_sponsorblock_categories("bogus").is_err());
    }

    #[test]
    fn groups_playlists_under_parent_artist_folders_and_computes_scope() {
        fn stub_vault(id: i64, name: &str, asset_count: usize, size_bytes: u64) -> VaultFolder {
            VaultFolder {
                id,
                name: name.into(),
                description: String::new(),
                folder_path: format!("exports/{name}"),
                cover_image_path: String::new(),
                asset_count,
                size_bytes,
                created_at: String::new(),
                updated_at: String::new(),
            }
        }

        assert_eq!(vault_parent_name("two_steps_from_hell"), None);
        assert_eq!(
            vault_parent_name("two_steps_from_hell/unleashed"),
            Some("two_steps_from_hell")
        );
        assert_eq!(
            vault_leaf_name("two_steps_from_hell"),
            "two_steps_from_hell"
        );
        assert_eq!(
            vault_leaf_name("two_steps_from_hell/unleashed"),
            "unleashed"
        );

        let vaults = vec![
            stub_vault(1, "musicas", 4, 400),
            stub_vault(2, "two_steps_from_hell", 1, 1_500),
            stub_vault(3, "two_steps_from_hell/battlecry", 12, 800),
            stub_vault(4, "two_steps_from_hell/unleashed", 8, 700),
            stub_vault(5, "orphan_artist/hits", 3, 300),
        ];

        let groups = group_vaults(&vaults);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].parent.name, "musicas");
        assert!(groups[0].children.is_empty());
        assert_eq!(groups[0].total_assets, 4);

        assert_eq!(groups[1].parent.name, "two_steps_from_hell");
        let child_names: Vec<&str> = groups[1]
            .children
            .iter()
            .map(|c| vault_leaf_name(&c.name))
            .collect();
        assert_eq!(child_names, vec!["battlecry", "unleashed"]);
        assert_eq!(groups[1].total_assets, 21);

        // Orphan nested vault without a parent row still renders at top level instead of vanishing.
        assert_eq!(groups[2].parent.name, "orphan_artist/hits");
        assert!(groups[2].children.is_empty());

        // Selecting a parent folder covers itself and all its child playlists.
        assert_eq!(vault_scope_ids(&vaults, 2), vec![2, 3, 4]);
        // Selecting a child playlist covers only that playlist.
        assert_eq!(vault_scope_ids(&vaults, 3), vec![3]);
        // Unknown vault id still returns itself safely.
        assert_eq!(vault_scope_ids(&vaults, 99), vec![99]);
    }
}
