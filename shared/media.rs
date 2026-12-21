use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::domain::{
    CropRect, DownloadFormat, MediaPlatform, SplitSegment, TrimRange, plan_60s_splits,
    sanitize_filename, validate_asset_name, validate_duration,
};

#[cfg(windows)]
use std::os::windows::process::CommandExt as _;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Resolved external media binary paths (`yt-dlp`/`youtube-dl`, `ffmpeg`, `ffprobe`) and auth cookies.
#[derive(Debug, Clone, Default)]
pub struct MediaTools {
    pub yt_dlp: Option<PathBuf>,
    pub ffmpeg: Option<PathBuf>,
    pub ffprobe: Option<PathBuf>,
    pub cookies_browser: Option<String>,
    pub cookies_file: Option<PathBuf>,
}

/// Metadata extracted from a local media file via `ffprobe`.
#[derive(Debug, Clone)]
pub struct MediaProbe {
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
}

/// Metadata extracted from a remote URL via `yt-dlp --dump-json` prior to download (Stage 1).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteProbe {
    pub title: String,
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub thumbnail_url: String,
    pub uploader: String,
    pub local_thumbnail: Option<PathBuf>,
}

/// Result of a completed download, upload, edit, or 60s split operation.
#[derive(Debug, Clone)]
pub struct ProcessedMedia {
    pub title: String,
    pub file_name: String,
    pub file_path: PathBuf,
    pub format: DownloadFormat,
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
    pub thumbnail_path: PathBuf,
    pub compressed: bool,
}

/// Result of compressing a single `.mp4` or `.mp3` asset in-place.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CompressResult {
    pub original_bytes: u64,
    pub final_bytes: u64,
    pub saved_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub replaced: bool,
}

/// Aggregate result of a batch "Compress Videos" run across a playlist or the entire vault.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct CompressionBatchSummary {
    pub compressed_count: usize,
    pub skipped_already_compressed: usize,
    pub failed_count: usize,
    pub saved_bytes: u64,
}

/// Parameters for downloading media from a social platform.
#[derive(Debug, Clone)]
pub struct DownloadRequest {
    pub platform: MediaPlatform,
    pub url: String,
    pub custom_name: String,
    pub format: DownloadFormat,
    pub output_dir: PathBuf,
    pub thumb_dir: PathBuf,
}

/// Parameters for trimming and/or cropping a video.
#[derive(Debug, Clone)]
pub struct EditRequest {
    pub input_path: PathBuf,
    pub output_name: String,
    pub output_dir: PathBuf,
    pub thumb_dir: PathBuf,
    pub trim: Option<TrimRange>,
    pub crop: Option<CropRect>,
}

/// Parameters for splitting a >1 min video into 60-second Reels chunks.
#[derive(Debug, Clone)]
pub struct Split60Request {
    pub input_path: PathBuf,
    pub base_name: String,
    pub output_dir: PathBuf,
    pub thumb_dir: PathBuf,
}

fn new_hidden_command(program: &Path) -> Command {
    #[cfg(windows)]
    {
        let mut cmd = Command::new(program);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    }
    #[cfg(not(windows))]
    {
        Command::new(program)
    }
}

/// Returns the user-local `%LOCALAPPDATA%\DoClip\bin` directory for managed tools.
#[must_use]
pub fn managed_bin_dir() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        PathBuf::from(local).join("DoClip").join("bin")
    } else if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home).join(".doclip").join("bin")
    } else {
        PathBuf::from("bin")
    }
}

/// Resolves `yt-dlp`/`youtube-dl`, `ffmpeg`, and `ffprobe` from prefs, PATH, and standard Windows locations.
#[must_use]
pub fn discover_tools(pref_yt_dlp: &str, pref_ffmpeg: &str, pref_ffprobe: &str) -> MediaTools {
    discover_tools_with_cookies(pref_yt_dlp, pref_ffmpeg, pref_ffprobe, "", "")
}

/// Resolves media binaries plus optional `yt-dlp` authentication cookies (`cookies.txt` or browser name).
#[must_use]
pub fn discover_tools_with_cookies(
    pref_yt_dlp: &str,
    pref_ffmpeg: &str,
    pref_ffprobe: &str,
    pref_cookies_browser: &str,
    pref_cookies_file: &str,
) -> MediaTools {
    let yt_dlp = resolve_binary(
        pref_yt_dlp,
        &["yt-dlp.exe", "yt-dlp", "youtube-dl.exe", "youtube-dl"],
        &extra_yt_dlp_dirs(),
    );
    let ffmpeg = resolve_binary(pref_ffmpeg, &["ffmpeg.exe", "ffmpeg"], &extra_ffmpeg_dirs());
    let ffprobe = resolve_binary(
        pref_ffprobe,
        &["ffprobe.exe", "ffprobe"],
        &extra_ffmpeg_dirs(),
    );

    let cookies_file = resolve_cookies_file(pref_cookies_file);
    let cookies_browser = {
        let trimmed = pref_cookies_browser.trim().to_ascii_lowercase();
        if trimmed.is_empty() || trimmed == "none" {
            None
        } else {
            Some(trimmed)
        }
    };

    MediaTools {
        yt_dlp,
        ffmpeg,
        ffprobe,
        cookies_browser,
        cookies_file,
    }
}

