use std::fmt;
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Maximum accepted video duration in seconds (10 minutes).
pub const MAX_DURATION_SECS: f64 = 600.0;

/// Duration of each automatic Instagram Reels clip in seconds (1 minute).
pub const SPLIT_CHUNK_SECS: f64 = 60.0;

/// Maximum number of categories allowed in DoClip.
pub const MAX_CATEGORIES: usize = 20;

/// Maximum Vault folder nesting depth (`0: exports/`, `1: exports/games/`, `2: exports/games/gta6/`).
pub const MAX_VAULT_DEPTH: usize = 2;

/// Minimum length (in characters) for any video/audio asset name.
pub const MIN_ASSET_NAME_LEN: usize = 4;

/// Maximum length (in characters) for any video/audio asset name.
pub const MAX_ASSET_NAME_LEN: usize = 128;

/// Default snake_case Vault folders seeded inside `exports/` (each with `video/` and `audio/`).
pub const DEFAULT_VAULTS: &[(&str, &str)] = &[
    ("games", "Games clips and memes"),
    ("risadas", "Laughs and funny reactions"),
    ("dancando", "Dances and trends"),
    ("comemoracao", "Celebrations and wins"),
    ("filmes", "Movie and series clips"),
    ("outros", "Other videos and audio"),
    ("nao_acredito", "Disbelief and shock reactions"),
    ("musicas", "Music clips and audio tracks"),
    ("memes", "Classic and viral memes"),
    ("tech", "Tech, coding, and gadgets"),
    ("animais", "Funny pets and animals"),
    ("engracado", "Comedy and funny moments"),
];

/// Initial asset categories linked 1:1 with `DEFAULT_VAULTS` (strictly UPPERCASE alphanumeric).
pub const DEFAULT_CATEGORIES: &[(&str, &str, &str)] = &[
    ("GAMES", "games", "#10b981"),
    ("RISADAS", "risadas", "#f59e0b"),
    ("DANCANDO", "dancando", "#ec4899"),
    ("COMEMORACAO", "comemoracao", "#14b8a6"),
    ("FILMES", "filmes", "#3b82f6"),
    ("OUTROS", "outros", "#64748b"),
    ("NAO ACREDITO", "nao-acredito", "#8b5cf6"),
    ("MUSICAS", "musicas", "#f43f5e"),
    ("MEMES", "memes", "#f97316"),
    ("TECH", "tech", "#06b6d4"),
    ("ANIMAIS", "animais", "#84cc16"),
    ("ENGRACADO", "engracado", "#eab308"),
];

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
    let sub = if format.eq_ignore_ascii_case("mp3") {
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

/// Supported media platforms and local creation origins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaPlatform {
    YouTube,
    X,
    Reddit,
    Instagram,
    TikTok,
    Local,
    Edited,
    Split60,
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
            Self::Local => "Local",
            Self::Edited => "Editado",
            Self::Split60 => "60s Reels",
        }
    }

    /// Example placeholder URL for download forms.
    #[must_use]
    pub const fn url_placeholder(self) -> &'static str {
        match self {
            Self::YouTube => "https://www.youtube.com/shorts/...",
            Self::X => "https://x.com/usuario/status/...",
            Self::Reddit => "https://www.reddit.com/r/.../comments/...",
            Self::Instagram => "https://www.instagram.com/reel/...",
            Self::TikTok => "https://www.tiktok.com/@usuario/video/...",
            Self::Local | Self::Edited | Self::Split60 => "https://...",
        }
    }

    /// All 5 supported download platforms in sidebar order.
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

    /// Validates that a URL belongs to this download platform.
    ///
    /// # Errors
    /// Returns a user-facing Portuguese error message when the URL is empty, malformed,
    /// or points to a different domain.
    pub fn validate_url(self, raw_url: &str) -> Result<String, String> {
        let url = raw_url.trim();
        if url.is_empty() {
            return Err("Informe o link do vídeo antes de baixar.".into());
        }
        let lower = url.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err("O link deve começar com http:// ou https://.".into());
        }

        let host = lower
            .strip_prefix("https://")
            .or_else(|| lower.strip_prefix("http://"))
            .unwrap_or("")
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("");

        let valid = match self {
            Self::YouTube => {
                host == "youtu.be"
                    || host == "youtube.com"
                    || host.ends_with(".youtube.com")
                    || host == "youtube-nocookie.com"
                    || host.ends_with(".youtube-nocookie.com")
            }
            Self::X => {
                host == "x.com"
                    || host.ends_with(".x.com")
                    || host == "twitter.com"
                    || host.ends_with(".twitter.com")
                    || host == "fxtwitter.com"
                    || host == "vxtwitter.com"
            }
            Self::Reddit => {
                host == "reddit.com"
                    || host.ends_with(".reddit.com")
                    || host == "redd.it"
                    || host.ends_with(".redd.it")
            }
            Self::Instagram => {
                host == "instagram.com" || host.ends_with(".instagram.com") || host == "instagr.am"
            }
            Self::TikTok => {
                host == "tiktok.com"
                    || host.ends_with(".tiktok.com")
                    || host == "vm.tiktok.com"
                    || host == "vt.tiktok.com"
            }
            Self::Local | Self::Edited | Self::Split60 => true,
        };

        if !valid {
            return Err(format!(
                "Este link não parece ser do {}. Verifique a aba escolhida ou o endereço informado.",
                self.display_name()
            ));
        }

        Ok(url.to_string())
    }

    /// Detects the platform from a shared URL (useful for Android Share intents).
    #[must_use]
    pub fn detect_from_url(raw_url: &str) -> Option<Self> {
        Self::download_platforms()
            .iter()
            .copied()
            .find(|platform| platform.validate_url(raw_url).is_ok())
    }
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
            "local" => Ok(Self::Local),
            "edited" | "edit" => Ok(Self::Edited),
            "split60" | "60s" => Ok(Self::Split60),
            other => Err(format!("Plataforma desconhecida: '{other}'")),
        }
    }
}