fn resolve_cookies_file(preferred: &str) -> Option<PathBuf> {
    let trimmed = preferred.trim();
    if !trimmed.is_empty() {
        let p = PathBuf::from(trimmed);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(env_path) = std::env::var("DOCLIP_COOKIES_FILE") {
        let p = PathBuf::from(env_path.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    let managed = managed_bin_dir()
        .parent()
        .map(|p| p.join("cookies.txt"))
        .unwrap_or_else(|| PathBuf::from("cookies.txt"));
    if managed.is_file() {
        return Some(managed);
    }
    if let Ok(cwd) = std::env::current_dir() {
        for rel in ["shared/cookies.txt", "cookies.txt", "../shared/cookies.txt"] {
            let candidate = cwd.join(rel);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn url_requires_cookies_first(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    (lower.contains("reddit.com/") || lower.contains("://redd.it/")) && !lower.contains("v.redd.it")
}

fn has_configured_cookies(tools: &MediaTools) -> bool {
    tools.cookies_file.as_deref().is_some_and(Path::is_file)
        || tools
            .cookies_browser
            .as_deref()
            .is_some_and(|b| !b.is_empty())
}

fn is_auth_required_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("account authentication is required")
        || lower.contains("login required")
        || lower.contains("sign in to confirm")
        || lower.contains("use --cookies")
}

fn is_browser_cookie_lock_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("failed to decrypt with dpapi")
        || lower.contains("could not copy chrome cookie database")
        || lower.contains("could not find")
        || lower.contains("cookie database")
}

fn apply_ytdlp_auth_args(cmd: &mut Command, tools: &MediaTools) {
    if let Some(file) = tools.cookies_file.as_deref().filter(|p| p.is_file()) {
        cmd.arg("--cookies").arg(file);
    } else if let Some(browser) = tools.cookies_browser.as_deref().filter(|b| !b.is_empty()) {
        cmd.arg("--cookies-from-browser").arg(browser);
    }
}

fn format_ytdlp_error(stderr: &str, url: &str) -> String {
    let lower = stderr.to_ascii_lowercase();
    if is_browser_cookie_lock_error(stderr) {
        return "Brave / Chrome / Edge on Windows lock their live cookie DB (DPAPI). Follow the 4-step guide below to export a cookies.txt file ('Get cookies.txt LOCALLY') and select it — or use Firefox / a direct v.redd.it link."
            .to_string();
    }
    if is_auth_required_error(stderr) || (lower.contains("reddit") && lower.contains("cookies")) {
        if url.to_ascii_lowercase().contains("reddit.com")
            || url.to_ascii_lowercase().contains("redd.it")
        {
            return "Reddit requires authentication cookies for post URLs. Follow the 4-step guide below to select your cookies.txt file (works with Brave, Chrome, Edge & Firefox) — or paste a direct v.redd.it link."
                .to_string();
        }
        return "This platform requires authentication cookies. Select a cookies.txt file in Settings."
            .to_string();
    }
    let snippet = stderr.lines().last().unwrap_or("Erro desconhecido").trim();
    format!("Não foi possível consultar o vídeo: {snippet}")
}

fn extra_ffmpeg_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![managed_bin_dir()];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let local_path = PathBuf::from(local);
        dirs.push(
            local_path
                .join("Programs")
                .join("Stuarty-FFmpeg")
                .join("bin"),
        );
        dirs.push(local_path.join("Microsoft").join("WinGet").join("Links"));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        dirs.push(parent.to_path_buf());
        dirs.push(parent.join("bin"));
    }
    dirs
}

fn extra_yt_dlp_dirs() -> Vec<PathBuf> {
    let mut dirs = extra_ffmpeg_dirs();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let py_root = PathBuf::from(local).join("Programs").join("Python");
        if let Ok(entries) = std::fs::read_dir(py_root) {
            for entry in entries.flatten() {
                dirs.push(entry.path().join("Scripts"));
            }
        }
    }
    dirs
}

fn resolve_binary(preferred: &str, names: &[&str], extra_dirs: &[PathBuf]) -> Option<PathBuf> {
    let trimmed = preferred.trim();
    if !trimmed.is_empty() {
        let p = PathBuf::from(trimmed);
        if p.is_file() {
            return Some(p);
        }
    }

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for name in names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    for dir in extra_dirs {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

/// Downloads the official `yt-dlp` release binary for Windows, Linux, or macOS into the managed bin directory.
///
/// # Errors
/// Returns a Portuguese error message when the download or write fails.
pub fn install_yt_dlp_windows() -> Result<PathBuf, String> {
    let bin_dir = managed_bin_dir();
    std::fs::create_dir_all(&bin_dir)
        .map_err(|err| format!("Erro ao criar pasta {}: {err}", bin_dir.display()))?;

    #[cfg(windows)]
    let (file_name, url, curl_bin) = (
        "yt-dlp.exe",
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe",
        "curl.exe",
    );
    #[cfg(target_os = "macos")]
    let (file_name, url, curl_bin) = (
        "yt-dlp",
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos",
        "curl",
    );
    #[cfg(all(unix, not(target_os = "macos")))]
    let (file_name, url, curl_bin) = (
        "yt-dlp",
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux",
        "curl",
    );

    let target = bin_dir.join(file_name);

    let status = new_hidden_command(Path::new(curl_bin))
        .args(["-fSL", "--retry", "2", "-o"])
        .arg(&target)
        .arg(url)
        .status()
        .map_err(|err| format!("Falha ao executar {curl_bin} para baixar yt-dlp: {err}"))?;

    if !status.success() || !target.is_file() {
        let _ = std::fs::remove_file(&target);
        return Err(
            "Não foi possível baixar yt-dlp automaticamente. Verifique a conexão com a internet."
                .into(),
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if let Ok(meta) = std::fs::metadata(&target) {
            let mut perms = meta.permissions();
            perms.set_mode(0o755);
            let _ = std::fs::set_permissions(&target, perms);
        }
    }

    Ok(target)
}

#[derive(Deserialize)]
struct FfprobeOutput {
    #[serde(default)]
    streams: Vec<FfprobeStream>,
    #[serde(default)]
    format: FfprobeFormat,
}

#[derive(Deserialize)]
struct FfprobeStream {
    #[serde(default)]
    codec_type: String,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
}

#[derive(Default, Deserialize)]
struct FfprobeFormat {
    #[serde(default)]
    duration: Option<String>,
    #[serde(default)]
    size: Option<String>,
}

/// Inspects a local media file using `ffprobe` (duration, resolution, size).
///
/// # Errors
/// Returns a Portuguese error if `ffprobe` is missing, fails, or returns invalid JSON.
pub fn probe_local_media(tools: &MediaTools, path: &Path) -> Result<MediaProbe, String> {
    if !path.is_file() {
        return Err(format!("Arquivo não encontrado: {}", path.display()));
    }
    let fs_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);

    let Some(ffprobe) = tools.ffprobe.as_deref() else {
        return Ok(MediaProbe {
            duration_secs: 0.0,
            width: 0,
            height: 0,
            size_bytes: fs_size,
        });
    };

    let output = new_hidden_command(ffprobe)
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .output()
        .map_err(|err| format!("Falha ao executar ffprobe: {err}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "ffprobe falhou ao ler o arquivo: {}",
            stderr.trim()
        ));
    }

    let parsed: FfprobeOutput = serde_json::from_slice(&output.stdout)
        .map_err(|err| format!("Saída inválida do ffprobe: {err}"))?;

    let duration_secs = parsed
        .format
        .duration
        .as_deref()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    let size_bytes = parsed
        .format
        .size
        .as_deref()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(fs_size);

    let video_stream = parsed.streams.iter().find(|s| s.codec_type == "video");
    let width = video_stream.and_then(|s| s.width).unwrap_or(0);
    let height = video_stream.and_then(|s| s.height).unwrap_or(0);

    Ok(MediaProbe {
        duration_secs,
        width,
        height,
        size_bytes,
    })
}

#[derive(Deserialize)]
struct YtDlpJson {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
    #[serde(default)]
    thumbnail: Option<String>,
    #[serde(default)]
    uploader: Option<String>,
}

/// Probes remote video metadata via `yt-dlp --dump-json` and enforces the 10-minute ceiling.
///
/// # Errors
/// Returns a Portuguese error if `yt-dlp`/`youtube-dl` is unavailable, URL fails, or duration > 10 minutes.
pub fn probe_remote_url(tools: &MediaTools, url: &str) -> Result<RemoteProbe, String> {
    probe_remote_url_with_thumb(tools, url, None)
}

/// Probes remote video metadata and optionally downloads its preview thumbnail into `thumb_dir`.
///
/// # Errors
/// Returns a Portuguese error if `yt-dlp`/`youtube-dl` is unavailable, URL fails, or duration > 10 minutes.
pub fn probe_remote_url_with_thumb(
    tools: &MediaTools,
    url: &str,
    thumb_dir: Option<&Path>,
) -> Result<RemoteProbe, String> {
    let yt_dlp = tools.yt_dlp.as_deref().ok_or_else(|| {
        "yt-dlp / youtube-dl não encontrado. Clique em 'Instalar yt-dlp' nas Configurações ou instale no PATH."
            .to_string()
    })?;

    // Task 1 fix: Never poison YouTube, X.com, Instagram, TikTok, or v.redd.it with a locked browser cookie DB!
    // Try anonymous first for non-Reddit-post URLs, and only retry with cookies if the platform demands login.
    let use_cookies_first = url_requires_cookies_first(url) && has_configured_cookies(tools);
    let mut cmd = new_hidden_command(yt_dlp);
    if use_cookies_first {
        apply_ytdlp_auth_args(&mut cmd, tools);
    }
    let mut output = cmd
        .args(["--dump-json", "--no-playlist", "--no-warnings", url])
        .output()
        .map_err(|err| format!("Falha ao executar yt-dlp/youtube-dl: {err}"))?;

    if !output.status.success() && !use_cookies_first && has_configured_cookies(tools) {
        let first_stderr = String::from_utf8_lossy(&output.stderr);
        if is_auth_required_error(&first_stderr) {
            let mut retry_cmd = new_hidden_command(yt_dlp);
            apply_ytdlp_auth_args(&mut retry_cmd, tools);
            if let Ok(retry_out) = retry_cmd
                .args(["--dump-json", "--no-playlist", "--no-warnings", url])
                .output()
            {
                output = retry_out;
            }
        }
    }

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format_ytdlp_error(&stderr, url));
    }

    let first_line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap_or("")
        .to_string();
    let parsed: YtDlpJson = serde_json::from_str(&first_line)
        .map_err(|err| format!("Metadados inválidos retornados pelo downloader: {err}"))?;

    let duration_secs = parsed.duration.unwrap_or(0.0);
    if duration_secs > 0.0 {
        validate_duration(duration_secs)?;
    }

    let thumbnail_url = parsed.thumbnail.unwrap_or_default();
    let local_thumbnail = if let Some(dir) = thumb_dir
        && !thumbnail_url.is_empty()
    {
        download_preview_thumbnail(&thumbnail_url, dir, tools.ffmpeg.as_deref())
    } else {
        None
    };

    Ok(RemoteProbe {
        title: parsed.title.unwrap_or_else(|| "video".into()),
        duration_secs,
        width: parsed.width.unwrap_or(0),
        height: parsed.height.unwrap_or(0),
        thumbnail_url,
        uploader: parsed.uploader.unwrap_or_default(),
        local_thumbnail,
    })
}

fn download_preview_thumbnail(
    url: &str,
    thumb_dir: &Path,
    ffmpeg: Option<&Path>,
) -> Option<PathBuf> {
    let _ = std::fs::create_dir_all(thumb_dir);
    let ts = chrono::Local::now().timestamp_millis();
    let raw_file = thumb_dir.join(format!("remote_preview_{ts}.img"));
    let jpg_file = thumb_dir.join(format!("remote_preview_{ts}.jpg"));

    #[cfg(windows)]
    let curl_bin = Path::new("curl.exe");
    #[cfg(not(windows))]
    let curl_bin = Path::new("curl");

    let ok = new_hidden_command(curl_bin)
        .args(["-fSL", "--max-time", "12", "-o"])
        .arg(&raw_file)
        .arg(url)
        .status()
        .is_ok_and(|s| s.success());
    if !ok || !raw_file.is_file() {
        let _ = std::fs::remove_file(&raw_file);
        return None;
    }

    // Convert any webp/png/jpg thumbnail to clean JPEG via ffmpeg so GPUI & browsers always load it.
    if let Some(ff) = ffmpeg {
        let converted = new_hidden_command(ff)
            .args(["-y", "-i"])
            .arg(&raw_file)
            .args(["-frames:v", "1", "-update", "1", "-q:v", "4"])
            .arg(&jpg_file)
            .status()
            .is_ok_and(|s| s.success());
        let _ = std::fs::remove_file(&raw_file);
        if converted && jpg_file.is_file() {
            return Some(jpg_file);
        }
        return None;
    }

    Some(raw_file)
}