/// Output format selected when downloading media.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadFormat {
    Mp4,
    Mp3,
}

impl DownloadFormat {
    /// File extension without leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mp3 => "mp3",
        }
    }

    /// HTTP `Content-Type` MIME string.
    #[must_use]
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Mp4 => "video/mp4",
            Self::Mp3 => "audio/mpeg",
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
        match s
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "mp4" => Ok(Self::Mp4),
            "mp3" => Ok(Self::Mp3),
            other => Err(format!("Formato inválido '{other}'. Escolha .mp4 ou .mp3.")),
        }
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
    pub asset_count: usize,
    pub size_bytes: u64,
    pub created_at: String,
    pub updated_at: String,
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
    pub created_at: String,
    pub updated_at: String,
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
}

impl AuthSession {
    #[must_use]
    pub fn direct_access() -> Self {
        Self {
            username: "alex".into(),
            is_admin: true,
        }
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

/// Persisted UI and tooling preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppPrefs {
    pub theme: String,
    pub lang: String,
    pub side_min: bool,
    pub zoom_pct: u16,
    pub fullscreen: bool,
    pub auto_upgrade: bool,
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
    /// Validates a trim window against the source video duration and the 10-minute ceiling.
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
        if end_secs > source_duration_secs + 0.25 {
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

/// Enforces the 10-minute (600-second) maximum duration policy across DoClip.
///
/// # Errors
/// Returns a Portuguese error message when duration is non-positive or greater than 10 minutes.
pub fn validate_duration(duration_secs: f64) -> Result<(), String> {
    if !duration_secs.is_finite() || duration_secs <= 0.0 {
        return Err("Não foi possível identificar uma duração válida para este vídeo.".into());
    }
    if duration_secs > MAX_DURATION_SECS {
        return Err(format!(
            "Vídeo com {} excede o limite máximo de 10 minutos (10:00) aceito pelo DoClip.",
            format_duration(duration_secs)
        ));
    }
    Ok(())
}

/// Plans automatic 60-second segments for videos longer than 1 minute and up to 10 minutes.
///
/// Example: a 2m25s (145s) video produces 3 segments:
/// - Part 1: 0s..60s (60s)
/// - Part 2: 60s..120s (60s)
/// - Part 3: 120s..145s (25s)
///
/// # Errors
/// Returns a Portuguese error when the video is <= 60s or > 600s.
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
    }

    #[test]
    fn enforces_ten_minute_limit_and_60s_split_math() {
        assert!(validate_duration(600.0).is_ok());
        assert!(validate_duration(600.1).is_err());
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
        // > 10 minutes is rejected
        assert!(plan_60s_splits(601.0).is_err());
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
        assert!(TrimRange::try_new(0.0, 700.0, 700.0).is_err());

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
        assert_eq!(DEFAULT_VAULTS.len(), 12);
        assert_eq!(DEFAULT_CATEGORIES.len(), 12);

        // Asset name 4..=128 char validation
        assert!(validate_asset_name("abc").is_err());
        assert_eq!(validate_asset_name("meme_top.mp4").unwrap(), "meme_top");
        let long_name = "a".repeat(129);
        assert!(validate_asset_name(&long_name).is_err());
        let max_ok = "a".repeat(128);
        assert_eq!(validate_asset_name(&max_ok).unwrap().len(), 128);
    }
}