/// Parses a `yt-dlp` progress percentage from a stdout line (`DOCLIP_PCT: 42.3%` or `[download] 42.3%`).
#[must_use]
pub fn parse_ytdlp_percent(line: &str) -> Option<f32> {
    let candidate = if let Some(rest) = line.split("DOCLIP_PCT:").nth(1) {
        rest.trim()
    } else if line.contains("[download]") && line.contains('%') {
        line.split_whitespace().find(|tok| tok.ends_with('%'))?
    } else {
        return None;
    };
    let clean = candidate.trim().trim_end_matches('%').trim();
    clean
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 100.0))
}

/// Generates a unique destination file path inside `dir` without overwriting existing clips.
#[must_use]
pub fn unique_output_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let base = sanitize_filename(stem, "meme");
    let first = dir.join(format!("{base}.{ext}"));
    if !first.exists() {
        return first;
    }
    for n in 2..=9999 {
        let candidate = dir.join(format!("{base}_{n}.{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{base}_{}.{}", std::process::id(), ext))
}

/// Generates a JPEG poster thumbnail for a video file using `ffmpeg`.
pub fn generate_thumbnail(tools: &MediaTools, video_path: &Path, thumb_path: &Path) -> bool {
    let Some(ffmpeg) = tools.ffmpeg.as_deref() else {
        return false;
    };
    if let Some(parent) = thumb_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let status = new_hidden_command(ffmpeg)
        .args(["-y", "-ss", "00:00:01", "-i"])
        .arg(video_path)
        .args([
            "-frames:v",
            "1",
            "-update",
            "1",
            "-vf",
            "scale=480:-2",
            "-q:v",
            "4",
        ])
        .arg(thumb_path)
        .status();

    if status.is_ok_and(|s| s.success()) && thumb_path.is_file() {
        return true;
    }
    // Retry at frame 0 for ultra-short clips (< 1 second).
    let retry = new_hidden_command(ffmpeg)
        .args(["-y", "-ss", "0", "-i"])
        .arg(video_path)
        .args([
            "-frames:v",
            "1",
            "-update",
            "1",
            "-vf",
            "scale=480:-2",
            "-q:v",
            "4",
        ])
        .arg(thumb_path)
        .status();
    retry.is_ok_and(|s| s.success()) && thumb_path.is_file()
}

/// Downloads a video or audio clip from YouTube, X.com, Reddit, Instagram, or TikTok.
///
/// # Errors
/// Returns a Portuguese error when URL/filename are missing or invalid, exceeds 10 minutes, or download fails.
pub fn download_from_platform(
    tools: &MediaTools,
    req: &DownloadRequest,
) -> Result<ProcessedMedia, String> {
    download_from_platform_with_progress(tools, req, None, |_| {})
}

/// Two-stage download with live 0..100% progress callbacks (reusing an optional Stage 1 `RemoteProbe`).
///
/// # Errors
/// Returns a Portuguese error when URL/filename are missing or invalid, exceeds 10 minutes, or download fails.
pub fn download_from_platform_with_progress<F>(
    tools: &MediaTools,
    req: &DownloadRequest,
    prefetched_probe: Option<RemoteProbe>,
    mut on_progress: F,
) -> Result<ProcessedMedia, String>
where
    F: FnMut(f32),
{
    let url = req.platform.validate_url(&req.url)?;
    let chosen_stem = validate_asset_name(&req.custom_name)?;

    let yt_dlp = tools.yt_dlp.as_deref().ok_or_else(|| {
        "yt-dlp / youtube-dl não encontrado. Instale via botão 'Instalar yt-dlp' nas Configurações."
            .to_string()
    })?;

    let ext = req.format.extension();
    let target_dir = crate::domain::vault_media_subdir(&req.output_dir, ext);
    std::fs::create_dir_all(&target_dir)
        .map_err(|err| format!("Erro ao criar subpasta do vault: {err}"))?;
    std::fs::create_dir_all(&req.thumb_dir)
        .map_err(|err| format!("Erro ao criar pasta de miniaturas: {err}"))?;

    let remote = match prefetched_probe {
        Some(probe) => probe,
        None => probe_remote_url_with_thumb(tools, &url, Some(&req.thumb_dir))?,
    };

    let dest_path = target_dir.join(format!("{chosen_stem}.{ext}"));
    if dest_path.exists() {
        return Err(format!(
            "File '{chosen_stem}.{ext}' already exists. Choose a unique name."
        ));
    }
    let stem = chosen_stem.clone();
    let template = target_dir.join(format!("{stem}.%(ext)s"));

    let use_cookies_first = url_requires_cookies_first(&url) && has_configured_cookies(tools);
    let run_download_once =
        |with_cookies: bool, on_pct: &mut F| -> Result<std::process::Output, String> {
            let mut cmd = new_hidden_command(yt_dlp);
            if with_cookies {
                apply_ytdlp_auth_args(&mut cmd, tools);
            }
            cmd.args([
                "--no-playlist",
                "--no-warnings",
                "--newline",
                "--progress-template",
                "download:DOCLIP_PCT:%(progress._percent_str)s",
            ]);
            if let Some(ffmpeg_dir) = tools.ffmpeg.as_deref().and_then(Path::parent) {
                cmd.arg("--ffmpeg-location").arg(ffmpeg_dir);
            }
            match req.format {
                DownloadFormat::Mp4 => {
                    cmd.args([
                        "-f",
                        "bv*[ext=mp4]+ba[ext=m4a]/b[ext=mp4]/bv*+ba/b",
                        "--merge-output-format",
                        "mp4",
                    ]);
                }
                DownloadFormat::Mp3 => {
                    cmd.args(["-x", "--audio-format", "mp3", "--audio-quality", "0"]);
                }
            }
            cmd.arg("-o")
                .arg(&template)
                .arg(&url)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            let mut child = cmd
                .spawn()
                .map_err(|err| format!("Falha ao executar download: {err}"))?;

            on_pct(0.0);

            if let Some(stdout) = child.stdout.take() {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    if let Some(pct) = parse_ytdlp_percent(&line) {
                        on_pct(pct);
                    }
                }
            }

            child
                .wait_with_output()
                .map_err(|err| format!("Falha ao aguardar término do download: {err}"))
        };

    let mut output = run_download_once(use_cookies_first, &mut on_progress)?;
    if !output.status.success() && !use_cookies_first && has_configured_cookies(tools) {
        let first_stderr = String::from_utf8_lossy(&output.stderr);
        if is_auth_required_error(&first_stderr) {
            output = run_download_once(true, &mut on_progress)?;
        }
    }

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format_ytdlp_error(&stderr, &url));
    }

    on_progress(100.0);

    let final_path = if dest_path.is_file() {
        dest_path
    } else {
        find_downloaded_file(&target_dir, &stem, ext).ok_or_else(|| {
            "Download finalizado, mas o arquivo de saída não foi encontrado na pasta do vault."
                .to_string()
        })?
    };

    let probe = probe_local_media(tools, &final_path)?;
    let duration_secs = if probe.duration_secs > 0.0 {
        probe.duration_secs
    } else {
        remote.duration_secs
    };
    if duration_secs > 0.0
        && let Err(err) = validate_duration(duration_secs)
    {
        let _ = std::fs::remove_file(&final_path);
        return Err(err);
    }

    // Automatically compress downloaded videos & audios to save disk space (keeps smaller file)
    let compressed = compress_media_in_place(tools, &final_path, req.format).is_ok();
    let final_probe = probe_local_media(tools, &final_path).unwrap_or(probe.clone());

    let file_name = final_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("meme.mp4")
        .to_string();

    let thumb_path = if req.format == DownloadFormat::Mp4 {
        let candidate = req.thumb_dir.join(format!("{stem}.jpg"));
        if generate_thumbnail(tools, &final_path, &candidate) {
            candidate
        } else {
            PathBuf::new()
        }
    } else {
        PathBuf::new()
    };

    Ok(ProcessedMedia {
        title: stem,
        file_name,
        file_path: final_path,
        format: req.format,
        duration_secs,
        width: if final_probe.width > 0 {
            final_probe.width
        } else {
            remote.width
        },
        height: if final_probe.height > 0 {
            final_probe.height
        } else {
            remote.height
        },
        size_bytes: final_probe.size_bytes,
        thumbnail_path: thumb_path,
        compressed,
    })
}

fn find_downloaded_file(dir: &Path, stem: &str, ext: &str) -> Option<PathBuf> {
    let direct = dir.join(format!("{stem}.{ext}"));
    if direct.is_file() {
        return Some(direct);
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file()
            && let Some(name) = p.file_stem().and_then(|s| s.to_str())
            && name == stem
        {
            return Some(p);
        }
    }
    None
}

/// Picks the best available H.264-compatible video encoder supported by the installed FFmpeg build
/// (`libx264` on GPL builds, `libopenh264` on LGPL builds like Stuarty-FFmpeg, or `mpeg4` fallback).
fn select_video_encoder_args(ffmpeg: &Path) -> Vec<&'static str> {
    let out = new_hidden_command(ffmpeg)
        .args(["-hide_banner", "-encoders"])
        .output();
    let list = out
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();

    if list.contains(" libx264 ") {
        vec![
            "-c:v", "libx264", "-preset", "veryfast", "-crf", "22", "-pix_fmt", "yuv420p",
        ]
    } else if list.contains(" libopenh264 ") {
        vec!["-c:v", "libopenh264", "-b:v", "4M", "-pix_fmt", "yuv420p"]
    } else if list.contains(" h264_mf ") {
        vec!["-c:v", "h264_mf", "-pix_fmt", "yuv420p"]
    } else {
        vec!["-c:v", "mpeg4", "-q:v", "4", "-pix_fmt", "yuv420p"]
    }
}

/// Trims and/or crops a video file using `ffmpeg` and enforces the 10-minute ceiling.
///
/// # Errors
/// Returns a Portuguese error when `ffmpeg` is missing, input exceeds 10 min, or encoding fails.
pub fn edit_video(tools: &MediaTools, req: &EditRequest) -> Result<ProcessedMedia, String> {
    let ffmpeg = tools
        .ffmpeg
        .as_deref()
        .ok_or_else(|| "FFmpeg não encontrado no PC. Configure o caminho do ffmpeg.".to_string())?;

    let src_probe = probe_local_media(tools, &req.input_path)?;
    if src_probe.duration_secs > 0.0 {
        validate_duration(src_probe.duration_secs)?;
    }

    if req.trim.is_none() && req.crop.is_none() {
        return Err("Informe um intervalo de corte (início/fim) ou dimensões de crop.".into());
    }

    let target_dir = crate::domain::vault_media_subdir(&req.output_dir, "mp4");
    std::fs::create_dir_all(&target_dir)
        .map_err(|err| format!("Erro ao criar pasta de destino: {err}"))?;
    std::fs::create_dir_all(&req.thumb_dir)
        .map_err(|err| format!("Erro ao criar pasta de miniaturas: {err}"))?;

    let stem_base = if req.output_name.trim().is_empty() {
        let orig = req
            .input_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("editado");
        validate_asset_name(&format!("{orig}_edit"))?
    } else {
        validate_asset_name(&req.output_name)?
    };
    let dest_path = target_dir.join(format!("{stem_base}.mp4"));
    if dest_path.exists() {
        return Err(format!(
            "File '{stem_base}.mp4' already exists. Choose a unique name."
        ));
    }

    let video_args = select_video_encoder_args(ffmpeg);
    let mut cmd = new_hidden_command(ffmpeg);
    cmd.arg("-y");
    if let Some(trim) = req.trim {
        cmd.args([
            "-ss",
            &format!("{:.3}", trim.start_secs),
            "-to",
            &format!("{:.3}", trim.end_secs),
        ]);
    }
    cmd.arg("-i").arg(&req.input_path);
    if let Some(crop) = req.crop {
        cmd.args(["-vf", &crop.ffmpeg_filter()]);
    }
    cmd.args(&video_args)
        .args(["-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart"])
        .arg(&dest_path);

    let output = cmd
        .output()
        .map_err(|err| format!("Falha ao executar ffmpeg: {err}"))?;

    if !output.status.success() {
        let _ = std::fs::remove_file(&dest_path);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let snippet = stderr.lines().last().unwrap_or("Erro no FFmpeg").trim();
        return Err(format!("Falha ao editar vídeo: {snippet}"));
    }

    let out_probe = probe_local_media(tools, &dest_path)?;
    let stem = dest_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("editado")
        .to_string();
    let thumb_candidate = req.thumb_dir.join(format!("{stem}.jpg"));
    let thumbnail_path = if generate_thumbnail(tools, &dest_path, &thumb_candidate) {
        thumb_candidate
    } else {
        PathBuf::new()
    };

    let file_name = dest_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("editado.mp4")
        .to_string();

    Ok(ProcessedMedia {
        title: stem,
        file_name,
        file_path: dest_path,
        format: DownloadFormat::Mp4,
        duration_secs: out_probe.duration_secs,
        width: out_probe.width,
        height: out_probe.height,
        size_bytes: out_probe.size_bytes,
        thumbnail_path,
        compressed: true,
    })
}

/// Splits a video (> 1 min and <= 10 min) automatically into 60-second chunks for Instagram Reels.
///
/// # Errors
/// Returns a Portuguese error when duration is invalid, `ffmpeg` is unavailable, or cutting fails.
pub fn split_video_60s(
    tools: &MediaTools,
    req: &Split60Request,
) -> Result<(Vec<SplitSegment>, Vec<ProcessedMedia>), String> {
    let ffmpeg = tools
        .ffmpeg
        .as_deref()
        .ok_or_else(|| "FFmpeg não encontrado no PC. Configure o caminho do ffmpeg.".to_string())?;

    let src_probe = probe_local_media(tools, &req.input_path)?;
    let segments = plan_60s_splits(src_probe.duration_secs)?;

    let target_dir = crate::domain::vault_media_subdir(&req.output_dir, "mp4");
    std::fs::create_dir_all(&target_dir)
        .map_err(|err| format!("Erro ao criar pasta de destino: {err}"))?;
    std::fs::create_dir_all(&req.thumb_dir)
        .map_err(|err| format!("Erro ao criar pasta de miniaturas: {err}"))?;

    let base_stem = if req.base_name.trim().is_empty() {
        let orig = req
            .input_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("reels");
        validate_asset_name(orig)?
    } else {
        validate_asset_name(&req.base_name)?
    };

    let video_args = select_video_encoder_args(ffmpeg);
    let mut outputs = Vec::with_capacity(segments.len());

    for seg in &segments {
        let part_title = format!("{base_stem}_parte{:02}", seg.index);
        let dest_path = unique_output_path(&target_dir, &part_title, "mp4");

        let output = new_hidden_command(ffmpeg)
            .args([
                "-y",
                "-ss",
                &format!("{:.3}", seg.start_secs),
                "-t",
                &format!("{:.3}", seg.duration_secs),
                "-i",
            ])
            .arg(&req.input_path)
            .args(&video_args)
            .args(["-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart"])
            .arg(&dest_path)
            .output()
            .map_err(|err| format!("Falha ao executar ffmpeg na parte {}: {err}", seg.index))?;

        if !output.status.success() {
            let _ = std::fs::remove_file(&dest_path);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let snippet = stderr.lines().last().unwrap_or("Erro no FFmpeg").trim();
            return Err(format!("Erro ao gerar parte {}: {snippet}", seg.index));
        }

        let probe = probe_local_media(tools, &dest_path)?;
        let stem = dest_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("parte")
            .to_string();
        let thumb_candidate = req.thumb_dir.join(format!("{stem}.jpg"));
        let thumbnail_path = if generate_thumbnail(tools, &dest_path, &thumb_candidate) {
            thumb_candidate
        } else {
            PathBuf::new()
        };
        let file_name = dest_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("parte.mp4")
            .to_string();

        outputs.push(ProcessedMedia {
            title: stem,
            file_name,
            file_path: dest_path,
            format: DownloadFormat::Mp4,
            duration_secs: if probe.duration_secs > 0.0 {
                probe.duration_secs
            } else {
                seg.duration_secs
            },
            width: probe.width,
            height: probe.height,
            size_bytes: probe.size_bytes,
            thumbnail_path,
            compressed: true,
        });
    }

    Ok((segments, outputs))
}

/// Extracts an `.mp3` audio track directly from a video file into `<vault>/audio/<stem>.mp3`.
///
/// # Errors
/// Returns an error when FFmpeg is missing or the video has no extractable audio track.
pub fn extract_audio_mp3(
    tools: &MediaTools,
    video_path: &Path,
    vault_dir: &Path,
    output_stem: &str,
) -> Result<ProcessedMedia, String> {
    let ffmpeg = tools
        .ffmpeg
        .as_deref()
        .ok_or_else(|| "FFmpeg não encontrado no PC para extrair áudio .mp3.".to_string())?;
    if !video_path.is_file() {
        return Err("Arquivo de vídeo de origem não encontrado no disco.".into());
    }
    let audio_dir = crate::domain::vault_media_subdir(vault_dir, "mp3");
    std::fs::create_dir_all(&audio_dir)
        .map_err(|err| format!("Erro ao criar subpasta audio/: {err}"))?;

    let title = if output_stem.trim().is_empty() {
        let orig = video_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("audio");
        validate_asset_name(&format!("{orig}_audio"))?
    } else {
        validate_asset_name(output_stem)?
    };
    let dest_path = audio_dir.join(format!("{title}.mp3"));
    if dest_path.exists() {
        return Err(format!(
            "Audio '{title}.mp3' already exists. Duplicate extraction is blocked."
        ));
    }

    let output = new_hidden_command(ffmpeg)
        .args(["-y", "-i"])
        .arg(video_path)
        .args(["-vn", "-c:a", "libmp3lame", "-q:a", "2"])
        .arg(&dest_path)
        .output()
        .map_err(|err| format!("Falha ao executar FFmpeg para extrair MP3: {err}"))?;

    if !output.status.success() || !dest_path.is_file() {
        let _ = std::fs::remove_file(&dest_path);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let snippet = stderr
            .lines()
            .last()
            .unwrap_or("O vídeo não possui faixa de áudio ou falhou na conversão MP3.")
            .trim();
        return Err(format!("Falha ao extrair MP3: {snippet}"));
    }

    let probe = probe_local_media(tools, &dest_path)?;
    let file_name = dest_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("audio.mp3")
        .to_string();

    Ok(ProcessedMedia {
        title,
        file_name,
        file_path: dest_path,
        format: DownloadFormat::Mp3,
        duration_secs: probe.duration_secs,
        width: 0,
        height: 0,
        size_bytes: probe.size_bytes,
        thumbnail_path: PathBuf::new(),
        compressed: true,
    })
}

/// Compresses an existing `.mp4` video or `.mp3` audio file in-place using FFmpeg.
/// Keeps the original file untouched when re-encoding does not reduce file size.
///
/// # Errors
/// Returns an error if FFmpeg is unavailable, the file is missing, or FFmpeg fails.
pub fn compress_media_in_place(
    tools: &MediaTools,
    path: &Path,
    format: DownloadFormat,
) -> Result<CompressResult, String> {
    let ffmpeg = tools.ffmpeg.as_deref().ok_or_else(|| {
        "FFmpeg not found. Install FFmpeg to compress videos and audios.".to_string()
    })?;
    if !path.is_file() {
        return Err(format!("Media file not found: {}", path.display()));
    }
    let original_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let ts = chrono::Local::now().timestamp_millis();
    let tmp_path = parent.join(format!(".doclip_cmp_{ts}.{}", format.extension()));

    let mut cmd = new_hidden_command(ffmpeg);
    cmd.args(["-y", "-i"]).arg(path);
    match format {
        DownloadFormat::Mp4 => {
            let enc = select_video_encoder_args(ffmpeg);
            cmd.args(["-vf", "scale='min(1920,iw)':-2"])
                .args(&enc)
                .args(["-c:a", "aac", "-b:a", "96k", "-movflags", "+faststart"]);
        }
        DownloadFormat::Mp3 => {
            cmd.args(["-vn", "-c:a", "libmp3lame", "-q:a", "5"]);
        }
    }
    cmd.arg(&tmp_path);

    let output = cmd
        .output()
        .map_err(|err| format!("Failed to execute FFmpeg compression: {err}"))?;
    if !output.status.success() || !tmp_path.is_file() {
        let _ = std::fs::remove_file(&tmp_path);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let snippet = stderr.lines().last().unwrap_or("FFmpeg error").trim();
        return Err(format!("Compression failed: {snippet}"));
    }

    let tmp_bytes = std::fs::metadata(&tmp_path).map(|m| m.len()).unwrap_or(0);
    let (final_bytes, saved_bytes, replaced) = if tmp_bytes > 0 && tmp_bytes < original_bytes {
        if std::fs::rename(&tmp_path, path).is_err() {
            std::fs::copy(&tmp_path, path)
                .map_err(|err| format!("Failed to replace file with compressed version: {err}"))?;
            let _ = std::fs::remove_file(&tmp_path);
        }
        (tmp_bytes, original_bytes.saturating_sub(tmp_bytes), true)
    } else {
        let _ = std::fs::remove_file(&tmp_path);
        (original_bytes, 0, false)
    };

    let probe = probe_local_media(tools, path).unwrap_or(MediaProbe {
        duration_secs: 0.0,
        width: 0,
        height: 0,
        size_bytes: final_bytes,
    });
    Ok(CompressResult {
        original_bytes,
        final_bytes,
        saved_bytes,
        width: probe.width,
        height: probe.height,
        replaced,
    })
}

/// Imports a local video (`.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, ...) or audio
/// (`.mp3`, `.wav`, `.m4a`, `.ogg`, `.flac`, ...) into a Vault folder, enforcing the 10-minute
/// ceiling and automatically compressing it into compact `.mp4` or `.mp3` format.
///
/// # Errors
/// Returns an error if the format is unsupported, duration > 10 minutes, or FFmpeg conversion fails.
pub fn import_local_media_to_vault(
    tools: &MediaTools,
    source_path: &Path,
    custom_name: Option<&str>,
    output_dir: &Path,
    thumb_dir: &Path,
) -> Result<ProcessedMedia, String> {
    if !source_path.is_file() {
        return Err("Selected media file does not exist on disk.".into());
    }
    let format = crate::domain::detect_upload_format(source_path)?;
    let src_probe = probe_local_media(tools, source_path)?;
    if src_probe.duration_secs > 0.0 {
        validate_duration(src_probe.duration_secs)?;
    }

    let raw_name = custom_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| source_path.file_stem().and_then(|s| s.to_str()))
        .unwrap_or("uploaded_clip");
    let stem = validate_asset_name(raw_name).unwrap_or_else(|_| {
        let fallback = sanitize_filename(raw_name, "clip");
        if fallback.chars().count() < 4 {
            format!("clip_{fallback}")
        } else {
            fallback
        }
    });

    let target_dir = crate::domain::vault_media_subdir(output_dir, format.extension());
    std::fs::create_dir_all(&target_dir)
        .map_err(|err| format!("Failed to prepare playlist folder: {err}"))?;
    let dest_path = unique_output_path(&target_dir, &stem, format.extension());
    let final_stem = dest_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(&stem)
        .to_string();

    let src_ext = source_path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let needs_transcode = src_ext != format.extension();

    let compressed = if let Some(ffmpeg) = tools.ffmpeg.as_deref() {
        let mut cmd = new_hidden_command(ffmpeg);
        cmd.args(["-y", "-i"]).arg(source_path);
        match format {
            DownloadFormat::Mp4 => {
                let enc = select_video_encoder_args(ffmpeg);
                cmd.args(["-vf", "scale='min(1920,iw)':-2"])
                    .args(&enc)
                    .args(["-c:a", "aac", "-b:a", "96k", "-movflags", "+faststart"]);
            }
            DownloadFormat::Mp3 => {
                cmd.args(["-vn", "-c:a", "libmp3lame", "-q:a", "5"]);
            }
        }
        cmd.arg(&dest_path);
        let output = cmd
            .output()
            .map_err(|err| format!("FFmpeg failed during upload compression: {err}"))?;
        if output.status.success() && dest_path.is_file() {
            // If source was already native .mp4/.mp3 and smaller than compressed copy, keep the smaller one
            if !needs_transcode {
                let src_len = std::fs::metadata(source_path).map(|m| m.len()).unwrap_or(0);
                let dst_len = std::fs::metadata(&dest_path).map(|m| m.len()).unwrap_or(0);
                if src_len > 0 && dst_len > src_len {
                    let _ = std::fs::copy(source_path, &dest_path);
                }
            }
            true
        } else if !needs_transcode {
            let _ = std::fs::remove_file(&dest_path);
            std::fs::copy(source_path, &dest_path)
                .map_err(|err| format!("Failed to copy media file: {err}"))?;
            false
        } else {
            let _ = std::fs::remove_file(&dest_path);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let snippet = stderr.lines().last().unwrap_or("FFmpeg error").trim();
            return Err(format!(
                "Failed to convert '.{src_ext}' to '.{}': {snippet}",
                format.extension()
            ));
        }
    } else if !needs_transcode {
        std::fs::copy(source_path, &dest_path)
            .map_err(|err| format!("Failed to copy media file: {err}"))?;
        false
    } else {
        return Err(format!(
            "FFmpeg is required to convert '.{src_ext}' uploads into '.{}'.",
            format.extension()
        ));
    };

    let out_probe = probe_local_media(tools, &dest_path).unwrap_or(src_probe);
    let thumbnail_path = if format == DownloadFormat::Mp4 {
        let _ = std::fs::create_dir_all(thumb_dir);
        let candidate = thumb_dir.join(format!("{final_stem}.jpg"));
        if generate_thumbnail(tools, &dest_path, &candidate) {
            candidate
        } else {
            PathBuf::new()
        }
    } else {
        PathBuf::new()
    };

    let file_name = dest_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("uploaded.mp4")
        .to_string();

    Ok(ProcessedMedia {
        title: final_stem,
        file_name,
        file_path: dest_path,
        format,
        duration_secs: out_probe.duration_secs,
        width: out_probe.width,
        height: out_probe.height,
        size_bytes: out_probe.size_bytes,
        thumbnail_path,
        compressed,
    })
}

/// Moves a media file into a target Vault folder (falling back to copy + delete across drives).
///
/// # Errors
/// Returns a Portuguese error message when the file cannot be moved.
pub fn move_asset_file(
    src_path: &Path,
    dest_dir: &Path,
    file_name: &str,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dest_dir)
        .map_err(|err| format!("Erro ao preparar pasta de destino: {err}"))?;

    let ext = Path::new(file_name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("mp4");
    let stem = Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("meme");
    let dest_path = unique_output_path(dest_dir, stem, ext);

    if !src_path.is_file() {
        return Ok(dest_path);
    }
    if src_path == dest_path {
        return Ok(dest_path);
    }

    if std::fs::rename(src_path, &dest_path).is_err() {
        std::fs::copy(src_path, &dest_path)
            .map_err(|err| format!("Erro ao copiar arquivo para a nova pasta: {err}"))?;
        let _ = std::fs::remove_file(src_path);
    }

    Ok(dest_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ytdlp_percentage_lines() {
        assert_eq!(parse_ytdlp_percent("DOCLIP_PCT: 42.5%"), Some(42.5));
        assert_eq!(parse_ytdlp_percent("DOCLIP_PCT: 100.0%"), Some(100.0));
        assert_eq!(
            parse_ytdlp_percent("[download]  67.8% of 12.34MiB at 2.10MiB/s ETA 00:02"),
            Some(67.8)
        );
        assert_eq!(parse_ytdlp_percent("[Merger] Merging formats"), None);
    }
}
