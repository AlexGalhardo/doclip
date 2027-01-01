use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::{BufRead, BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::domain::{
    CropRect, DownloadFormat, GifRequest, GifResult, MAX_DURATION_SECS, MAX_GIF_DURATION_SECS,
    MAX_GIF_FPS, MAX_GIF_WIDTH, MIN_GIF_FPS, MIN_GIF_WIDTH, MediaPlatform, STANDARD_VIDEO_HEIGHTS,
    SectionSpec, SplitSegment, SubtitleFile, SubtitleFormat, SubtitleTrack, TrimRange,
    VideoQualityOption, detect_upload_format, plan_60s_splits, sanitize_filename, split_part_stem,
    validate_asset_name, validate_duration,
};
use crate::i18n::{Lang, tr};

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
    pub lang: Lang,
}

impl MediaTools {
    /// Sets the language used for user-facing download and media error messages.
    #[must_use]
    pub const fn with_lang(mut self, lang: Lang) -> Self {
        self.lang = lang;
        self
    }
}

/// Sentinel error string returned when the user cancels an active download.
pub const DOWNLOAD_CANCELLED_ERR: &str = "download_cancelled";

/// Whether an error message represents a user-initiated download cancellation.
#[must_use]
pub fn is_download_cancelled_error(message: &str) -> bool {
    let trimmed = message.trim();
    if trimmed == DOWNLOAD_CANCELLED_ERR || trimmed.contains(DOWNLOAD_CANCELLED_ERR) {
        return true;
    }
    Lang::all()
        .iter()
        .any(|&lang| trimmed.eq_ignore_ascii_case(tr(lang, "ui.dl.cancelled")))
}

/// Metadata extracted from a local media file via `ffprobe`.
#[derive(Debug, Clone, Default)]
pub struct MediaProbe {
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
    pub video_codec: String,
    pub audio_codec: String,
    pub container: String,
    pub bitrate_kbps: u32,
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
    #[serde(default)]
    pub available_qualities: Vec<VideoQualityOption>,
    #[serde(default)]
    pub subtitles: Vec<SubtitleTrack>,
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
    pub subtitles: Vec<SubtitleFile>,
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

/// Optional advanced `yt-dlp` flags for section downloads, SponsorBlock, rate limiting, and proxy.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DownloadExtraOptions {
    pub section: Option<SectionSpec>,
    pub sponsors_remove: Option<String>,
    pub sponsors_mark: Option<String>,
    pub rate_limit: Option<String>,
    pub proxy: Option<String>,
}

/// Parameters for downloading media from a social platform, direct stream, or video webpage.
#[derive(Debug, Clone)]
pub struct DownloadRequest {
    pub platform: MediaPlatform,
    pub url: String,
    pub custom_name: String,
    pub format: DownloadFormat,
    pub output_dir: PathBuf,
    pub thumb_dir: PathBuf,
    /// Optional maximum video height (e.g. `360`, `480`, `720`, `1080`, `1440`, `2160`).
    /// `None` downloads the best available quality without downscaling.
    pub max_height: Option<u32>,
    /// Optional subtitle language code to save alongside the clip (e.g. `"en"`, `"pt"`).
    pub subtitle_lang: Option<String>,
    /// Output format for downloaded subtitles (`srt`, `vtt`, `ass`, `ssa`). Defaults to `srt`.
    pub subtitle_format: Option<SubtitleFormat>,
    /// Whether the chosen subtitle track is auto-generated.
    pub subtitle_auto: bool,
    /// When true, saves only the chosen subtitle track (`--skip-download`) without media.
    pub subtitles_only: bool,
    /// Optional advanced download flags (`--section`, SponsorBlock, rate limit, proxy).
    pub extra: DownloadExtraOptions,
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
    /// 1-based parts to generate; `None` generates all of them.
    pub parts: Option<Vec<usize>>,
}

impl Split60Request {
    /// The name given for the parts, or the source file's own name when it was left empty.
    #[must_use]
    pub fn base_name_or_source(&self) -> &str {
        let typed = self.base_name.trim();
        if typed.is_empty() {
            self.input_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("reels")
        } else {
            typed
        }
    }
}

/// Maximum symlink/junction expansions when resolving an executable path.
#[cfg(any(windows, test))]
const MAX_REPARSE_HOPS: usize = 16;

/// Whether the current Windows process has `ProcessRedirectionTrustPolicy` (RedirectionGuard)
/// enforced, which blocks traversal of user-created NTFS junctions with OS error 448.
#[cfg(windows)]
fn is_redirection_trust_enforced() -> bool {
    const CURRENT_PROCESS: isize = -1;
    const PROCESS_REDIRECTION_TRUST_POLICY: i32 = 16;
    const ENFORCE_REDIRECTION_TRUST: u32 = 1;

    #[repr(C)]
    struct RedirectionTrustPolicy {
        flags: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetProcessMitigationPolicy(
            h_process: isize,
            mitigation_policy: i32,
            lp_buffer: *mut std::ffi::c_void,
            dw_length: usize,
        ) -> i32;
    }

    let mut policy = RedirectionTrustPolicy { flags: 0 };
    // SAFETY: `CURRENT_PROCESS` (-1) is the Win32 current-process pseudo-handle,
    // `PROCESS_REDIRECTION_TRUST_POLICY` (16) expects a 4-byte `PROCESS_MITIGATION_REDIRECTION_TRUST_POLICY`
    // buffer, and `policy` is a valid, aligned stack struct of that exact size.
    let ok = unsafe {
        GetProcessMitigationPolicy(
            CURRENT_PROCESS,
            PROCESS_REDIRECTION_TRUST_POLICY,
            (&raw mut policy).cast(),
            std::mem::size_of::<RedirectionTrustPolicy>(),
        )
    };
    ok != 0 && (policy.flags & ENFORCE_REDIRECTION_TRUST) != 0
}

#[cfg(any(windows, test))]
fn strip_nt_path_prefix(path: PathBuf) -> PathBuf {
    let Some(raw) = path.to_str() else {
        return path;
    };
    if let Some(rest) = raw
        .strip_prefix(r"\\?\UNC\")
        .or_else(|| raw.strip_prefix(r"\??\UNC\"))
    {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = raw
        .strip_prefix(r"\\?\")
        .or_else(|| raw.strip_prefix(r"\??\"))
    {
        return PathBuf::from(rest);
    }
    path
}

/// Resolves symlink and NTFS junction components one by one via [`std::fs::read_link`].
///
/// Unlike [`std::fs::canonicalize`], `read_link` opens each reparse point without traversing it,
/// so it still succeeds when Windows RedirectionGuard blocks junction traversal (OS error 448).
#[cfg(any(windows, test))]
fn resolve_reparse_components(path: &Path) -> PathBuf {
    use std::path::Component;

    let mut current = strip_nt_path_prefix(path.to_path_buf());
    for _ in 0..MAX_REPARSE_HOPS {
        let mut built = PathBuf::new();
        let mut expanded = false;
        let components: Vec<_> = current.components().collect();
        for (idx, comp) in components.iter().enumerate() {
            built.push(comp.as_os_str());
            if matches!(comp, Component::Normal(_))
                && let Ok(target) = std::fs::read_link(&built)
            {
                let target = strip_nt_path_prefix(target);
                let mut next = if target.is_absolute() {
                    target
                } else {
                    built
                        .parent()
                        .map_or_else(|| target.clone(), |parent| parent.join(&target))
                };
                for rest in &components[idx + 1..] {
                    next.push(rest.as_os_str());
                }
                current = next;
                expanded = true;
                break;
            }
        }
        if !expanded {
            return built;
        }
    }
    current
}

/// Parses a Scoop `.shim` sidecar (`path = ...`, optional `args = ...`) and returns the target
/// executable path when the shim does not supply extra arguments.
#[cfg(any(windows, test))]
fn parse_scoop_shim_target(content: &str, shim_dir: &Path) -> Option<PathBuf> {
    let mut target: Option<String> = None;
    let mut has_args = false;

    for raw_line in content.trim_start_matches('\u{feff}').lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let unquoted = trim_matching_quotes(value.trim());
        match key.trim().to_ascii_lowercase().as_str() {
            "path" if !unquoted.is_empty() => target = Some(unquoted.to_string()),
            "args" if !unquoted.is_empty() => has_args = true,
            _ => {}
        }
    }

    if has_args {
        return None;
    }
    let raw_target = target?;
    let path = PathBuf::from(&raw_target);
    if is_windows_or_native_absolute(&raw_target, &path) {
        Some(path)
    } else {
        Some(shim_dir.join(path))
    }
}

#[cfg(any(windows, test))]
fn is_windows_or_native_absolute(raw: &str, path: &Path) -> bool {
    let bytes = raw.as_bytes();
    let has_drive = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/');
    path.is_absolute() || has_drive || raw.starts_with(r"\\")
}

#[cfg(any(windows, test))]
fn trim_matching_quotes(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner.trim();
        }
    }
    value
}

enum ExecutableCandidate {
    Ready(PathBuf),
    #[cfg(windows)]
    BrokenShimFallback(PathBuf),
    Missing,
}

fn resolve_executable_candidate(candidate: &Path) -> ExecutableCandidate {
    #[cfg(windows)]
    {
        let is_exe = candidate
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"));
        if is_exe {
            let shim = candidate.with_extension("shim");
            if let (Some(shim_dir), Ok(content)) = (shim.parent(), std::fs::read_to_string(&shim))
                && let Some(raw_target) = parse_scoop_shim_target(&content, shim_dir)
            {
                let resolved = resolve_reparse_components(&raw_target);
                if resolved.is_file() {
                    return ExecutableCandidate::Ready(resolved);
                }
                return ExecutableCandidate::BrokenShimFallback(candidate.to_path_buf());
            }
        }
        let resolved = resolve_reparse_components(candidate);
        if resolved.is_file() {
            return ExecutableCandidate::Ready(resolved);
        }
        if candidate.is_file() {
            return ExecutableCandidate::Ready(candidate.to_path_buf());
        }
        ExecutableCandidate::Missing
    }
    #[cfg(not(windows))]
    {
        if candidate.is_file() {
            ExecutableCandidate::Ready(candidate.to_path_buf())
        } else {
            ExecutableCandidate::Missing
        }
    }
}

#[cfg(any(windows, test))]
fn is_yt_dlp_binary(path: &Path) -> bool {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .is_some_and(|stem| stem.to_ascii_lowercase().starts_with("yt-dlp"))
}

#[cfg(windows)]
fn sanitized_path_for_redirection_guard() -> Option<std::ffi::OsString> {
    let raw = std::env::var_os("PATH")?;
    let resolved: Vec<PathBuf> = std::env::split_paths(&raw)
        .map(|dir| resolve_reparse_components(&dir))
        .collect();
    std::env::join_paths(resolved).ok()
}

/// A program run in the background: no console window and no input. FFmpeg reads its standard input
/// looking for key presses, and would swallow the requests of an assistant using the stdio server.
fn new_hidden_command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
        if is_redirection_trust_enforced()
            && let Some(clean_path) = sanitized_path_for_redirection_guard()
        {
            cmd.env("PATH", clean_path);
        }
    }
    cmd
}

/// Builds a hidden `yt-dlp` command, avoiding Scoop plugin-directory junctions when Windows
/// RedirectionGuard is enforced on the current process.
fn new_ytdlp_command(yt_dlp: &Path) -> Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut cmd = new_hidden_command(yt_dlp);
    #[cfg(windows)]
    if is_redirection_trust_enforced() && is_yt_dlp_binary(yt_dlp) {
        cmd.arg("--no-plugin-dirs");
    }
    cmd
}

/// `%SystemRoot%`, where Windows keeps its own programs.
#[must_use]
pub fn windows_dir() -> PathBuf {
    std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
}

/// Path of a program that comes with the system: `relative` to `System32` on Windows, `name`
/// elsewhere. Windows resolves a bare name in the application folder first, which for a portable
/// build is usually Downloads, so system tools are addressed by their full path.
#[must_use]
pub fn system_tool(relative: &str, name: &str) -> PathBuf {
    if !cfg!(windows) {
        return PathBuf::from(name);
    }
    let path = windows_dir().join("System32").join(relative);
    if path.is_file() {
        return path;
    }
    // Older Windows 10 builds have no `curl.exe` of their own.
    find_on_path(name).unwrap_or(path)
}

/// Path of a program the user installed, looked up in `PATH` but never in the application folder or
/// the current one, even when `PATH` lists them.
#[must_use]
pub fn find_on_path(name: &str) -> Option<PathBuf> {
    let app_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    let skipped: Vec<PathBuf> = [app_dir, std::env::current_dir().ok()]
        .into_iter()
        .flatten()
        .collect();
    let path = std::env::var_os("PATH")?;
    find_in_dirs(std::env::split_paths(&path), name, &skipped)
}

fn dir_identity(dir: &Path) -> Option<PathBuf> {
    if let Ok(canon) = std::fs::canonicalize(dir) {
        return Some(canon);
    }
    #[cfg(windows)]
    {
        let resolved = resolve_reparse_components(dir);
        if resolved != dir {
            return std::fs::canonicalize(&resolved)
                .ok()
                .or_else(|| resolved.is_dir().then_some(resolved));
        }
    }
    None
}

fn find_in_dirs(
    dirs: impl IntoIterator<Item = PathBuf>,
    name: &str,
    skipped: &[PathBuf],
) -> Option<PathBuf> {
    let file_name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let skipped: Vec<PathBuf> = skipped.iter().filter_map(|dir| dir_identity(dir)).collect();
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut fallback: Option<PathBuf> = None;
    for dir in dirs {
        if !dir.is_absolute()
            || !dir_identity(&dir).is_some_and(|identity| !skipped.contains(&identity))
        {
            continue;
        }
        let candidate = dir.join(&file_name);
        match resolve_executable_candidate(&candidate) {
            ExecutableCandidate::Ready(path) => return Some(path),
            #[cfg(windows)]
            ExecutableCandidate::BrokenShimFallback(path) => {
                if fallback.is_none() {
                    fallback = Some(path);
                }
            }
            ExecutableCandidate::Missing => {}
        }
    }
    fallback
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
        lang: Lang::En,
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
        || lower.contains("sign in to view")
        || lower.contains("use --cookies")
        || lower.contains("requires authentication")
        || lower.contains("must be logged in")
        || lower.contains("members-only")
        || lower.contains("age-restricted")
        || lower.contains("confirm your age")
        || lower.contains("only available to registered users")
        || lower.contains("private community")
}

fn is_browser_cookie_lock_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("failed to decrypt with dpapi")
        || lower.contains("could not copy chrome cookie database")
        || lower.contains("cookie database")
        || (lower.contains("could not find") && lower.contains("cookie"))
}

fn is_geo_blocked_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("not available in your country")
        || lower.contains("blocked it in your country")
        || lower.contains("blocked in your country")
        || lower.contains("unavailable in your country")
        || lower.contains("not available in your region")
        || lower.contains("geo-restricted")
        || lower.contains("geo restricted")
        || lower.contains("geoblocked")
        || lower.contains("not available in your location")
}

fn is_removed_or_private_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("video unavailable")
        || lower.contains("private video")
        || lower.contains("this video is private")
        || lower.contains("has been removed")
        || lower.contains("was removed")
        || lower.contains("was deleted")
        || lower.contains("has been deleted")
        || lower.contains("no video could be found")
        || lower.contains("http error 404")
        || lower.contains("status 404")
        || lower.contains("post is unavailable")
        || lower.contains("page not found")
        || lower.contains("account has been terminated")
        || lower.contains("account associated with this video has been terminated")
        || lower.contains("does not exist")
        || lower.contains("tweet has been deleted")
        || lower.contains("account suspended")
}

fn is_unreachable_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("getaddrinfo")
        || lower.contains("failed to resolve")
        || lower.contains("unable to resolve host")
        || lower.contains("name or service not known")
        || lower.contains("temporary failure in name resolution")
        || lower.contains("could not resolve host")
        || lower.contains("network is unreachable")
        || lower.contains("connection refused")
        || lower.contains("connection reset")
        || lower.contains("timed out")
        || lower.contains("errno 11001")
}

fn is_rate_limited_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("http error 429") || lower.contains("too many requests")
}

fn is_drm_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("drm")
        || lower.contains("widevine")
        || lower.contains("playready")
        || lower.contains("fairplay")
        || lower.contains("encrypted stream")
}

fn is_duration_or_live_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("exceeds the maximum")
        || lower.contains("excede o limite")
        || lower.contains("is_live")
        || lower.contains("live event will begin")
        || lower.contains("premieres in")
}

/// Whether a user-facing download or probe error indicates that cookies/sign-in could help.
/// Used by Download screens to keep cookie controls hidden unless a link actually failed for auth.
#[must_use]
pub fn error_suggests_cookies(message: &str) -> bool {
    let lower = message.to_lowercase();
    [
        "needs an account",
        "exige uma conta",
        "requiere una cuenta",
        "cookies.txt",
        "cookie database",
        "banco de cookies",
        "base de cookies",
        "requires authentication",
        "login required",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn apply_ytdlp_auth_args(cmd: &mut Command, tools: &MediaTools) {
    if let Some(file) = tools.cookies_file.as_deref().filter(|p| p.is_file()) {
        cmd.arg("--cookies").arg(file);
    } else if let Some(browser) = tools.cookies_browser.as_deref().filter(|b| !b.is_empty()) {
        cmd.arg("--cookies-from-browser").arg(browser);
    }
}

/// Total `yt-dlp` attempts when the failure is an HTTP 403.
const HTTP_403_MAX_ATTEMPTS: u32 = 5;

/// Base pause between 403 retries; grows linearly with each attempt.
const HTTP_403_BACKOFF: Duration = Duration::from_secs(1);

fn is_http_403_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("http error 403") || lower.contains("403: forbidden")
}

fn failed_with_http_403(run: &Result<Output, String>) -> bool {
    run.as_ref().is_ok_and(|out| {
        !out.status.success() && is_http_403_error(&String::from_utf8_lossy(&out.stderr))
    })
}

/// Repeats `attempt` while `is_403` rejects its result, up to [`HTTP_403_MAX_ATTEMPTS`] in total.
fn retry_on_http_403<T>(
    backoff: Duration,
    mut attempt: impl FnMut() -> T,
    is_403: impl Fn(&T) -> bool,
) -> T {
    let mut result = attempt();
    for done in 1..HTTP_403_MAX_ATTEMPTS {
        if !is_403(&result) {
            break;
        }
        std::thread::sleep(backoff * done);
        result = attempt();
    }
    result
}

fn format_ytdlp_error(stderr: &str, lang: Lang) -> String {
    if is_drm_error(stderr) {
        return tr(lang, "err.media.drm_protected").to_string();
    }
    if is_browser_cookie_lock_error(stderr) {
        return tr(lang, "err.media.cookie_db_locked").to_string();
    }
    if is_auth_required_error(stderr) {
        return tr(lang, "err.media.needs_account").to_string();
    }
    if is_geo_blocked_error(stderr) {
        return tr(lang, "err.media.geo_blocked").to_string();
    }
    if is_removed_or_private_error(stderr) {
        return tr(lang, "err.media.removed_or_private").to_string();
    }
    if is_unreachable_error(stderr) {
        return tr(lang, "err.media.site_unreachable").to_string();
    }
    if is_rate_limited_error(stderr) {
        return tr(lang, "err.media.rate_limited").to_string();
    }
    if is_http_403_error(stderr) {
        return tr(lang, "err.media.forbidden_403").to_string();
    }
    let snippet = stderr.lines().last().unwrap_or("unknown error").trim();
    tr(lang, "err.media.query_failed").replace("{detail}", snippet)
}

/// Candidate directories holding media engines (`ffmpeg`, `ffprobe`, `yt-dlp`) bundled inside
/// DoClip desktop releases across Windows, Linux AppImage/.deb, and macOS `.app` bundles.
#[must_use]
pub fn bundled_bin_dirs_for_exe(exe: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(exe_dir) = exe.parent() {
        dirs.push(exe_dir.join("engines").join("bin"));
        if let Some(parent) = exe_dir.parent() {
            dirs.push(parent.join("engines").join("bin"));
            dirs.push(parent.join("Resources").join("engines").join("bin"));
        }
    }
    if cfg!(target_os = "linux") {
        dirs.push(PathBuf::from("/usr/lib/doclip/engines/bin"));
    }
    dirs
}

fn bundled_bin_dirs() -> Vec<PathBuf> {
    let Ok(exe) = std::env::current_exe() else {
        return Vec::new();
    };
    let resolved = std::fs::canonicalize(&exe).unwrap_or(exe);
    bundled_bin_dirs_for_exe(&resolved)
        .into_iter()
        .filter(|dir| dir.is_dir())
        .collect()
}

fn extra_ffmpeg_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![managed_bin_dir()];
    dirs.extend(bundled_bin_dirs());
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
    if cfg!(target_os = "macos") {
        // Apps opened from Finder do not get the shell's PATH, which is where Homebrew adds itself.
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"].map(PathBuf::from));
    } else if cfg!(target_os = "linux") {
        dirs.extend(["/usr/local/bin", "/usr/bin"].map(PathBuf::from));
    }
    if !cfg!(windows)
        && let Some(home) = std::env::var_os("HOME")
    {
        dirs.push(PathBuf::from(home).join(".local").join("bin"));
    }
    dirs
}

/// Verifies that a resolved `ffmpeg` binary actually starts cleanly (`ffmpeg -version`).
///
/// Catches broken Homebrew dylib links (e.g. `dyld: Library not loaded`) and non-executable files
/// before `yt-dlp` fails mid-postprocessing or leaves unmerged video/audio fragments on disk.
///
/// # Errors
/// Returns a reportable diagnostic mentioning `ffmpeg not found` / `ffmpeg failed to start`.
pub fn verify_ffmpeg_runnable(ffmpeg: &Path) -> Result<(), String> {
    match new_hidden_command(ffmpeg).arg("-version").output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => {
            let detail = String::from_utf8_lossy(&out.stderr)
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .unwrap_or("non-zero exit status")
                .to_string();
            let hint = if cfg!(target_os = "macos") {
                " Run 'brew upgrade ffmpeg' (or 'brew reinstall ffmpeg') or configure FFmpeg in Settings."
            } else {
                " Reinstall FFmpeg or configure its path in Settings."
            };
            Err(format!(
                "ERROR: Postprocessing: ffmpeg failed to start ({detail}).{hint}"
            ))
        }
        Err(err) => Err(format!(
            "ERROR: Postprocessing: ffmpeg not found or failed to start ({err}). Please install FFmpeg or configure its path in Settings."
        )),
    }
}

/// Passes `--ffmpeg-location` and enriches child `PATH` so `yt-dlp` always finds `ffmpeg` &
/// `ffprobe`, including inside Finder-launched macOS `.app` bundles with a minimal `PATH`.
fn apply_ytdlp_ffmpeg_location(cmd: &mut Command, tools: &MediaTools) {
    let mut prepend: Vec<PathBuf> = Vec::new();
    if let Some(ffmpeg_dir) = tools.ffmpeg.as_deref().and_then(Path::parent) {
        cmd.arg("--ffmpeg-location").arg(ffmpeg_dir);
        prepend.push(ffmpeg_dir.to_path_buf());
    }
    if !cfg!(windows) {
        for dir in extra_ffmpeg_dirs() {
            if dir.is_dir() && !prepend.contains(&dir) {
                prepend.push(dir);
            }
        }
    }
    if !prepend.is_empty() {
        let mut combined = prepend;
        if let Some(existing) = std::env::var_os("PATH") {
            for dir in std::env::split_paths(&existing) {
                if !combined.contains(&dir) {
                    combined.push(dir);
                }
            }
        }
        if let Ok(joined) = std::env::join_paths(combined) {
            cmd.env("PATH", joined);
        }
    }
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
    let mut search_dirs: Vec<PathBuf> = Vec::new();
    let managed = managed_bin_dir();
    if managed.is_dir() {
        search_dirs.push(managed);
    }
    for dir in bundled_bin_dirs() {
        if !search_dirs.contains(&dir) {
            search_dirs.push(dir);
        }
    }
    if let Some(raw) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&raw) {
            if !search_dirs.contains(&dir) {
                search_dirs.push(dir);
            }
        }
    }
    resolve_binary_in(preferred, names, &search_dirs, extra_dirs)
}

fn resolve_binary_in(
    preferred: &str,
    names: &[&str],
    path_dirs: &[PathBuf],
    extra_dirs: &[PathBuf],
) -> Option<PathBuf> {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut fallback: Option<PathBuf> = None;

    let trimmed = preferred.trim();
    if !trimmed.is_empty() {
        let preferred_path = PathBuf::from(trimmed);
        match resolve_executable_candidate(&preferred_path) {
            ExecutableCandidate::Ready(path) => return Some(path),
            #[cfg(windows)]
            ExecutableCandidate::BrokenShimFallback(path) => fallback = Some(path),
            ExecutableCandidate::Missing => {}
        }
    }

    for dir in path_dirs.iter().chain(extra_dirs.iter()) {
        for name in names {
            let candidate = dir.join(name);
            match resolve_executable_candidate(&candidate) {
                ExecutableCandidate::Ready(path) => return Some(path),
                #[cfg(windows)]
                ExecutableCandidate::BrokenShimFallback(path) => {
                    if fallback.is_none() {
                        fallback = Some(path);
                    }
                }
                ExecutableCandidate::Missing => {}
            }
        }
    }

    fallback
}

const YTDLP_RELEASE_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download";
const YTDLP_AUTO_UPDATE_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const YTDLP_AUTO_UPDATE_STAMP: &str = ".yt-dlp-auto-update-stamp";

/// Serializes managed `yt-dlp` installations and auto-updates across worker threads.
static YTDLP_INSTALL_LOCK: Mutex<()> = Mutex::new(());

fn ytdlp_platform_asset() -> (&'static str, &'static str) {
    if cfg!(windows) {
        ("yt-dlp.exe", "yt-dlp.exe")
    } else if cfg!(target_os = "macos") {
        ("yt-dlp", "yt-dlp_macos")
    } else {
        ("yt-dlp", "yt-dlp_linux")
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, bytes)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn fetch_yt_dlp_release_file(file: &str, output: &Path) -> Result<Vec<u8>, String> {
    let out = new_hidden_command(&system_tool("curl.exe", "curl"))
        .args(["-fsSL", "--retry", "2", "--max-time", "60"])
        .args(["--proto", "=https", "--proto-redir", "=https", "-o"])
        .arg(output)
        .arg(format!("{YTDLP_RELEASE_URL}/{file}"))
        .output()
        .map_err(|err| format!("Falha ao executar curl para baixar yt-dlp: {err}"))?;
    if !out.status.success() {
        return Err(
            "Não foi possível baixar yt-dlp automaticamente. Verifique a conexão com a internet."
                .into(),
        );
    }
    Ok(out.stdout)
}

/// Downloads the official `yt-dlp` release binary for Windows, Linux, or macOS into the managed bin directory.
/// The binary already there is only replaced by one that matches the SHA-256 published with it.
///
/// # Errors
/// Returns an error message when the download, the check or the write fails.
pub fn install_yt_dlp_windows() -> Result<PathBuf, String> {
    install_yt_dlp_into(&managed_bin_dir())
}

fn install_yt_dlp_into(bin_dir: &Path) -> Result<PathBuf, String> {
    let _guard = YTDLP_INSTALL_LOCK
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    install_yt_dlp_into_locked(bin_dir)
}

fn install_yt_dlp_into_locked(bin_dir: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(bin_dir)
        .map_err(|err| format!("Erro ao criar pasta {}: {err}", bin_dir.display()))?;

    let (file_name, asset) = ytdlp_platform_asset();
    let target = bin_dir.join(file_name);
    let staged = bin_dir.join(format!(".{file_name}.{}.part", unique_token()));

    let installed = download_verified_yt_dlp(asset, &staged, None).and_then(|()| {
        std::fs::rename(&staged, &target)
            .map_err(|err| format!("Não foi possível substituir o yt-dlp instalado: {err}"))
    });
    if let Err(err) = installed {
        let _ = std::fs::remove_file(&staged);
        return Err(err);
    }
    Ok(target)
}

fn download_verified_yt_dlp(
    asset: &str,
    dest: &Path,
    known_sha256: Option<&str>,
) -> Result<(), String> {
    let expected = match known_sha256 {
        Some(hash) => hash.to_string(),
        None => {
            let sums = fetch_yt_dlp_release_file("SHA2-256SUMS", Path::new("-"))?;
            published_sha256(&String::from_utf8_lossy(&sums), asset)
                .ok_or_else(|| format!("O yt-dlp não publicou a soma SHA-256 de {asset}."))?
        }
    };
    fetch_yt_dlp_release_file(asset, dest)?;

    let content = std::fs::read(dest).map_err(|err| format!("Erro ao ler o yt-dlp: {err}"))?;
    let actual = sha256_hex(&content);
    if actual != expected {
        return Err(
            "O yt-dlp baixado não confere com a soma SHA-256 publicada. A versão instalada foi mantida."
                .into(),
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(dest, std::fs::Permissions::from_mode(0o755))
            .map_err(|err| format!("Erro ao tornar o yt-dlp executável: {err}"))?;
    }
    Ok(())
}

/// Whether `yt_dlp` is the copy DoClip manages inside `managed_dir` (never a user-installed binary).
fn is_managed_yt_dlp_in(yt_dlp: &Path, managed_dir: &Path) -> bool {
    let Some(parent) = yt_dlp.parent() else {
        return false;
    };
    let normalize = |dir: &Path| {
        let resolved = std::fs::canonicalize(dir)
            .or_else(|_| std::path::absolute(dir))
            .unwrap_or_else(|_| dir.to_path_buf());
        if cfg!(windows) {
            PathBuf::from(resolved.to_string_lossy().to_lowercase())
        } else {
            resolved
        }
    };
    normalize(parent) == normalize(managed_dir)
}

/// Whether a `yt-dlp` failure might be fixed by updating an outdated managed `yt-dlp`.
/// Never triggers on login, duration/live limits, removed/private posts, geo-blocks, or offline errors.
fn should_auto_update_on_stderr(stderr: &str) -> bool {
    let trimmed = stderr.trim();
    !trimmed.is_empty()
        && !is_auth_required_error(trimmed)
        && !is_browser_cookie_lock_error(trimmed)
        && !is_removed_or_private_error(trimmed)
        && !is_geo_blocked_error(trimmed)
        && !is_unreachable_error(trimmed)
        && !is_duration_or_live_error(trimmed)
}

fn can_auto_update_at(stamp_path: &Path, now: SystemTime) -> bool {
    let Ok(raw) = std::fs::read_to_string(stamp_path) else {
        return true;
    };
    let Ok(last_secs) = raw.trim().parse::<u64>() else {
        return true;
    };
    let last = UNIX_EPOCH + Duration::from_secs(last_secs);
    now.duration_since(last)
        .is_ok_and(|elapsed| elapsed >= YTDLP_AUTO_UPDATE_INTERVAL)
}

fn record_auto_update_at(stamp_path: &Path, now: SystemTime) {
    let secs = now
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let _ = std::fs::write(stamp_path, secs.to_string());
}

/// Updates DoClip-managed `yt-dlp` at most once per day when a site fails for a non-auth,
/// non-length, non-removed reason. Never touches a user-installed binary.
fn try_auto_update_with<F>(
    yt_dlp: &Path,
    managed_dir: &Path,
    stderr: &str,
    now: SystemTime,
    update: F,
) -> bool
where
    F: FnOnce(&Path) -> Result<bool, String>,
{
    if !is_managed_yt_dlp_in(yt_dlp, managed_dir) || !should_auto_update_on_stderr(stderr) {
        return false;
    }
    let _guard = YTDLP_INSTALL_LOCK
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let stamp = managed_dir.join(YTDLP_AUTO_UPDATE_STAMP);
    if !can_auto_update_at(&stamp, now) {
        return false;
    }
    record_auto_update_at(&stamp, now);
    update(managed_dir).unwrap_or(false)
}

fn update_managed_yt_dlp_if_newer(bin_dir: &Path, current_bin: &Path) -> Result<bool, String> {
    let (file_name, asset) = ytdlp_platform_asset();
    let sums = fetch_yt_dlp_release_file("SHA2-256SUMS", Path::new("-"))?;
    let expected = published_sha256(&String::from_utf8_lossy(&sums), asset)
        .ok_or_else(|| format!("O yt-dlp não publicou a soma SHA-256 de {asset}."))?;
    if let Ok(existing) = std::fs::read(current_bin)
        && sha256_hex(&existing) == expected
    {
        return Ok(false);
    }
    let target = bin_dir.join(file_name);
    let staged = bin_dir.join(format!(".{file_name}.{}.part", unique_token()));
    let installed = download_verified_yt_dlp(asset, &staged, Some(&expected)).and_then(|()| {
        std::fs::rename(&staged, &target)
            .map_err(|err| format!("Não foi possível substituir o yt-dlp instalado: {err}"))
    });
    if let Err(err) = installed {
        let _ = std::fs::remove_file(&staged);
        return Err(err);
    }
    Ok(true)
}

fn maybe_auto_update_managed_yt_dlp(yt_dlp: &Path, stderr: &str) -> bool {
    let managed_dir = managed_bin_dir();
    try_auto_update_with(yt_dlp, &managed_dir, stderr, SystemTime::now(), |dir| {
        update_managed_yt_dlp_if_newer(dir, yt_dlp)
    })
}

/// The lower-case SHA-256 of `file_name` in the text of a `SHA2-256SUMS` file.
fn published_sha256(sums: &str, file_name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, name) = line.split_once(char::is_whitespace)?;
        let is_sha256 = hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit());
        (is_sha256 && name.trim().trim_start_matches('*') == file_name)
            .then(|| hash.to_ascii_lowercase())
    })
}

/// Hard byte ceiling for Reddit embed and oEmbed HTTP responses (4 MB).
const REDDIT_MAX_PAGE_BYTES: usize = 4 * 1024 * 1024;
const REDDIT_MAX_OEMBED_BYTES: usize = 256 * 1024;
const REDDIT_FETCH_TIMEOUT_SECS: u32 = 15;
const REDDIT_MAX_REDIRECTS: usize = 5;
const REDDIT_BROWSER_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Debug, Clone, PartialEq, Eq)]
enum RedditUrlKind {
    /// Direct `v.redd.it/<video_id>` link.
    DirectVideo { video_id: String },
    /// Standard or short Reddit post URL (`reddit.com/r/<sub>/comments/<id>`, `old.`, `new.`, `redd.it/<id>`).
    Post {
        subreddit: Option<String>,
        post_id: String,
    },
    /// Reddit share redirect (`reddit.com/r/<sub>/s/<code>`).
    ShortShare { https_url: String },
}

#[derive(Debug, Clone, PartialEq)]
enum RedditEmbedContent {
    NativeVideo {
        video_id: String,
        duration_secs: f64,
        width: u32,
        height: u32,
        poster_url: Option<String>,
        canonical_post_url: Option<String>,
    },
    ExternalMedia {
        platform: MediaPlatform,
        url: String,
        canonical_post_url: Option<String>,
    },
    Crosspost {
        target_url: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RedditResolveError {
    NotAPost,
    NoVideo,
    RemovedOrPrivate,
    NeedsAccount,
    PageTooLarge,
    UnsafeRedirect,
    Unreachable,
}

impl RedditResolveError {
    fn to_message(&self, lang: Lang) -> String {
        let key = match self {
            Self::NotAPost => "err.media.reddit_not_post",
            Self::NoVideo => "err.media.reddit_no_video",
            Self::RemovedOrPrivate => "err.media.removed_or_private",
            Self::NeedsAccount => "err.media.needs_account",
            Self::PageTooLarge => "err.media.reddit_page_too_large",
            Self::UnsafeRedirect => "err.media.reddit_unsafe_redirect",
            Self::Unreachable => "err.media.site_unreachable",
        };
        tr(lang, key).to_string()
    }

    const fn allow_cookie_fallback(&self) -> bool {
        matches!(self, Self::RemovedOrPrivate | Self::NeedsAccount)
    }
}

#[derive(Debug, Clone)]
struct ResolvedRedditMedia {
    target_url: String,
    title_hint: Option<String>,
    uploader_hint: Option<String>,
    duration_hint: f64,
    width_hint: u32,
    height_hint: u32,
    poster_hint: Option<String>,
    external_platform: Option<MediaPlatform>,
}

#[derive(Debug, Deserialize)]
struct RedditOembed {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    author_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PackagedMediaJson {
    #[serde(rename = "playbackMp4s", default)]
    playback_mp4s: Option<PackagedPlaybackMp4s>,
}

#[derive(Debug, Deserialize)]
struct PackagedPlaybackMp4s {
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    permutations: Vec<PackagedPermutation>,
}

#[derive(Debug, Deserialize)]
struct PackagedPermutation {
    #[serde(default)]
    source: Option<PackagedSource>,
}

#[derive(Debug, Deserialize)]
struct PackagedSource {
    #[serde(default)]
    dimensions: Option<PackagedDimensions>,
}

#[derive(Debug, Deserialize)]
struct PackagedDimensions {
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct EmbedPostEvent {
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    nsfw: Option<bool>,
}

fn is_reddit_host(host: &str) -> bool {
    let host = host.split(':').next().unwrap_or("").to_ascii_lowercase();
    host == "reddit.com"
        || host.ends_with(".reddit.com")
        || host == "redd.it"
        || host.ends_with(".redd.it")
}

fn is_reddit_media_host(host: &str) -> bool {
    let host = host.split(':').next().unwrap_or("").to_ascii_lowercase();
    host.ends_with(".redd.it") || host.ends_with(".redditmedia.com")
}

fn url_host(url: &str) -> Option<&str> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    Some(authority.split(':').next().unwrap_or(authority))
}

fn is_valid_reddit_video_id(id: &str) -> bool {
    !id.is_empty()
        && id != "link"
        && id.len() >= 4
        && id.len() <= 32
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

fn is_valid_reddit_post_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 24 && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn is_valid_subreddit(sub: &str) -> bool {
    !sub.is_empty()
        && sub.len() <= 64
        && sub
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn classify_reddit_url(raw_url: &str) -> Result<RedditUrlKind, RedditResolveError> {
    let trimmed = raw_url.trim();
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or(RedditResolveError::NotAPost)?;
    let (authority, path_and_query) = rest.split_once('/').unwrap_or((rest, ""));
    let host = authority
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if !is_reddit_host(&host) {
        return Err(RedditResolveError::NotAPost);
    }
    let path = path_and_query
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .trim_matches('/');
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    if host == "v.redd.it" {
        let Some(&first) = segments.first() else {
            return Err(RedditResolveError::NotAPost);
        };
        if !is_valid_reddit_video_id(first) {
            return Err(RedditResolveError::NoVideo);
        }
        return Ok(RedditUrlKind::DirectVideo {
            video_id: first.to_string(),
        });
    }

    if host == "redd.it" {
        let Some(&post_id) = segments.first() else {
            return Err(RedditResolveError::NotAPost);
        };
        if !is_valid_reddit_post_id(post_id) || post_id.eq_ignore_ascii_case("link") {
            return Err(RedditResolveError::NotAPost);
        }
        return Ok(RedditUrlKind::Post {
            subreddit: None,
            post_id: post_id.to_string(),
        });
    }

    // reddit.com/r/<sub>/s/<code>
    if segments.len() >= 4
        && segments[0].eq_ignore_ascii_case("r")
        && segments[2].eq_ignore_ascii_case("s")
        && is_valid_subreddit(segments[1])
        && is_valid_reddit_post_id(segments[3])
    {
        return Ok(RedditUrlKind::ShortShare {
            https_url: format!("https://www.reddit.com/r/{}/s/{}", segments[1], segments[3]),
        });
    }

    // reddit.com/r/<sub>/comments/<id>[/<slug>]
    if segments.len() >= 4
        && segments[0].eq_ignore_ascii_case("r")
        && segments[2].eq_ignore_ascii_case("comments")
        && is_valid_subreddit(segments[1])
        && is_valid_reddit_post_id(segments[3])
    {
        return Ok(RedditUrlKind::Post {
            subreddit: Some(segments[1].to_string()),
            post_id: segments[3].to_string(),
        });
    }

    // reddit.com/comments/<id>[/<slug>]
    if segments.len() >= 2
        && segments[0].eq_ignore_ascii_case("comments")
        && is_valid_reddit_post_id(segments[1])
    {
        return Ok(RedditUrlKind::Post {
            subreddit: None,
            post_id: segments[1].to_string(),
        });
    }

    Err(RedditResolveError::NotAPost)
}

/// Validates a `Location` redirect header from a Reddit share link.
/// Only `https://` URLs on Reddit hosts (or root-relative paths on the current Reddit host) pass.
fn validate_reddit_redirect(
    current_url: &str,
    location: &str,
) -> Result<String, RedditResolveError> {
    let loc = location.trim();
    if loc.is_empty() || loc.bytes().any(|b| b.is_ascii_control()) {
        return Err(RedditResolveError::UnsafeRedirect);
    }
    let resolved = if loc.starts_with('/') && !loc.starts_with("//") {
        let host = url_host(current_url).ok_or(RedditResolveError::UnsafeRedirect)?;
        if !is_reddit_host(host) {
            return Err(RedditResolveError::UnsafeRedirect);
        }
        format!("https://{host}{loc}")
    } else if loc.starts_with("https://") {
        let host = url_host(loc).ok_or(RedditResolveError::UnsafeRedirect)?;
        if !is_reddit_host(host) {
            return Err(RedditResolveError::UnsafeRedirect);
        }
        loc.to_string()
    } else {
        return Err(RedditResolveError::UnsafeRedirect);
    };
    Ok(resolved)
}

struct FetchedHttpPage {
    status: u16,
    location: Option<String>,
    body: Vec<u8>,
}

/// Fetches an `https://` URL on a Reddit host with a strict byte ceiling, timeout, and no blind redirects.
fn fetch_reddit_https(
    url: &str,
    head_only: bool,
    max_bytes: usize,
) -> Result<FetchedHttpPage, RedditResolveError> {
    if !url.starts_with("https://") {
        return Err(RedditResolveError::UnsafeRedirect);
    }
    let host = url_host(url).ok_or(RedditResolveError::UnsafeRedirect)?;
    if !is_reddit_host(host) {
        return Err(RedditResolveError::UnsafeRedirect);
    }

    let mut cmd = new_hidden_command(&system_tool("curl.exe", "curl"));
    cmd.args([
        "-sS",
        "-i",
        "--proto",
        "=https",
        "--max-time",
        &REDDIT_FETCH_TIMEOUT_SECS.to_string(),
        "-A",
        REDDIT_BROWSER_USER_AGENT,
    ]);
    if head_only {
        cmd.arg("-I");
    }
    cmd.args(["--", url])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|_| RedditResolveError::Unreachable)?;
    let mut raw = Vec::new();
    let header_headroom = 64 * 1024;
    let hard_limit = max_bytes.saturating_add(header_headroom).saturating_add(1);
    if let Some(stdout) = child.stdout.take() {
        let _ = stdout.take(hard_limit as u64).read_to_end(&mut raw);
    }
    if raw.len() >= hard_limit {
        let _ = child.kill();
        let _ = child.wait();
        return Err(RedditResolveError::PageTooLarge);
    }
    let status_res = child.wait().map_err(|_| RedditResolveError::Unreachable)?;
    if !status_res.success() && raw.is_empty() {
        return Err(RedditResolveError::Unreachable);
    }

    let (header_bytes, body_bytes) = split_http_headers_and_body(&raw);
    if body_bytes.len() > max_bytes {
        return Err(RedditResolveError::PageTooLarge);
    }
    let header_str = String::from_utf8_lossy(header_bytes);
    let status = parse_http_status(&header_str).ok_or(RedditResolveError::Unreachable)?;
    let location = parse_http_location(&header_str);

    Ok(FetchedHttpPage {
        status,
        location,
        body: body_bytes.to_vec(),
    })
}

fn split_http_headers_and_body(raw: &[u8]) -> (&[u8], &[u8]) {
    if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
        return (&raw[..pos], &raw[pos + 4..]);
    }
    if let Some(pos) = raw.windows(2).position(|w| w == b"\n\n") {
        return (&raw[..pos], &raw[pos + 2..]);
    }
    (raw, &[])
}

fn parse_http_status(headers: &str) -> Option<u16> {
    let first = headers.lines().next()?.trim();
    let mut parts = first.split_whitespace();
    let proto = parts.next()?;
    if !proto.starts_with("HTTP/") {
        return None;
    }
    parts.next()?.parse::<u16>().ok()
}

fn parse_http_location(headers: &str) -> Option<String> {
    headers.lines().skip(1).find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("location")
            .then(|| value.trim().to_string())
    })
}

fn resolve_reddit_short_share(start_url: &str) -> Result<RedditUrlKind, RedditResolveError> {
    let mut current = start_url.to_string();
    for _ in 0..REDDIT_MAX_REDIRECTS {
        let page = fetch_reddit_https(&current, true, 64 * 1024)?;
        if matches!(page.status, 301 | 302 | 303 | 307 | 308) {
            let Some(loc) = page.location else {
                return Err(RedditResolveError::UnsafeRedirect);
            };
            current = validate_reddit_redirect(&current, &loc)?;
            let kind = classify_reddit_url(&current)?;
            if !matches!(kind, RedditUrlKind::ShortShare { .. }) {
                return Ok(kind);
            }
            continue;
        }
        return match page.status {
            404 | 410 => Err(RedditResolveError::RemovedOrPrivate),
            401 | 403 => Err(RedditResolveError::NeedsAccount),
            _ => classify_reddit_url(&current),
        };
    }
    Err(RedditResolveError::UnsafeRedirect)
}

fn decode_html_entities(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        if let Some(semi) = rest.find(';') {
            let entity = &rest[1..semi];
            let decoded = match entity {
                "quot" => Some('"'),
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "apos" | "#39" | "#x27" | "#X27" => Some('\''),
                "#x2F" | "#x2f" | "#47" => Some('/'),
                _ => None,
            };
            if let Some(ch) = decoded {
                out.push(ch);
                rest = &rest[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

fn extract_html_attr(tag_slice: &str, attr_name: &str) -> Option<String> {
    let needle = format!("{attr_name}=\"");
    let start = tag_slice.find(&needle)? + needle.len();
    let tail = &tag_slice[start..];
    let end = tail.find('"')?;
    Some(decode_html_entities(&tail[..end]))
}

fn extract_v_redd_it_id(text: &str) -> Option<String> {
    let mut rest = text;
    while let Some(pos) = rest.find("v.redd.it/") {
        rest = &rest[pos + "v.redd.it/".len()..];
        let seg_end = rest
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
            .unwrap_or(rest.len());
        let candidate = &rest[..seg_end];
        if is_valid_reddit_video_id(candidate) {
            return Some(candidate.to_string());
        }
    }
    None
}

fn extract_packaged_media_meta(html: &str) -> (f64, u32, u32) {
    let Some(raw_json) = extract_html_attr(html, "packaged-media-json") else {
        return (0.0, 0, 0);
    };
    let Ok(parsed) = serde_json::from_str::<PackagedMediaJson>(&raw_json) else {
        return (0.0, 0, 0);
    };
    let Some(mp4s) = parsed.playback_mp4s else {
        return (0.0, 0, 0);
    };
    let duration = mp4s.duration.unwrap_or(0.0);
    let mut best_w = 0u32;
    let mut best_h = 0u32;
    for perm in mp4s.permutations {
        if let Some(dims) = perm.source.and_then(|s| s.dimensions) {
            let w = dims.width.unwrap_or(0);
            let h = dims.height.unwrap_or(0);
            if u64::from(w) * u64::from(h) > u64::from(best_w) * u64::from(best_h) {
                best_w = w;
                best_h = h;
            }
        }
    }
    (duration, best_w, best_h)
}

fn extract_canonical_reddit_post_url(html: &str) -> Option<String> {
    let needle = "https://www.reddit.com/r/";
    let mut rest = html;
    while let Some(pos) = rest.find(needle) {
        let slice = &rest[pos..];
        let end = slice
            .find(['"', '\'', '<', '>', ' ', '\n', '\r'])
            .unwrap_or(slice.len());
        let raw = decode_html_entities(&slice[..end]);
        let clean = raw.split(['?', '#']).next().unwrap_or(&raw);
        if matches!(classify_reddit_url(clean), Ok(RedditUrlKind::Post { .. })) {
            return Some(clean.to_string());
        }
        rest = &rest[pos + needle.len()..];
    }
    None
}

fn extract_embed_post_event(html: &str) -> Option<EmbedPostEvent> {
    for needle in ["&quot;post&quot;:{", "\"post\":{"] {
        let Some(start) = html.find(needle) else {
            continue;
        };
        let obj_start = start + needle.len() - 1;
        let tail = &html[obj_start..];
        let Some(end) = tail.find('}') else {
            continue;
        };
        let decoded = decode_html_entities(&tail[..=end]);
        if let Ok(event) = serde_json::from_str::<EmbedPostEvent>(&decoded) {
            return Some(event);
        }
    }
    None
}

fn extract_reddit_poster_url(html: &str) -> Option<String> {
    let player_start = html.find("<shreddit-player")?;
    let player_slice = &html[player_start..];
    let tag_end = player_slice.find('>')?;
    let poster = extract_html_attr(&player_slice[..tag_end], "poster")?;
    if poster.starts_with("https://") && url_host(&poster).is_some_and(is_reddit_media_host) {
        Some(poster)
    } else {
        None
    }
}

/// Parses the HTML of `https://embed.reddit.com/...` as untrusted data.
fn parse_reddit_embed_html(
    html: &str,
    current_post_id: Option<&str>,
) -> Result<RedditEmbedContent, RedditResolveError> {
    if html.len() > REDDIT_MAX_PAGE_BYTES {
        return Err(RedditResolveError::PageTooLarge);
    }
    if html.contains("pageType=page_not_found") {
        return Err(RedditResolveError::RemovedOrPrivate);
    }

    let canonical_post_url = extract_canonical_reddit_post_url(html);

    // 1. Prefer the `<shreddit-player ...>` tag's `src`, then fall back to scanning the page.
    let player_video_id = html.find("<shreddit-player").and_then(|start| {
        let tail = &html[start..];
        let tag_end = tail.find('>')?;
        extract_html_attr(&tail[..tag_end], "src").and_then(|src| extract_v_redd_it_id(&src))
    });
    if let Some(video_id) = player_video_id.or_else(|| extract_v_redd_it_id(html)) {
        let (duration_secs, width, height) = extract_packaged_media_meta(html);
        let poster_url = extract_reddit_poster_url(html);
        return Ok(RedditEmbedContent::NativeVideo {
            video_id,
            duration_secs,
            width,
            height,
            poster_url,
            canonical_post_url,
        });
    }

    // 2. Inspect embedded post metadata for external video links, crossposts, or removed posts.
    let post_event = extract_embed_post_event(html);
    let candidate_url = post_event
        .as_ref()
        .and_then(|ev| ev.url.clone())
        .or_else(|| extract_html_attr(html, "content-href"));

    if let Some(post_url) = candidate_url {
        let trimmed = post_url.trim();
        if trimmed.ends_with("/undefined") {
            return Err(RedditResolveError::RemovedOrPrivate);
        }
        if let Some(platform) = MediaPlatform::detect_from_url(trimmed) {
            if platform != MediaPlatform::Reddit {
                return Ok(RedditEmbedContent::ExternalMedia {
                    platform,
                    url: trimmed.to_string(),
                    canonical_post_url,
                });
            }
            if let Ok(RedditUrlKind::Post { post_id, .. }) = classify_reddit_url(trimmed)
                && current_post_id.is_none_or(|cur| !cur.eq_ignore_ascii_case(&post_id))
            {
                return Ok(RedditEmbedContent::Crosspost {
                    target_url: trimmed.to_string(),
                });
            }
        }
    }

    let lower = html.to_ascii_lowercase();
    if lower.contains("this post was removed")
        || lower.contains("this post was deleted")
        || lower.contains("sorry, this post has been removed")
        || lower.contains("private community")
        || lower.contains("content is private")
    {
        return Err(RedditResolveError::RemovedOrPrivate);
    }
    if post_event.and_then(|ev| ev.nsfw) == Some(true)
        && (lower.contains("must be 18") || lower.contains("over 18"))
    {
        return Err(RedditResolveError::NeedsAccount);
    }

    Err(RedditResolveError::NoVideo)
}

fn percent_encode_query_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        let unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn fetch_reddit_oembed(post_url: &str) -> Option<RedditOembed> {
    if !post_url.starts_with("https://") || !url_host(post_url).is_some_and(is_reddit_host) {
        return None;
    }
    let endpoint = format!(
        "https://www.reddit.com/oembed?url={}",
        percent_encode_query_value(post_url)
    );
    let page = fetch_reddit_https(&endpoint, false, REDDIT_MAX_OEMBED_BYTES).ok()?;
    if page.status != 200 {
        return None;
    }
    serde_json::from_slice(&page.body).ok()
}

fn resolve_reddit_url(raw_url: &str) -> Result<ResolvedRedditMedia, RedditResolveError> {
    let kind = match classify_reddit_url(raw_url)? {
        RedditUrlKind::ShortShare { https_url } => resolve_reddit_short_share(&https_url)?,
        other => other,
    };

    match kind {
        RedditUrlKind::DirectVideo { video_id } => Ok(ResolvedRedditMedia {
            target_url: format!("https://v.redd.it/{video_id}/HLSPlaylist.m3u8"),
            title_hint: None,
            uploader_hint: None,
            duration_hint: 0.0,
            width_hint: 0,
            height_hint: 0,
            poster_hint: None,
            external_platform: None,
        }),
        RedditUrlKind::Post { subreddit, post_id } => {
            resolve_reddit_post_embed(subreddit.as_deref(), &post_id, true)
        }
        RedditUrlKind::ShortShare { .. } => Err(RedditResolveError::UnsafeRedirect),
    }
}

fn resolve_reddit_post_embed(
    subreddit: Option<&str>,
    post_id: &str,
    allow_crosspost_hop: bool,
) -> Result<ResolvedRedditMedia, RedditResolveError> {
    let sub = subreddit.unwrap_or("reddit");
    let embed_url = format!("https://embed.reddit.com/r/{sub}/comments/{post_id}/");
    let page = fetch_reddit_https(&embed_url, false, REDDIT_MAX_PAGE_BYTES)?;
    match page.status {
        200 => {}
        404 | 410 => return Err(RedditResolveError::RemovedOrPrivate),
        401 | 403 => return Err(RedditResolveError::NeedsAccount),
        _ => return Err(RedditResolveError::Unreachable),
    }
    let html = String::from_utf8_lossy(&page.body);
    let content = parse_reddit_embed_html(&html, Some(post_id))?;
    match content {
        RedditEmbedContent::NativeVideo {
            video_id,
            duration_secs,
            width,
            height,
            poster_url,
            canonical_post_url,
        } => {
            let oembed_url = canonical_post_url
                .unwrap_or_else(|| format!("https://www.reddit.com/r/{sub}/comments/{post_id}/"));
            let oembed = fetch_reddit_oembed(&oembed_url);
            let title_hint = oembed
                .as_ref()
                .and_then(|o| o.title.as_deref())
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string);
            let uploader_hint = oembed
                .as_ref()
                .and_then(|o| o.author_name.as_deref())
                .map(str::trim)
                .filter(|a| !a.is_empty())
                .map(str::to_string);
            Ok(ResolvedRedditMedia {
                target_url: format!("https://v.redd.it/{video_id}/HLSPlaylist.m3u8"),
                title_hint,
                uploader_hint,
                duration_hint: duration_secs,
                width_hint: width,
                height_hint: height,
                poster_hint: poster_url,
                external_platform: None,
            })
        }
        RedditEmbedContent::ExternalMedia {
            platform,
            url,
            canonical_post_url,
        } => {
            let valid_ext_url = platform
                .validate_url(&url)
                .map_err(|_| RedditResolveError::NoVideo)?;
            let oembed_url = canonical_post_url
                .unwrap_or_else(|| format!("https://www.reddit.com/r/{sub}/comments/{post_id}/"));
            let oembed = fetch_reddit_oembed(&oembed_url);
            let title_hint = oembed
                .as_ref()
                .and_then(|o| o.title.as_deref())
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string);
            Ok(ResolvedRedditMedia {
                target_url: valid_ext_url,
                title_hint,
                uploader_hint: None,
                duration_hint: 0.0,
                width_hint: 0,
                height_hint: 0,
                poster_hint: None,
                external_platform: Some(platform),
            })
        }
        RedditEmbedContent::Crosspost { target_url } => {
            if !allow_crosspost_hop {
                return Err(RedditResolveError::NoVideo);
            }
            match classify_reddit_url(&target_url)? {
                RedditUrlKind::Post {
                    subreddit: next_sub,
                    post_id: next_id,
                } => resolve_reddit_post_embed(next_sub.as_deref(), &next_id, false),
                RedditUrlKind::DirectVideo { video_id } => Ok(ResolvedRedditMedia {
                    target_url: format!("https://v.redd.it/{video_id}/HLSPlaylist.m3u8"),
                    title_hint: None,
                    uploader_hint: None,
                    duration_hint: 0.0,
                    width_hint: 0,
                    height_hint: 0,
                    poster_hint: None,
                    external_platform: None,
                }),
                RedditUrlKind::ShortShare { .. } => Err(RedditResolveError::NoVideo),
            }
        }
    }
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
    codec_name: Option<String>,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
}

#[derive(Default, Deserialize)]
struct FfprobeFormat {
    #[serde(default)]
    format_name: Option<String>,
    #[serde(default)]
    duration: Option<String>,
    #[serde(default)]
    size: Option<String>,
    #[serde(default)]
    bit_rate: Option<String>,
}

/// Inspects a local media file using `ffprobe` (duration, resolution, size, codecs, container, bitrate).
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
            size_bytes: fs_size,
            ..MediaProbe::default()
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
    let audio_stream = parsed.streams.iter().find(|s| s.codec_type == "audio");
    let width = video_stream.and_then(|s| s.width).unwrap_or(0);
    let height = video_stream.and_then(|s| s.height).unwrap_or(0);
    let video_codec = video_stream
        .and_then(|s| s.codec_name.clone())
        .unwrap_or_default();
    let audio_codec = audio_stream
        .and_then(|s| s.codec_name.clone())
        .unwrap_or_default();
    let container = parsed
        .format
        .format_name
        .as_deref()
        .and_then(|s| s.split(',').next())
        .unwrap_or("")
        .to_string();
    let bitrate_kbps = parsed
        .format
        .bit_rate
        .as_deref()
        .and_then(|s| s.parse::<u64>().ok())
        .map_or(0, |bps| u32::try_from(bps / 1000).unwrap_or(u32::MAX));

    Ok(MediaProbe {
        duration_secs,
        width,
        height,
        size_bytes,
        video_codec,
        audio_codec,
        container,
        bitrate_kbps,
    })
}

#[derive(Deserialize)]
struct YtDlpFormat {
    #[serde(default)]
    height: Option<u32>,
    #[serde(default)]
    vcodec: Option<String>,
    #[serde(default)]
    acodec: Option<String>,
    #[serde(default)]
    filesize: Option<u64>,
    #[serde(default)]
    filesize_approx: Option<u64>,
    #[serde(default)]
    tbr: Option<f64>,
}

#[derive(Deserialize)]
struct YtDlpSubEntry {
    #[serde(default)]
    name: Option<String>,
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
    #[serde(default)]
    is_live: Option<bool>,
    #[serde(default)]
    live_status: Option<String>,
    #[serde(default)]
    formats: Vec<YtDlpFormat>,
    #[serde(default)]
    subtitles: BTreeMap<String, Vec<YtDlpSubEntry>>,
    #[serde(default)]
    automatic_captions: BTreeMap<String, Vec<YtDlpSubEntry>>,
}

/// Maps a probed stream height onto the closest DoClip standard quality tier.
fn map_height_to_standard_tier(height: u32) -> Option<u32> {
    if height >= 2000 {
        Some(2160)
    } else if height >= 1300 {
        Some(1440)
    } else if height >= 960 {
        Some(1080)
    } else if height >= 640 {
        Some(720)
    } else if height >= 420 {
        Some(480)
    } else if height >= 300 {
        Some(360)
    } else {
        None
    }
}

/// Extracts selectable video qualities present in `yt-dlp --dump-json`, sorted highest first.
fn extract_available_qualities(
    formats: &[YtDlpFormat],
    fallback_height: u32,
    duration_secs: f64,
) -> Vec<VideoQualityOption> {
    let best_audio_bytes = formats
        .iter()
        .filter(|f| {
            f.vcodec.as_deref() == Some("none") && f.acodec.as_deref().is_some_and(|a| a != "none")
        })
        .filter_map(|f| {
            f.filesize.or(f.filesize_approx).or_else(|| {
                let tbr = f.tbr?;
                (duration_secs > 0.0 && tbr > 0.0)
                    .then_some((tbr * 1000.0 / 8.0 * duration_secs) as u64)
            })
        })
        .max()
        .unwrap_or(0);

    let mut by_tier: BTreeMap<u32, Option<u64>> = BTreeMap::new();
    for fmt in formats {
        let Some(h) = fmt.height.filter(|&h| h > 0) else {
            continue;
        };
        if fmt.vcodec.as_deref() == Some("none") {
            continue;
        }
        let Some(tier) = map_height_to_standard_tier(h) else {
            continue;
        };
        let video_only = fmt.acodec.as_deref() == Some("none");
        let stream_bytes = fmt.filesize.or(fmt.filesize_approx).or_else(|| {
            let tbr = fmt.tbr?;
            (duration_secs > 0.0 && tbr > 0.0)
                .then_some((tbr * 1000.0 / 8.0 * duration_secs) as u64)
        });
        let est = stream_bytes.map(|b| {
            if video_only {
                b.saturating_add(best_audio_bytes)
            } else {
                b
            }
        });
        let entry = by_tier.entry(tier).or_insert(None);
        if let Some(bytes) = est {
            *entry = Some(entry.map_or(bytes, |prev| prev.max(bytes)));
        }
    }

    if by_tier.is_empty()
        && let Some(tier) = map_height_to_standard_tier(fallback_height)
    {
        by_tier.insert(tier, None);
    }

    STANDARD_VIDEO_HEIGHTS
        .iter()
        .rev()
        .filter_map(|&tier| {
            by_tier.get(&tier).map(|&probed_bytes| {
                let mut option = VideoQualityOption {
                    height: tier,
                    label: format!("{tier}p"),
                    estimated_bytes: probed_bytes,
                };
                if option.estimated_bytes.is_none() {
                    option.estimated_bytes =
                        crate::domain::estimate_video_quality_bytes(duration_secs, &option);
                }
                option
            })
        })
        .collect()
}

const PRIMARY_AUTO_SUB_LANGS: &[&str] = &[
    "en", "en-us", "en-gb", "en-orig", "pt", "pt-br", "pt-pt", "es", "es-419", "fr", "de", "it",
    "ja", "ko", "zh", "zh-hans", "zh-hant", "ru",
];

fn is_valid_sub_lang_code(lang: &str) -> bool {
    !lang.is_empty()
        && lang.len() <= 24
        && lang != "live_chat"
        && lang
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Extracts manual subtitles first, followed by primary auto-generated captions.
fn extract_subtitle_tracks(parsed: &YtDlpJson) -> Vec<SubtitleTrack> {
    let mut tracks = Vec::new();
    let mut seen_lower = std::collections::HashSet::new();

    for (lang, entries) in &parsed.subtitles {
        if !is_valid_sub_lang_code(lang) {
            continue;
        }
        let label = entries
            .iter()
            .find_map(|e| e.name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
            .unwrap_or(lang)
            .to_string();
        seen_lower.insert(lang.to_ascii_lowercase());
        tracks.push(SubtitleTrack {
            lang: lang.clone(),
            label,
            auto_generated: false,
        });
    }

    for (lang, entries) in &parsed.automatic_captions {
        if !is_valid_sub_lang_code(lang) {
            continue;
        }
        let lower = lang.to_ascii_lowercase();
        if seen_lower.contains(&lower) {
            continue;
        }
        let keep = parsed.automatic_captions.len() <= 20
            || PRIMARY_AUTO_SUB_LANGS.contains(&lower.as_str())
            || lower.ends_with("-orig");
        if !keep {
            continue;
        }
        let base_label = entries
            .iter()
            .find_map(|e| e.name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
            .unwrap_or(lang);
        seen_lower.insert(lower);
        tracks.push(SubtitleTrack {
            lang: lang.clone(),
            label: format!("{base_label} (auto)"),
            auto_generated: true,
        });
    }

    tracks
}

/// Refuses streams that are live or scheduled: they have no end, so a download would only stop
/// when the disk is full. A missing duration is no sign of one, as some Reddit and X clips lack it.
fn ensure_not_live(probe: &YtDlpJson) -> Result<(), String> {
    let live = probe.is_live == Some(true)
        || matches!(
            probe.live_status.as_deref(),
            Some("is_live" | "is_upcoming")
        );
    if live {
        return Err(
            "Transmissão ao vivo ou agendada não tem duração definida e excede o limite de 3 horas. Tente de novo quando a gravação estiver disponível."
                .into(),
        );
    }
    Ok(())
}

/// Runs `attempt` without cookies first; only retries with configured cookies when the anonymous
/// attempt fails for authentication.
fn run_cookies_last<T, E>(
    has_cookies: bool,
    mut attempt: impl FnMut(bool) -> Result<T, E>,
    needs_cookies: impl Fn(&T) -> bool,
) -> Result<T, E> {
    let first = attempt(false)?;
    if has_cookies && needs_cookies(&first) {
        return attempt(true);
    }
    Ok(first)
}

/// Asks `yt-dlp` about `url` without downloading it, repeating a refused request, trying without
/// cookies first, updating DoClip-managed `yt-dlp` at most once per day on site failures, and using
/// configured cookies only as a last resort.
fn query_ytdlp(
    tools: &MediaTools,
    yt_dlp: &Path,
    url: &str,
    query: &[&str],
) -> Result<Output, String> {
    query_ytdlp_with_mode(tools, yt_dlp, url, query, false)
}

fn query_ytdlp_with_mode(
    tools: &MediaTools,
    yt_dlp: &Path,
    url: &str,
    query: &[&str],
    force_cookies: bool,
) -> Result<Output, String> {
    let run_once = |with_cookies: bool| -> Result<Output, String> {
        let mut cmd = new_ytdlp_command(yt_dlp);
        if with_cookies {
            apply_ytdlp_auth_args(&mut cmd, tools);
        }
        apply_ytdlp_ffmpeg_location(&mut cmd, tools);
        cmd.args(YTDLP_UTF8_OUTPUT)
            .args(query)
            .args(["--no-warnings", "--", url])
            .output()
            .map_err(|err| format!("Falha ao executar yt-dlp/youtube-dl: {err}"))
    };
    let run_with_retries = || -> Result<Output, String> {
        retry_on_http_403(
            HTTP_403_BACKOFF,
            || {
                if force_cookies {
                    run_once(true)
                } else {
                    run_cookies_last(has_configured_cookies(tools), run_once, |out| {
                        !out.status.success()
                            && is_auth_required_error(&String::from_utf8_lossy(&out.stderr))
                    })
                }
            },
            failed_with_http_403,
        )
    };
    let output = run_with_retries()?;
    if !output.status.success()
        && maybe_auto_update_managed_yt_dlp(yt_dlp, &String::from_utf8_lossy(&output.stderr))
    {
        return run_with_retries();
    }
    Ok(output)
}

/// What a YouTube playlist or channel address holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Collection {
    pub title: String,
    /// The channel it belongs to; the title when the site names none.
    pub owner: String,
    pub items: CollectionItems,
    /// Entries that cannot be downloaded: private, deleted or without a title.
    pub unavailable: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CollectionItems {
    /// A single playlist.
    Videos(Vec<ListedVideo>),
    /// The playlists page of a channel, or the tabs of the channel itself.
    Playlists(Vec<ListedPlaylist>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ListedVideo {
    pub id: String,
    pub url: String,
    pub title: String,
    /// Zero when the listing does not say.
    pub duration_secs: f64,
    pub is_live: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ListedPlaylist {
    pub title: String,
    pub url: String,
    /// The videos, when the listing of the channel already brought them.
    pub videos: Option<PlaylistVideos>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlaylistVideos {
    pub videos: Vec<ListedVideo>,
    pub unavailable: usize,
}

/// One node of `yt-dlp --flat-playlist -J`: the listing itself or one of its entries.
#[derive(Default, Deserialize)]
struct FlatEntry {
    #[serde(default)]
    ie_key: Option<String>,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    webpage_url: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    uploader: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    is_live: Option<bool>,
    #[serde(default)]
    live_status: Option<String>,
    #[serde(default)]
    entries: Option<Vec<Option<FlatEntry>>>,
}

impl FlatEntry {
    /// `None` for an entry YouTube only shows the place of.
    fn usable_title(&self) -> Option<String> {
        self.title
            .as_deref()
            .map(str::trim)
            .filter(|title| !matches!(*title, "" | "[Private video]" | "[Deleted video]"))
            .map(str::to_string)
    }

    fn address(&self) -> Option<String> {
        self.url.clone().or_else(|| self.webpage_url.clone())
    }
}

fn listed_videos(entries: Vec<FlatEntry>) -> PlaylistVideos {
    let mut listed = PlaylistVideos::default();
    for entry in entries {
        let (Some(title), Some(id)) = (entry.usable_title(), entry.id.clone()) else {
            listed.unavailable += 1;
            continue;
        };
        let url = entry
            .address()
            .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={id}"));
        let is_live = entry.is_live == Some(true)
            || matches!(
                entry.live_status.as_deref(),
                Some("is_live" | "is_upcoming")
            );
        listed.videos.push(ListedVideo {
            id,
            url,
            title,
            duration_secs: entry.duration.unwrap_or(0.0),
            is_live,
        });
    }
    listed
}

/// Tells the three shapes apart by the entries and not by the address: tabs carry their own
/// entries, and the entries of a playlists page point to other listings.
fn parse_collection(json: &[u8]) -> Result<Collection, String> {
    let root: FlatEntry = serde_json::from_slice(json)
        .map_err(|err| format!("Lista inválida retornada pelo yt-dlp: {err}"))?;
    let Some(entries) = root.entries else {
        return Err("Este link é de um único vídeo, não de uma playlist ou canal.".into());
    };
    let entries: Vec<FlatEntry> = entries.into_iter().flatten().collect();
    let title = root.title.unwrap_or_else(|| "playlist".into());
    let owner = root
        .channel
        .or(root.uploader)
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| title.clone());

    let has_tabs = entries.iter().any(|entry| entry.entries.is_some());
    let has_playlists = entries
        .iter()
        .any(|entry| entry.ie_key.as_deref() == Some("YoutubeTab"));
    let mut unavailable = 0;
    let items = if has_tabs || has_playlists {
        let mut playlists = Vec::new();
        for entry in entries {
            let (Some(title), Some(url)) = (entry.usable_title(), entry.address()) else {
                unavailable += 1;
                continue;
            };
            let videos = entry
                .entries
                .map(|videos| listed_videos(videos.into_iter().flatten().collect()));
            playlists.push(ListedPlaylist { title, url, videos });
        }
        CollectionItems::Playlists(playlists)
    } else {
        let listed = listed_videos(entries);
        unavailable = listed.unavailable;
        CollectionItems::Videos(listed.videos)
    };
    Ok(Collection {
        title,
        owner,
        items,
        unavailable,
    })
}

/// Lists a playlist, channel, album, or set from any supported remote platform without downloading.
///
/// # Errors
/// Returns a Portuguese error when the address is invalid/blocked, `yt-dlp` is missing or fails, or
/// the address is of a single video.
pub fn list_collection(tools: &MediaTools, url: &str) -> Result<Collection, String> {
    let platform = MediaPlatform::detect_from_url(url).ok_or_else(|| {
        "Informe um link público https:// válido de playlist ou canal.".to_string()
    })?;
    let url = platform.validate_url(url)?;
    let yt_dlp = tools.yt_dlp.as_deref().ok_or_else(|| {
        "yt-dlp / youtube-dl não encontrado. Instale via botão 'Instalar yt-dlp' nas Configurações."
            .to_string()
    })?;
    let output = query_ytdlp(tools, yt_dlp, &url, &["--flat-playlist", "-J"])?;
    if !output.status.success() {
        return Err(format_ytdlp_error(
            &String::from_utf8_lossy(&output.stderr),
            tools.lang,
        ));
    }
    parse_collection(&output.stdout)
}

/// The id of the video a YouTube address points to, whatever the form of the address.
#[must_use]
pub fn youtube_video_id(url: &str) -> Option<String> {
    let url = MediaPlatform::YouTube.validate_url(url).ok()?;
    let (_, rest) = url.split_once("://")?;
    let (host, path) = rest.split_once('/')?;
    let path = path.split('#').next()?;
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    let id = if host.eq_ignore_ascii_case("youtu.be") {
        path.split('/').next()
    } else {
        match path.split_once('/') {
            Some(("shorts" | "embed" | "live" | "v", id)) => id.split('/').next(),
            _ if path == "watch" => query.split('&').find_map(|pair| pair.strip_prefix("v=")),
            _ => None,
        }
    }?;
    let valid = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
    valid.then(|| id.to_string())
}

/// Probes remote video metadata via `yt-dlp --dump-json` and enforces the 2-hour ceiling.
///
/// # Errors
/// Returns a Portuguese error if `yt-dlp`/`youtube-dl` is unavailable, URL fails, or duration > 2 hours.
pub fn probe_remote_url(tools: &MediaTools, url: &str) -> Result<RemoteProbe, String> {
    probe_remote_url_with_thumb(tools, url, None)
}

/// Probes remote video metadata and optionally downloads its preview thumbnail into `thumb_dir`.
///
/// # Errors
/// Returns a localized error if `yt-dlp`/`youtube-dl` is unavailable, URL fails, or duration > 2 hours.
pub fn probe_remote_url_with_thumb(
    tools: &MediaTools,
    url: &str,
    thumb_dir: Option<&Path>,
) -> Result<RemoteProbe, String> {
    let yt_dlp = tools.yt_dlp.as_deref().ok_or_else(|| {
        "yt-dlp / youtube-dl não encontrado. Clique em 'Instalar yt-dlp' nas Configurações ou instale no PATH."
            .to_string()
    })?;

    if MediaPlatform::Reddit.validate_url(url).is_ok() {
        match resolve_reddit_url(url) {
            Ok(resolved) => {
                return probe_resolved_media(tools, yt_dlp, &resolved, thumb_dir);
            }
            Err(err) if err.allow_cookie_fallback() && has_configured_cookies(tools) => {
                // Public embed failed for a private/restricted post: cookies are the last resort.
                return probe_ytdlp_url(tools, yt_dlp, url, thumb_dir, true);
            }
            Err(err) => return Err(err.to_message(tools.lang)),
        }
    }

    probe_ytdlp_url(tools, yt_dlp, url, thumb_dir, false)
}

fn probe_resolved_media(
    tools: &MediaTools,
    yt_dlp: &Path,
    resolved: &ResolvedRedditMedia,
    thumb_dir: Option<&Path>,
) -> Result<RemoteProbe, String> {
    let mut probe = match probe_ytdlp_url(tools, yt_dlp, &resolved.target_url, thumb_dir, false) {
        Ok(probe) => probe,
        Err(err) => {
            if let Some(ext) = resolved.external_platform {
                return Err(tr(tools.lang, "err.media.external_failed")
                    .replace("{site}", ext.display_name())
                    .replace("{detail}", &err));
            }
            return Err(err);
        }
    };

    if let Some(title_hint) = resolved.title_hint.as_deref()
        && (probe.title.trim().is_empty()
            || probe.title.eq_ignore_ascii_case("hlsplaylist")
            || probe.title.eq_ignore_ascii_case("video"))
    {
        probe.title = title_hint.to_string();
    }
    if probe.duration_secs <= 0.0 && resolved.duration_hint > 0.0 {
        validate_duration(resolved.duration_hint)?;
        probe.duration_secs = resolved.duration_hint;
    }
    if probe.width == 0 && resolved.width_hint > 0 {
        probe.width = resolved.width_hint;
    }
    if probe.height == 0 && resolved.height_hint > 0 {
        probe.height = resolved.height_hint;
    }
    if let Some(ext) = resolved.external_platform {
        let site = ext.display_name();
        if probe.uploader.trim().is_empty() {
            probe.uploader = site.to_string();
        } else if !probe
            .uploader
            .to_ascii_lowercase()
            .contains(&site.to_ascii_lowercase())
        {
            probe.uploader = format!("{} · {site}", probe.uploader);
        }
    } else if probe.uploader.trim().is_empty()
        && let Some(author) = resolved.uploader_hint.as_deref()
    {
        probe.uploader = author.to_string();
    }
    if probe.local_thumbnail.is_none()
        && let Some(dir) = thumb_dir
        && let Some(poster) = resolved.poster_hint.as_deref()
    {
        probe.thumbnail_url = poster.to_string();
        probe.local_thumbnail = download_preview_thumbnail(poster, dir, tools.ffmpeg.as_deref());
    }

    Ok(probe)
}

fn probe_ytdlp_url(
    tools: &MediaTools,
    yt_dlp: &Path,
    url: &str,
    thumb_dir: Option<&Path>,
    force_cookies: bool,
) -> Result<RemoteProbe, String> {
    let output = query_ytdlp_with_mode(
        tools,
        yt_dlp,
        url,
        &["--dump-json", "--no-playlist"],
        force_cookies,
    )?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format_ytdlp_error(&stderr, tools.lang));
    }

    let first_line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap_or("")
        .to_string();
    let parsed: YtDlpJson = serde_json::from_str(&first_line)
        .map_err(|err| format!("Metadados inválidos retornados pelo downloader: {err}"))?;

    ensure_not_live(&parsed)?;
    let duration_secs = parsed.duration.unwrap_or(0.0);
    if duration_secs > 0.0 {
        validate_duration(duration_secs)?;
    }

    let height = parsed.height.unwrap_or(0);
    let available_qualities = extract_available_qualities(&parsed.formats, height, duration_secs);
    let subtitles = extract_subtitle_tracks(&parsed);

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
        height,
        thumbnail_url,
        uploader: parsed.uploader.unwrap_or_default(),
        local_thumbnail,
        available_qualities,
        subtitles,
    })
}

const PREVIEW_PREFIX: &str = "remote_preview_";

/// Work files older than this belong to an operation that ended long ago.
const WORK_FILE_MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);

/// Deletes the files of `dir` whose name starts with `prefix` and that are too old to be in use.
fn remove_old_files(dir: &Path, prefix: &str, now: SystemTime) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let matches = entry.file_name().to_string_lossy().starts_with(prefix);
        let expired = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .is_ok_and(|modified| {
                now.duration_since(modified)
                    .is_ok_and(|age| age > WORK_FILE_MAX_AGE)
            });
        if matches && expired {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn download_preview_thumbnail(
    url: &str,
    thumb_dir: &Path,
    ffmpeg: Option<&Path>,
) -> Option<PathBuf> {
    let _ = std::fs::create_dir_all(thumb_dir);
    let token = unique_token();
    let raw_file = thumb_dir.join(format!("{PREVIEW_PREFIX}{token}.img"));
    let jpg_file = thumb_dir.join(format!("{PREVIEW_PREFIX}{token}.jpg"));

    let ok = new_hidden_command(&system_tool("curl.exe", "curl"))
        .args(["-fSL", "--max-time", "12"])
        .args(["--proto", "=http,https", "--proto-redir", "=http,https"])
        .arg("-o")
        .arg(&raw_file)
        .args(["--", url])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !ok || !raw_file.is_file() {
        let _ = std::fs::remove_file(&raw_file);
        return None;
    }
    // Every probe leaves one preview behind, and the UI only needs the latest ones.
    remove_old_files(thumb_dir, PREVIEW_PREFIX, SystemTime::now());

    // Convert any webp/png/jpg thumbnail to clean JPEG via ffmpeg so GPUI & browsers always load it.
    if let Some(ff) = ffmpeg {
        let converted = new_hidden_command(ff)
            .args(["-y", "-i"])
            .arg(&raw_file)
            .args(["-frames:v", "1", "-update", "1", "-q:v", "4"])
            .arg(&jpg_file)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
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

/// VBR quality of the MP3 files DoClip writes from downloads and imports.
const MP3_VBR_QUALITY: &str = "5";

/// An MP3 above this average was not encoded at [`MP3_VBR_QUALITY`].
const OVERSIZED_MP3_BITS_PER_SEC: f64 = 200_000.0;

/// Whether a downloaded MP3 is still worth compressing: the site already served an MP3, which
/// `yt-dlp` keeps as it is instead of encoding it.
#[must_use]
pub fn is_oversized_mp3(size_bytes: u64, duration_secs: f64) -> bool {
    duration_secs > 0.0 && size_bytes as f64 * 8.0 / duration_secs > OVERSIZED_MP3_BITS_PER_SEC
}

/// Why a download failed, for a caller that does something about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadFailure {
    pub message: String,
    /// The site refused because of too many requests: the same link may work in a while.
    pub throttled: bool,
}

impl From<String> for DownloadFailure {
    fn from(message: String) -> Self {
        Self {
            message,
            throttled: false,
        }
    }
}

fn is_throttled_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    is_http_403_error(stderr)
        || lower.contains("http error 429")
        || lower.contains("too many requests")
        || lower.contains("not a bot")
}

/// Without this, yt-dlp on Windows writes to a pipe in the system code page.
const YTDLP_UTF8_OUTPUT: [&str; 2] = ["--encoding", "utf-8"];

/// Part of the progress bar given to the download; the rest belongs to the re-encode that follows.
const DOWNLOAD_PROGRESS_SHARE: f32 = 0.9;

/// Reports every percentage `yt-dlp` prints, always reading to the end: a pipe closed early makes
/// it abort the download, so a line that is not valid UTF-8 must not stop the loop.
fn read_ytdlp_progress(mut output: impl BufRead, mut on_pct: impl FnMut(f32)) {
    let mut line = Vec::new();
    while output
        .read_until(b'\n', &mut line)
        .is_ok_and(|read| read > 0)
    {
        if let Some(pct) = parse_ytdlp_percent(&String::from_utf8_lossy(&line)) {
            on_pct(pct);
        }
        line.clear();
    }
}

/// Muxing can make a file slightly longer than the duration the site announced, so a video of
/// exactly 2 hours must not be thrown away after it was downloaded.
const DURATION_ROUNDING_SECS: f64 = 2.0;

fn validate_downloaded_duration(duration_secs: f64) -> Result<(), String> {
    if duration_secs > MAX_DURATION_SECS
        && duration_secs <= MAX_DURATION_SECS + DURATION_ROUNDING_SECS
    {
        return Ok(());
    }
    validate_duration(duration_secs)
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

/// Lists companion subtitle files (`<stem>.<lang>.<ext>`) stored next to `media_path`.
#[must_use]
pub fn list_clip_subtitles(media_path: &Path) -> Vec<SubtitleFile> {
    let Some(dir) = media_path.parent() else {
        return Vec::new();
    };
    let Some(stem) = media_path.file_stem().and_then(|s| s.to_str()) else {
        return Vec::new();
    };
    list_clip_subtitles_in_dir(dir, stem)
}

/// Lists subtitle files `<stem>.<lang>.<ext>` (or `<stem>.<ext>`) inside `dir`.
#[must_use]
pub fn list_clip_subtitles_in_dir(dir: &Path, stem: &str) -> Vec<SubtitleFile> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let prefix = format!("{stem}.");
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(rest) = name.strip_prefix(&prefix) else {
            continue;
        };
        let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(format) = SubtitleFormat::parse(ext) else {
            continue;
        };
        let lang = rest
            .strip_suffix(&format!(".{ext}"))
            .or_else(|| {
                let lower_rest = rest.to_ascii_lowercase();
                let suffix = format!(".{}", ext.to_ascii_lowercase());
                lower_rest
                    .ends_with(&suffix)
                    .then(|| &rest[..rest.len() - suffix.len()])
            })
            .unwrap_or("")
            .trim_matches('.')
            .to_string();
        let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        found.push(SubtitleFile {
            file_name: name.to_string(),
            file_path: path.to_string_lossy().into_owned(),
            lang,
            format,
            size_bytes,
        });
    }
    found.sort_by(|a, b| {
        a.lang
            .cmp(&b.lang)
            .then_with(|| a.file_name.cmp(&b.file_name))
    });
    found
}

/// Moves/renames companion subtitle files alongside a renamed or moved clip.
pub fn move_clip_subtitles(old_media_path: &Path, new_media_path: &Path) {
    let Some(new_dir) = new_media_path.parent() else {
        return;
    };
    let Some(new_stem) = new_media_path.file_stem().and_then(|s| s.to_str()) else {
        return;
    };
    let subs = list_clip_subtitles(old_media_path);
    if subs.is_empty() {
        return;
    }
    let _ = std::fs::create_dir_all(new_dir);
    for sub in subs {
        let src = PathBuf::from(&sub.file_path);
        let dst_name = if sub.lang.is_empty() {
            format!("{new_stem}.{}", sub.format.extension())
        } else {
            format!("{new_stem}.{}.{}", sub.lang, sub.format.extension())
        };
        let dst = new_dir.join(dst_name);
        if src == dst {
            continue;
        }
        if std::fs::rename(&src, &dst).is_err() && std::fs::copy(&src, &dst).is_ok() {
            let _ = std::fs::remove_file(&src);
        }
    }
}

/// Removes companion subtitle files belonging to a deleted clip.
pub fn remove_clip_subtitles(media_path: &Path) {
    for sub in list_clip_subtitles(media_path) {
        let _ = std::fs::remove_file(&sub.file_path);
    }
}

/// Removes the media file, its companion subtitles, and its poster when an operation is discarded.
pub fn discard_output(output: &ProcessedMedia) {
    remove_clip_subtitles(&output.file_path);
    let _ = std::fs::remove_file(&output.file_path);
    if !output.thumbnail_path.as_os_str().is_empty() {
        let _ = std::fs::remove_file(&output.thumbnail_path);
    }
}

/// Probes a file that was just generated, removing it when it cannot be read.
fn probe_output(tools: &MediaTools, path: &Path) -> Result<MediaProbe, String> {
    probe_local_media(tools, path).inspect_err(|_| {
        let _ = std::fs::remove_file(path);
    })
}

/// Part of a file name that no other call gets: the clock tells runs of the program apart, and the
/// counter tells apart the jobs that ask at the same instant.
#[must_use]
pub fn unique_token() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);

    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("{nanos}_{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// Path for the poster of a new clip. It does not contain the title: a clip keeps its poster when it
/// is renamed, so the next clip with that title would overwrite it.
#[must_use]
pub fn new_poster_path(thumb_dir: &Path) -> PathBuf {
    thumb_dir.join(format!("poster_{}.jpg", unique_token()))
}

/// A file being written in `dir`, hidden from folder scans and removed later if left behind.
fn work_file_path(dir: &Path, ext: &str) -> PathBuf {
    dir.join(format!("{COMPRESSION_FILE_PREFIX}{}.{ext}", unique_token()))
}

/// Where to look for a poster: past the intro, which is often black, but inside short clips too.
fn poster_seek_secs(duration_secs: f64) -> f64 {
    if duration_secs <= 0.0 {
        return 1.0;
    }
    (duration_secs * 0.1)
        .clamp(1.0, 30.0)
        .min(duration_secs / 2.0)
}

/// Generates a JPEG poster thumbnail for a video file using `ffmpeg`.
pub fn generate_thumbnail(tools: &MediaTools, video_path: &Path, thumb_path: &Path) -> bool {
    let Some(ffmpeg) = tools.ffmpeg.as_deref() else {
        return false;
    };
    if let Some(parent) = thumb_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let duration_secs = probe_local_media(tools, video_path).map_or(0.0, |p| p.duration_secs);
    // `thumbnail` picks the most typical of the next 100 frames, so a fade or a flash is not chosen.
    // It keeps them all in memory, which is why they are made small first.
    let typical_frame = (
        poster_seek_secs(duration_secs),
        "scale=480:-2,thumbnail=100",
    );
    let first_frame = (0.0, "scale=480:-2");
    [typical_frame, first_frame]
        .into_iter()
        .any(|(seek_secs, filter)| {
            new_hidden_command(ffmpeg)
                .args(["-y", "-ss", &format!("{seek_secs:.2}"), "-i"])
                .arg(video_path)
                .args(["-vf", filter])
                .args(["-frames:v", "1", "-update", "1", "-q:v", "4"])
                .arg(thumb_path)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|status| status.success())
                && thumb_path.is_file()
        })
}

fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::Relaxed))
}

fn kill_process_tree(child: &mut Child) {
    #[cfg(windows)]
    {
        let pid = child.id().to_string();
        let _ = new_hidden_command(&system_tool("taskkill.exe", "taskkill"))
            .args(["/F", "/T", "/PID", &pid])
            .output();
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Builds `yt-dlp` format arguments for video and audio formats, respecting an optional `max_height`.
#[must_use]
pub fn build_ytdlp_format_args(format: DownloadFormat, max_height: Option<u32>) -> Vec<String> {
    build_ytdlp_format_args_with_ffmpeg(format, max_height, true)
}

/// Builds `yt-dlp` format selector arguments, falling back to single-file progressive streams on
/// video downloads when `has_ffmpeg` is `false` so `yt-dlp` never leaves unmerged fragments behind.
#[must_use]
pub fn build_ytdlp_format_args_with_ffmpeg(
    format: DownloadFormat,
    max_height: Option<u32>,
    has_ffmpeg: bool,
) -> Vec<String> {
    if format.is_audio() {
        let audio_fmt = format.yt_dlp_audio_format().unwrap_or("mp3");
        let mut args = vec![
            "-x".to_string(),
            "--audio-format".to_string(),
            audio_fmt.to_string(),
        ];
        match format {
            DownloadFormat::Mp3 => {
                args.push("--audio-quality".to_string());
                args.push(MP3_VBR_QUALITY.to_string());
            }
            DownloadFormat::Ogg => {
                args.push("--audio-quality".to_string());
                args.push("5".to_string());
            }
            DownloadFormat::M4a | DownloadFormat::Aac | DownloadFormat::Opus => {
                args.push("--audio-quality".to_string());
                args.push("0".to_string());
            }
            DownloadFormat::Flac | DownloadFormat::Wav => {}
            DownloadFormat::Mp4
            | DownloadFormat::Mkv
            | DownloadFormat::Webm
            | DownloadFormat::Mov => {}
        }
        return args;
    }

    let h_filter = max_height
        .map(|h| format!("[height<={h}]"))
        .unwrap_or_default();
    if !has_ffmpeg {
        let progressive = match format {
            DownloadFormat::Mp4 | DownloadFormat::Mov => {
                if h_filter.is_empty() {
                    "b[ext=mp4]/b".to_string()
                } else {
                    format!("b{h_filter}[ext=mp4]/b{h_filter}/b[ext=mp4]/b")
                }
            }
            DownloadFormat::Webm => {
                if h_filter.is_empty() {
                    "b[ext=webm]/b".to_string()
                } else {
                    format!("b{h_filter}[ext=webm]/b{h_filter}/b[ext=webm]/b")
                }
            }
            _ => {
                if h_filter.is_empty() {
                    "b".to_string()
                } else {
                    format!("b{h_filter}/b")
                }
            }
        };
        return vec!["-f".to_string(), progressive];
    }
    let selector = match format {
        DownloadFormat::Mp4 | DownloadFormat::Mov => {
            if h_filter.is_empty() {
                "bv*[ext=mp4]+ba[ext=m4a]/b[ext=mp4]/bv*+ba/b".to_string()
            } else {
                format!("bv*{h_filter}[ext=mp4]+ba[ext=m4a]/bv*{h_filter}+ba/b{h_filter}/bv*+ba/b")
            }
        }
        DownloadFormat::Webm => {
            if h_filter.is_empty() {
                "bv*[ext=webm]+ba[ext=webm]/b[ext=webm]/bv*+ba/b".to_string()
            } else {
                format!(
                    "bv*{h_filter}[ext=webm]+ba[ext=webm]/bv*{h_filter}+ba/b{h_filter}/bv*+ba/b"
                )
            }
        }
        DownloadFormat::Mkv => {
            if h_filter.is_empty() {
                "bv*+ba/b".to_string()
            } else {
                format!("bv*{h_filter}+ba/b{h_filter}/bv*+ba/b")
            }
        }
        _ => "bv*+ba/b".to_string(),
    };
    let mut args = vec![
        "-f".to_string(),
        selector,
        "--merge-output-format".to_string(),
        format.extension().to_string(),
    ];
    if format == DownloadFormat::Mov {
        args.push("--remux-video".to_string());
        args.push("mov".to_string());
    }
    args
}

/// Builds `yt-dlp` subtitle arguments when a subtitle language is requested.
#[must_use]
pub fn build_ytdlp_subtitle_args(
    subtitle_lang: Option<&str>,
    subtitle_format: Option<SubtitleFormat>,
    subtitle_auto: bool,
    subtitles_only: bool,
) -> Vec<String> {
    let Some(lang) = subtitle_lang
        .map(str::trim)
        .filter(|l| is_valid_sub_lang_code(l))
    else {
        return Vec::new();
    };
    let fmt = subtitle_format.unwrap_or(SubtitleFormat::Srt);
    let mut args = vec!["--write-subs".to_string()];
    if subtitle_auto {
        args.push("--write-auto-subs".to_string());
    }
    args.push("--sub-langs".to_string());
    args.push(lang.to_string());
    args.push("--convert-subs".to_string());
    args.push(fmt.extension().to_string());
    if subtitles_only {
        args.push("--skip-download".to_string());
    }
    args
}

/// Builds optional advanced `yt-dlp` flags (section download, SponsorBlock, rate limit, proxy).
#[must_use]
pub fn build_ytdlp_extra_args(extra: &DownloadExtraOptions) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(section) = extra.section {
        args.push("--download-sections".to_string());
        args.push(section.to_ytdlp_arg());
        args.push("--force-keyframes-at-cuts".to_string());
    }
    if let Some(remove) = extra.sponsors_remove.as_deref().filter(|s| !s.is_empty()) {
        args.push("--sponsorblock-remove".to_string());
        args.push(remove.to_string());
    }
    if let Some(mark) = extra.sponsors_mark.as_deref().filter(|s| !s.is_empty()) {
        args.push("--sponsorblock-mark".to_string());
        args.push(mark.to_string());
    }
    if let Some(rate) = extra.rate_limit.as_deref().filter(|s| !s.is_empty()) {
        args.push("--limit-rate".to_string());
        args.push(rate.to_string());
    }
    if let Some(proxy) = extra.proxy.as_deref().filter(|s| !s.is_empty()) {
        args.push("--proxy".to_string());
        args.push(proxy.to_string());
    }
    args
}

fn is_already_compressed_video_codec(codec: &str) -> bool {
    matches!(
        codec.to_ascii_lowercase().as_str(),
        "h264" | "avc1" | "hevc" | "h265" | "vp9" | "vp8" | "av1"
    )
}

fn sweep_new_stem_files(target_dir: &Path, stem: &str, preexisting: &[PathBuf]) {
    for leftover in files_with_stem(target_dir, stem) {
        if !preexisting.contains(&leftover) {
            let _ = std::fs::remove_file(leftover);
        }
    }
}

/// Downloads a video or audio clip from YouTube, X.com, Reddit, Instagram, TikTok, or HLS/DASH.
///
/// # Errors
/// Returns a localized error when URL/filename are missing or invalid, exceeds 2 hours, or download fails.
pub fn download_from_platform(
    tools: &MediaTools,
    req: &DownloadRequest,
) -> Result<ProcessedMedia, String> {
    download_from_platform_with_progress(tools, req, None, |_| {})
}

/// Two-stage download with live 0..100% progress callbacks (reusing an optional Stage 1 `RemoteProbe`).
///
/// # Errors
/// Returns a localized error when URL/filename are missing or invalid, exceeds 2 hours, or download fails.
pub fn download_from_platform_with_progress<F>(
    tools: &MediaTools,
    req: &DownloadRequest,
    prefetched_probe: Option<RemoteProbe>,
    on_progress: F,
) -> Result<ProcessedMedia, String>
where
    F: FnMut(f32),
{
    try_download_from_platform_cancellable(tools, req, prefetched_probe, None, on_progress)
        .map_err(|failure| failure.message)
}

/// Two-stage cancellable download with live 0..100% progress callbacks.
/// When `cancel` becomes `true`, the child process tree is killed, partial files are deleted,
/// and `Err(DOWNLOAD_CANCELLED_ERR)` is returned.
///
/// # Errors
/// Returns [`DOWNLOAD_CANCELLED_ERR`] if cancelled, or a localized error string on failure.
pub fn download_from_platform_cancellable<F>(
    tools: &MediaTools,
    req: &DownloadRequest,
    prefetched_probe: Option<RemoteProbe>,
    cancel: Option<&AtomicBool>,
    on_progress: F,
) -> Result<ProcessedMedia, String>
where
    F: FnMut(f32),
{
    try_download_from_platform_cancellable(tools, req, prefetched_probe, cancel, on_progress)
        .map_err(|failure| failure.message)
}

/// [`download_from_platform_with_progress`] that also tells whether the site asked to slow down.
///
/// # Errors
/// Returns a [`DownloadFailure`] in the same cases.
pub fn try_download_from_platform<F>(
    tools: &MediaTools,
    req: &DownloadRequest,
    prefetched_probe: Option<RemoteProbe>,
    on_progress: F,
) -> Result<ProcessedMedia, DownloadFailure>
where
    F: FnMut(f32),
{
    try_download_from_platform_cancellable(tools, req, prefetched_probe, None, on_progress)
}

/// Cancellable variant of [`try_download_from_platform`].
///
/// # Errors
/// Returns a [`DownloadFailure`] (`message == DOWNLOAD_CANCELLED_ERR` on user cancel).
pub fn try_download_from_platform_cancellable<F>(
    tools: &MediaTools,
    req: &DownloadRequest,
    prefetched_probe: Option<RemoteProbe>,
    cancel: Option<&AtomicBool>,
    mut on_progress: F,
) -> Result<ProcessedMedia, DownloadFailure>
where
    F: FnMut(f32),
{
    if is_cancelled(cancel) {
        return Err(DOWNLOAD_CANCELLED_ERR.to_string().into());
    }
    let url = req.platform.validate_url(&req.url)?;
    let chosen_stem = validate_asset_name(&req.custom_name)?;

    if req.subtitles_only
        && !req
            .subtitle_lang
            .as_deref()
            .map(str::trim)
            .is_some_and(is_valid_sub_lang_code)
    {
        return Err(tr(tools.lang, "err.media.no_subtitles").to_string().into());
    }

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

    let (download_url, force_cookies, external_platform, resolved_reddit) =
        if req.platform == MediaPlatform::Reddit {
            match resolve_reddit_url(&url) {
                Ok(resolved) => {
                    let target = resolved.target_url.clone();
                    let ext_plat = resolved.external_platform;
                    (target, false, ext_plat, Some(resolved))
                }
                Err(err) if err.allow_cookie_fallback() && has_configured_cookies(tools) => {
                    (url.clone(), true, None, None)
                }
                Err(err) => return Err(err.to_message(tools.lang).into()),
            }
        } else {
            (url.clone(), false, None, None)
        };

    if is_cancelled(cancel) {
        return Err(DOWNLOAD_CANCELLED_ERR.to_string().into());
    }

    let remote = match prefetched_probe {
        Some(probe) => probe,
        None => match resolved_reddit.as_ref() {
            Some(resolved) => probe_resolved_media(tools, yt_dlp, resolved, Some(&req.thumb_dir))?,
            None => probe_ytdlp_url(
                tools,
                yt_dlp,
                &download_url,
                Some(&req.thumb_dir),
                force_cookies,
            )?,
        },
    };

    if is_cancelled(cancel) {
        return Err(DOWNLOAD_CANCELLED_ERR.to_string().into());
    }

    let dest_path = target_dir.join(format!("{chosen_stem}.{ext}"));
    if !req.subtitles_only && dest_path.exists() {
        return Err(
            format!("File '{chosen_stem}.{ext}' already exists. Choose a unique name.").into(),
        );
    }
    let has_ffmpeg = if req.subtitles_only {
        tools.ffmpeg.is_some()
    } else if tools.ffmpeg.is_some() {
        true
    } else if req.format.is_audio() {
        return Err(
            "ERROR: Postprocessing: ffmpeg not found in PATH. Please install FFmpeg or configure its path in Settings."
                .to_string()
                .into(),
        );
    } else {
        false
    };

    let stem = chosen_stem.clone();
    let template = ytdlp_output_template(&target_dir, &stem);
    let format_args = build_ytdlp_format_args_with_ffmpeg(req.format, req.max_height, has_ffmpeg);
    let subtitle_args = build_ytdlp_subtitle_args(
        req.subtitle_lang.as_deref(),
        req.subtitle_format,
        req.subtitle_auto,
        req.subtitles_only,
    );
    let extra_args = build_ytdlp_extra_args(&req.extra);

    let run_download_once = |with_cookies: bool, on_pct: &mut F| -> Result<Output, String> {
        if is_cancelled(cancel) {
            return Err(DOWNLOAD_CANCELLED_ERR.to_string());
        }
        let mut cmd = new_ytdlp_command(yt_dlp);
        if with_cookies {
            apply_ytdlp_auth_args(&mut cmd, tools);
        }
        apply_ytdlp_ffmpeg_location(&mut cmd, tools);
        cmd.args(YTDLP_UTF8_OUTPUT).args([
            "--no-playlist",
            "--no-warnings",
            "--match-filter",
            "!is_live",
            "--newline",
            "--progress-template",
            "download:DOCLIP_PCT:%(progress._percent_str)s",
        ]);
        if !req.subtitles_only {
            cmd.args(&format_args);
        }
        cmd.args(&subtitle_args);
        cmd.args(&extra_args);
        cmd.arg("-o")
            .arg(&template)
            .args(["--", &download_url])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd
            .spawn()
            .map_err(|err| format!("Falha ao executar download: {err}"))?;

        on_pct(0.0);

        if let Some(flag) = cancel {
            let stdout = child.stdout.take();
            let stderr = child.stderr.take();
            let (tx, rx) = mpsc::channel::<f32>();

            let out_handle = std::thread::spawn(move || {
                if let Some(out) = stdout {
                    read_ytdlp_progress(BufReader::new(out), |pct| {
                        let _ = tx.send(pct);
                    });
                }
            });
            let err_handle = std::thread::spawn(move || {
                let mut buf = Vec::new();
                if let Some(mut err) = stderr {
                    let _ = err.read_to_end(&mut buf);
                }
                buf
            });

            let status = loop {
                while let Ok(pct) = rx.try_recv() {
                    on_pct(pct * DOWNLOAD_PROGRESS_SHARE);
                }
                if flag.load(Ordering::Relaxed) {
                    kill_process_tree(&mut child);
                    let _ = out_handle.join();
                    let _ = err_handle.join();
                    return Err(DOWNLOAD_CANCELLED_ERR.to_string());
                }
                match child.try_wait() {
                    Ok(Some(status)) => break status,
                    Ok(None) => std::thread::sleep(Duration::from_millis(80)),
                    Err(err) => {
                        kill_process_tree(&mut child);
                        let _ = out_handle.join();
                        let _ = err_handle.join();
                        return Err(format!("Falha ao aguardar término do download: {err}"));
                    }
                }
            };
            while let Ok(pct) = rx.try_recv() {
                on_pct(pct * DOWNLOAD_PROGRESS_SHARE);
            }
            let _ = out_handle.join();
            let stderr_bytes = err_handle.join().unwrap_or_default();
            return Ok(Output {
                status,
                stdout: Vec::new(),
                stderr: stderr_bytes,
            });
        }

        if let Some(stdout) = child.stdout.take() {
            read_ytdlp_progress(BufReader::new(stdout), |pct| {
                on_pct(pct * DOWNLOAD_PROGRESS_SHARE);
            });
        }

        child
            .wait_with_output()
            .map_err(|err| format!("Falha ao aguardar término do download: {err}"))
    };

    // Snapshot so a failed or cancelled attempt only removes its own leftovers.
    let preexisting = files_with_stem(&target_dir, &stem);
    let run_download_with_retries = |on_pct: &mut F| -> Result<Output, String> {
        retry_on_http_403(
            HTTP_403_BACKOFF,
            || -> Result<Output, String> {
                let result = if force_cookies {
                    run_download_once(true, on_pct)
                } else {
                    run_cookies_last(
                        has_configured_cookies(tools),
                        |with_cookies| run_download_once(with_cookies, on_pct),
                        |out| {
                            !out.status.success()
                                && is_auth_required_error(&String::from_utf8_lossy(&out.stderr))
                        },
                    )
                };
                match result {
                    Ok(output) => {
                        if !output.status.success() {
                            sweep_new_stem_files(&target_dir, &stem, &preexisting);
                        }
                        Ok(output)
                    }
                    Err(err) => {
                        sweep_new_stem_files(&target_dir, &stem, &preexisting);
                        Err(err)
                    }
                }
            },
            |res| !is_cancelled(cancel) && failed_with_http_403(res),
        )
    };
    let mut output = run_download_with_retries(&mut on_progress)?;
    if is_cancelled(cancel) {
        sweep_new_stem_files(&target_dir, &stem, &preexisting);
        return Err(DOWNLOAD_CANCELLED_ERR.to_string().into());
    }
    if !output.status.success()
        && maybe_auto_update_managed_yt_dlp(yt_dlp, &String::from_utf8_lossy(&output.stderr))
    {
        output = run_download_with_retries(&mut on_progress)?;
    }

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let lower_err = stderr.to_ascii_lowercase();
        if (lower_err.contains("ffmpeg") || lower_err.contains("postprocessing"))
            && let Some(ffmpeg_path) = tools.ffmpeg.as_deref()
            && let Err(diag) = verify_ffmpeg_runnable(ffmpeg_path)
        {
            return Err(DownloadFailure {
                message: diag,
                throttled: false,
            });
        }
        let formatted = format_ytdlp_error(&stderr, tools.lang);
        let message = if let Some(ext) = external_platform {
            tr(tools.lang, "err.media.external_failed")
                .replace("{site}", ext.display_name())
                .replace("{detail}", &formatted)
        } else {
            formatted
        };
        return Err(DownloadFailure {
            message,
            throttled: is_throttled_error(&stderr),
        });
    }

    let subtitles = list_clip_subtitles_in_dir(&target_dir, &stem);
    if req.subtitles_only {
        if subtitles.is_empty() {
            return Err(tr(tools.lang, "err.media.no_subtitles").to_string().into());
        }
        let first = &subtitles[0];
        let total_size: u64 = subtitles.iter().map(|s| s.size_bytes).sum();
        on_progress(100.0);
        return Ok(ProcessedMedia {
            title: stem,
            file_name: first.file_name.clone(),
            file_path: PathBuf::from(&first.file_path),
            format: req.format,
            duration_secs: remote.duration_secs,
            width: 0,
            height: 0,
            size_bytes: total_size,
            thumbnail_path: PathBuf::new(),
            compressed: true,
            subtitles,
        });
    }

    let stderr_text = String::from_utf8_lossy(&output.stderr);
    let final_path = if dest_path.is_file() {
        dest_path
    } else {
        match resolve_downloaded_output(&target_dir, &stem, ext, &preexisting, &stderr_text) {
            Ok(path) => path,
            Err(err) => {
                if let Some(ffmpeg_path) = tools.ffmpeg.as_deref()
                    && let Err(diag) = verify_ffmpeg_runnable(ffmpeg_path)
                {
                    return Err(DownloadFailure {
                        message: format!("{err} ({diag})"),
                        throttled: false,
                    });
                }
                return Err(err.into());
            }
        }
    };

    if is_cancelled(cancel) {
        sweep_new_stem_files(&target_dir, &stem, &preexisting);
        return Err(DOWNLOAD_CANCELLED_ERR.to_string().into());
    }

    let probe = probe_output(tools, &final_path)?;
    let duration_secs = if probe.duration_secs > 0.0 {
        probe.duration_secs
    } else {
        remote.duration_secs
    };
    if duration_secs > 0.0
        && let Err(err) = validate_downloaded_duration(duration_secs)
    {
        sweep_new_stem_files(&target_dir, &stem, &preexisting);
        return Err(err.into());
    }

    // Never auto-compress lossless audio (FLAC/WAV), and never downscale or re-encode video
    // streams that already arrived compressed in the chosen container (H.264/HEVC/VP9/AV1).
    let needs_pass = if req.format.is_lossless() {
        false
    } else if req.format == DownloadFormat::Mp3 {
        is_oversized_mp3(probe.size_bytes, duration_secs)
    } else if req.format.is_video() {
        let already_compressed = is_already_compressed_video_codec(&probe.video_codec);
        !already_compressed && req.max_height.is_none_or(|h| h <= 1080)
    } else {
        false
    };
    let compressed = !needs_pass || compress_media_in_place(tools, &final_path, req.format).is_ok();
    let final_probe = probe_local_media(tools, &final_path).unwrap_or(probe.clone());

    let file_name = final_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("meme.mp4")
        .to_string();

    let thumb_path = if req.format.is_video() {
        let candidate = new_poster_path(&req.thumb_dir);
        if generate_thumbnail(tools, &final_path, &candidate) {
            candidate
        } else {
            PathBuf::new()
        }
    } else {
        PathBuf::new()
    };
    on_progress(100.0);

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
        subtitles,
    })
}

/// Builds a `yt-dlp -o` output template, escaping literal `%` in the directory and stem as `%%`
/// so `yt-dlp` does not try to expand user-chosen titles or folder names as template fields.
fn ytdlp_output_template(target_dir: &Path, stem: &str) -> String {
    let prefix = target_dir.join(stem).to_string_lossy().replace('%', "%%");
    format!("{prefix}.%(ext)s")
}

fn files_with_stem(dir: &Path, stem: &str) -> Vec<PathBuf> {
    let prefix = format!("{stem}.");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))
        .map(|entry| entry.path())
        .collect()
}

fn is_format_id_fragment(file_name: &str, stem: &str) -> bool {
    let Some(rest) = file_name.strip_prefix(stem) else {
        return false;
    };
    let Some(after_f) = rest.strip_prefix(".f") else {
        return false;
    };
    let Some((digits, ext)) = after_f.split_once('.') else {
        return false;
    };
    !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && DownloadFormat::parse(ext).is_some()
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
            && p.extension()
                .and_then(|e| e.to_str())
                .and_then(DownloadFormat::parse)
                .is_some()
        {
            return Some(p);
        }
    }
    None
}

/// Locates the downloaded media file in `dir`, recovering single progressive `.f<id>.<ext>` files
/// and reporting an actionable FFmpeg merge error when `yt-dlp` left split video/audio streams.
fn resolve_downloaded_output(
    dir: &Path,
    stem: &str,
    ext: &str,
    preexisting: &[PathBuf],
    stderr: &str,
) -> Result<PathBuf, String> {
    if let Some(found) = find_downloaded_file(dir, stem, ext) {
        return Ok(found);
    }

    let mut fragments: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| {
            p.is_file()
                && !preexisting.contains(p)
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|name| is_format_id_fragment(name, stem))
        })
        .collect();
    fragments.sort();

    if fragments.len() == 1 {
        let fragment = &fragments[0];
        let frag_ext = fragment.extension().and_then(|e| e.to_str()).unwrap_or(ext);
        let target = dir.join(format!("{stem}.{frag_ext}"));
        if std::fs::rename(fragment, &target).is_ok() {
            return Ok(target);
        }
        return Ok(fragment.clone());
    }

    if fragments.len() >= 2 {
        for frag in &fragments {
            let _ = std::fs::remove_file(frag);
        }
        return Err(
            "ERROR: Postprocessing: ffmpeg not found or could not merge separate video and audio streams. Please install FFmpeg or configure its path in Settings."
                .to_string(),
        );
    }

    let detail = stderr.lines().rev().map(str::trim).find(|l| !l.is_empty());
    if let Some(detail) = detail {
        Err(format!(
            "Download finalizado, mas o arquivo de saída não foi encontrado na pasta do vault ({detail})."
        ))
    } else {
        Err(
            "Download finalizado, mas o arquivo de saída não foi encontrado na pasta do vault."
                .to_string(),
        )
    }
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

/// Editing and splitting produce `.mp4`, so an audio-only source would yield a video with no picture.
fn ensure_video_source(path: &Path) -> Result<(), String> {
    let ext_audio = path
        .extension()
        .and_then(|s| s.to_str())
        .and_then(DownloadFormat::parse)
        .is_some_and(DownloadFormat::is_audio);
    if ext_audio || matches!(detect_upload_format(path), Ok(fmt) if fmt.is_audio()) {
        return Err("Selecione um vídeo: arquivos de áudio não podem ser cortados aqui.".into());
    }
    Ok(())
}

/// `TrimTimeline` and `MM:SS` fields round the end up, hence the half-second tolerance.
fn ensure_trim_fits(trim: TrimRange, source_secs: f64) -> Result<(), String> {
    if source_secs > 0.0 && trim.end_secs > source_secs + 0.5 {
        return Err("O fim do corte passa da duração do vídeo.".into());
    }
    Ok(())
}

/// Trims and/or crops a video file using `ffmpeg` and enforces the 2-hour ceiling.
///
/// # Errors
/// Returns a Portuguese error when `ffmpeg` is missing, input exceeds 2 h, or encoding fails.
pub fn edit_video(tools: &MediaTools, req: &EditRequest) -> Result<ProcessedMedia, String> {
    let ffmpeg = tools
        .ffmpeg
        .as_deref()
        .ok_or_else(|| "FFmpeg não encontrado no PC. Configure o caminho do ffmpeg.".to_string())?;

    ensure_video_source(&req.input_path)?;
    let src_probe = probe_local_media(tools, &req.input_path)?;
    if src_probe.duration_secs > 0.0 {
        validate_duration(src_probe.duration_secs)?;
    }
    if let Some(trim) = req.trim {
        ensure_trim_fits(trim, src_probe.duration_secs)?;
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

    let out_probe = probe_output(tools, &dest_path)?;
    let stem = dest_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("editado")
        .to_string();
    let thumb_candidate = new_poster_path(&req.thumb_dir);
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
        subtitles: Vec::new(),
    })
}

/// Segments to generate: all of them, or only the 1-based `parts` picked by the user.
///
/// # Errors
/// Returns a Portuguese error when the selection is empty or names a part that does not exist.
pub fn select_split_segments(
    segments: &[SplitSegment],
    parts: Option<&[usize]>,
) -> Result<Vec<SplitSegment>, String> {
    let Some(parts) = parts else {
        return Ok(segments.to_vec());
    };
    if let Some(unknown) = parts
        .iter()
        .find(|part| !segments.iter().any(|seg| seg.index == **part))
    {
        return Err(format!(
            "A parte {unknown} não existe: este vídeo tem {} partes.",
            segments.len()
        ));
    }
    let selected: Vec<SplitSegment> = segments
        .iter()
        .filter(|seg| parts.contains(&seg.index))
        .copied()
        .collect();
    if selected.is_empty() {
        return Err("Selecione pelo menos uma parte para gerar.".into());
    }
    Ok(selected)
}

/// Names of the parts [`split_video_60s`] generates for a video of `duration_secs`, so that they can
/// be checked before anything is encoded.
///
/// # Errors
/// Returns an error when the video cannot be split, the selection is invalid, or a part name would
/// not be a valid asset name (too long, for example).
pub fn planned_split_stems(
    base: &str,
    duration_secs: f64,
    parts: Option<&[usize]>,
) -> Result<Vec<String>, String> {
    let planned = plan_60s_splits(duration_secs)?;
    let base = validate_asset_name(base)?;
    select_split_segments(&planned, parts)?
        .iter()
        .map(|seg| validate_asset_name(&split_part_stem(&base, seg.index, planned.len())))
        .collect()
}

/// Number of thumbnails in a timeline filmstrip, fixed so that long videos stay cheap.
pub const FILMSTRIP_FRAMES: usize = 16;

/// Instant shown by frame `index`: the middle of its slice of the clip.
#[must_use]
pub fn filmstrip_timestamp(duration_secs: f64, index: usize) -> f64 {
    duration_secs.max(0.0) / FILMSTRIP_FRAMES as f64 * (index as f64 + 0.5)
}

/// Frame whose slice of the clip contains the instant `secs`.
#[must_use]
pub fn filmstrip_index_at(duration_secs: f64, secs: f64) -> usize {
    if duration_secs <= 0.0 {
        return 0;
    }
    let slot = (secs.max(0.0) / duration_secs * FILMSTRIP_FRAMES as f64) as usize;
    slot.min(FILMSTRIP_FRAMES - 1)
}

/// Cache folder of one video. It changes with the file, so a replaced video gets new frames.
fn filmstrip_dir(cache_root: &Path, video_path: &Path) -> Option<PathBuf> {
    let meta = std::fs::metadata(video_path).ok()?;
    let mut hasher = DefaultHasher::new();
    video_path.hash(&mut hasher);
    meta.len().hash(&mut hasher);
    meta.modified().ok().hash(&mut hasher);
    Some(
        cache_root
            .join("filmstrip")
            .join(format!("{:016x}", hasher.finish())),
    )
}

/// Returns filmstrip frame `index` of a video, extracting it on the first request.
/// Blocks on FFmpeg, so call it off the UI thread.
#[must_use]
pub fn filmstrip_frame(
    tools: &MediaTools,
    video_path: &Path,
    cache_root: &Path,
    duration_secs: f64,
    index: usize,
) -> Option<PathBuf> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

    if index >= FILMSTRIP_FRAMES || duration_secs <= 0.0 {
        return None;
    }
    let dir = filmstrip_dir(cache_root, video_path)?;
    let frame = dir.join(format!("{index:02}.jpg"));
    if frame.is_file() {
        return Some(frame);
    }
    let ffmpeg = tools.ffmpeg.as_deref()?;
    std::fs::create_dir_all(&dir).ok()?;
    // Written aside and renamed, so a concurrent reader never sees half a JPEG.
    let partial = dir.join(format!(
        "{index:02}.{}-{}.part.jpg",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    let at = format!("{:.3}", filmstrip_timestamp(duration_secs, index));
    // `-ss` before `-i` seeks in the input instead of decoding everything up to that point.
    let extracted = new_hidden_command(ffmpeg)
        .args(["-y", "-nostdin", "-loglevel", "error", "-ss", &at, "-i"])
        .arg(video_path)
        .args(["-frames:v", "1", "-an", "-vf", "scale=160:-2", "-q:v", "6"])
        .args(["-update", "1"])
        .arg(&partial)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if !extracted || std::fs::rename(&partial, &frame).is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    frame.is_file().then_some(frame)
}

/// All filmstrip frames of a video, `None` where FFmpeg could not extract one.
#[must_use]
pub fn extract_filmstrip(
    tools: &MediaTools,
    video_path: &Path,
    cache_root: &Path,
    duration_secs: f64,
) -> Vec<Option<PathBuf>> {
    (0..FILMSTRIP_FRAMES)
        .map(|index| filmstrip_frame(tools, video_path, cache_root, duration_secs, index))
        .collect()
}

/// Splits a video (> 1 min and <= 2 h) into 60-second chunks for Instagram Reels, generating only
/// `req.parts` when set. Part names keep their position in the full plan.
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

    ensure_video_source(&req.input_path)?;
    let src_probe = probe_local_media(tools, &req.input_path)?;
    let planned = plan_60s_splits(src_probe.duration_secs)?;
    let segments = select_split_segments(&planned, req.parts.as_deref())?;
    let part_stems = planned_split_stems(
        req.base_name_or_source(),
        src_probe.duration_secs,
        req.parts.as_deref(),
    )?;

    let target_dir = crate::domain::vault_media_subdir(&req.output_dir, "mp4");
    std::fs::create_dir_all(&target_dir)
        .map_err(|err| format!("Erro ao criar pasta de destino: {err}"))?;
    std::fs::create_dir_all(&req.thumb_dir)
        .map_err(|err| format!("Erro ao criar pasta de miniaturas: {err}"))?;

    let video_args = select_video_encoder_args(ffmpeg);
    let mut outputs = Vec::with_capacity(segments.len());
    let mut generate = || -> Result<(), String> {
        for (seg, part_stem) in segments.iter().zip(&part_stems) {
            let dest_path = unique_output_path(&target_dir, part_stem, "mp4");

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

            let probe = probe_output(tools, &dest_path)?;
            let stem = dest_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("parte")
                .to_string();
            let thumb_candidate = new_poster_path(&req.thumb_dir);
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
                subtitles: Vec::new(),
            });
        }
        Ok(())
    };
    if let Err(err) = generate() {
        // Nothing is recorded in the library on failure, so the finished parts would be orphans.
        outputs.iter().for_each(discard_output);
        return Err(err);
    }

    Ok((segments, outputs))
}

/// Converts a local video (or a slice of it) into a palette-optimized animated `.gif` via FFmpeg.
///
/// # Errors
/// Returns an error if FFmpeg is missing, the input file is invalid, width/fps are out of bounds,
/// the selected span exceeds [`MAX_GIF_DURATION_SECS`], or FFmpeg fails.
pub fn convert_video_to_gif(tools: &MediaTools, req: &GifRequest) -> Result<GifResult, String> {
    if !req.input_path.is_file() {
        return Err(format!(
            "Source video not found: {}",
            req.input_path.display()
        ));
    }
    if !(MIN_GIF_WIDTH..=MAX_GIF_WIDTH).contains(&req.width) {
        return Err(format!(
            "GIF width must be between {MIN_GIF_WIDTH} and {MAX_GIF_WIDTH} pixels."
        ));
    }
    if !(MIN_GIF_FPS..=MAX_GIF_FPS).contains(&req.fps) {
        return Err(format!(
            "GIF FPS must be between {MIN_GIF_FPS} and {MAX_GIF_FPS}."
        ));
    }
    let ffmpeg = tools
        .ffmpeg
        .as_deref()
        .ok_or_else(|| "FFmpeg not found. Install FFmpeg on PATH to generate GIFs.".to_string())?;

    let probe = probe_local_media(tools, &req.input_path)?;
    let start = req.start_secs.unwrap_or(0.0);
    let end = req.end_secs.unwrap_or(probe.duration_secs);
    if start < 0.0 || end <= start {
        return Err("GIF trim range is invalid (end must be greater than start).".into());
    }
    let clipped_end = if probe.duration_secs > 0.0 {
        end.min(probe.duration_secs)
    } else {
        end
    };
    let span = (clipped_end - start).max(0.0);
    if span <= 0.0 {
        return Err("GIF clip duration must be greater than 0 seconds.".into());
    }
    if span > MAX_GIF_DURATION_SECS {
        return Err(format!(
            "GIF clip duration ({span:.1}s) exceeds the {MAX_GIF_DURATION_SECS:.0}s limit. Pass --start/--end or --section to pick a shorter clip."
        ));
    }

    if let Some(parent) = req.output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("Failed to create GIF output directory: {err}"))?;
    }

    let tmp_name = format!(".doclip_gif_{}.gif", unique_token());
    let tmp_path = req
        .output_path
        .parent()
        .map_or_else(|| PathBuf::from(&tmp_name), |p| p.join(&tmp_name));

    let filter = format!(
        "fps={},scale={}:-1:flags=lanczos,split[s0][s1];[s0]palettegen=stats_mode=diff[p];[s1][p]paletteuse=dither=bayer:bayer_scale=3",
        req.fps, req.width
    );

    let mut cmd = new_hidden_command(ffmpeg);
    cmd.args(["-y", "-hide_banner", "-loglevel", "error"]);
    if start > 0.0 {
        cmd.arg("-ss").arg(format!("{start:.3}"));
    }
    cmd.arg("-i").arg(&req.input_path);
    if req.end_secs.is_some() || start > 0.0 {
        cmd.arg("-t").arg(format!("{span:.3}"));
    }
    cmd.args(["-vf", &filter, "-loop", "0"]).arg(&tmp_path);

    let output = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|err| format!("Failed to run FFmpeg for GIF export: {err}"))?;
    if !output.status.success() {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!(
            "FFmpeg GIF conversion failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    if req.output_path.exists() {
        let _ = std::fs::remove_file(&req.output_path);
    }
    std::fs::rename(&tmp_path, &req.output_path)
        .map_err(|err| format!("Failed to finalize GIF file: {err}"))?;
    let size_bytes = std::fs::metadata(&req.output_path)
        .map(|m| m.len())
        .unwrap_or(0);

    Ok(GifResult {
        output_path: req.output_path.display().to_string(),
        width: req.width,
        fps: req.fps,
        duration_secs: span,
        size_bytes,
    })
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

    let probe = probe_output(tools, &dest_path)?;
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
        subtitles: Vec::new(),
    })
}

/// Start of the name of the file a compression writes before it replaces the original.
const COMPRESSION_FILE_PREFIX: &str = ".doclip_cmp_";

/// Whether a file found in a vault folder is unfinished work and not a clip: a hidden file, or one of
/// the parts `yt-dlp` downloads before joining them (`name.f137.mp4`, `name.temp.mp4`).
#[must_use]
pub fn is_work_file(file_name: &str) -> bool {
    if file_name.starts_with('.') {
        return true;
    }
    let lower = file_name.to_ascii_lowercase();
    if lower.ends_with(".part") || lower.ends_with(".ytdl") {
        return true;
    }
    let Some(tag) = Path::new(file_name)
        .file_stem()
        .and_then(|stem| Path::new(stem).extension())
        .and_then(|tag| tag.to_str())
    else {
        return false;
    };
    // The tag is `f` and the format id. One digit is left out: `monaco.f1.mp4` is a clip.
    let is_format_id = |id: &str| {
        let digits = id.bytes().take_while(u8::is_ascii_digit).count();
        digits >= 2
            || ["hls-", "dash-", "http-"]
                .iter()
                .any(|kind| id.starts_with(kind))
    };
    tag == "temp" || tag.strip_prefix('f').is_some_and(is_format_id)
}

/// Deletes what compressions interrupted more than a day ago left in `dir`.
pub fn remove_stale_compressions(dir: &Path) {
    remove_old_files(dir, COMPRESSION_FILE_PREFIX, SystemTime::now());
}

fn encode_compressed_copy(
    ffmpeg: &Path,
    source: &Path,
    dest: &Path,
    format: DownloadFormat,
) -> Result<(), String> {
    let mut cmd = new_hidden_command(ffmpeg);
    cmd.args(["-y", "-i"]).arg(source);
    match format {
        DownloadFormat::Mp4 | DownloadFormat::Mov => {
            let enc = select_video_encoder_args(ffmpeg);
            cmd.args(["-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2"])
                .args(&enc)
                .args(["-c:a", "aac", "-b:a", "96k", "-movflags", "+faststart"]);
        }
        DownloadFormat::Mkv => {
            let enc = select_video_encoder_args(ffmpeg);
            cmd.args(["-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2"])
                .args(&enc)
                .args(["-c:a", "aac", "-b:a", "96k"]);
        }
        DownloadFormat::Webm => {
            cmd.args([
                "-vf",
                "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                "-c:v",
                "libvpx-vp9",
                "-crf",
                "32",
                "-b:v",
                "0",
                "-c:a",
                "libopus",
                "-b:a",
                "96k",
            ]);
        }
        DownloadFormat::Mp3 => {
            cmd.args(["-vn", "-c:a", "libmp3lame", "-q:a", MP3_VBR_QUALITY]);
        }
        DownloadFormat::M4a | DownloadFormat::Aac => {
            cmd.args(["-vn", "-c:a", "aac", "-b:a", "128k"]);
        }
        DownloadFormat::Ogg => {
            cmd.args(["-vn", "-c:a", "libvorbis", "-q:a", "4"]);
        }
        DownloadFormat::Opus => {
            cmd.args(["-vn", "-c:a", "libopus", "-b:a", "96k"]);
        }
        DownloadFormat::Flac | DownloadFormat::Wav => {
            return Err("Lossless audio formats (FLAC/WAV) are not lossy-compressed.".into());
        }
    }
    let output = cmd
        .arg(dest)
        .output()
        .map_err(|err| format!("Failed to execute FFmpeg compression: {err}"))?;
    if !output.status.success() || !dest.is_file() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let snippet = stderr.lines().last().unwrap_or("FFmpeg error").trim();
        return Err(format!("Compression failed: {snippet}"));
    }
    Ok(())
}

/// Within 1 second or 1 percent, whichever is larger.
fn durations_match(source_secs: f64, result_secs: f64) -> bool {
    (source_secs - result_secs).abs() <= (source_secs * 0.01).max(1.0)
}

/// Refuses a compressed copy that lost part of the original. Without `ffprobe`, or for a source of
/// unknown duration, there is nothing to compare.
fn ensure_same_duration(
    tools: &MediaTools,
    source: &Path,
    result: &Path,
    format: DownloadFormat,
) -> Result<(), String> {
    let source_secs = probe_local_media(tools, source)?.duration_secs;
    let result_secs = probe_local_media(tools, result)?.duration_secs;
    if source_secs <= 0.0 || durations_match(source_secs, result_secs) {
        return Ok(());
    }
    // The duration of a VBR MP3 without a Xing header is a guess from its first frames.
    if format == DownloadFormat::Mp3
        && audio_packets_end(tools, source)
            .is_some_and(|measured_secs| durations_match(measured_secs, result_secs))
    {
        return Ok(());
    }
    Err(format!(
        "The compressed version has {result_secs:.1}s instead of {source_secs:.1}s, so it was discarded. The original was kept."
    ))
}

/// Instant where the last audio packet ends. It reads the whole file, unlike a normal probe.
fn audio_packets_end(tools: &MediaTools, path: &Path) -> Option<f64> {
    let output = new_hidden_command(tools.ffprobe.as_deref()?)
        .args(["-v", "error", "-select_streams", "a:0"])
        .args(["-show_entries", "packet=pts_time,duration_time"])
        .args(["-of", "csv=p=0"])
        .arg(path)
        .output()
        .ok()?;
    let listing = String::from_utf8_lossy(&output.stdout);
    let (start, duration) = listing
        .lines()
        .rfind(|line| !line.trim().is_empty())?
        .split_once(',')?;
    Some(start.trim().parse::<f64>().ok()? + duration.trim().parse::<f64>().unwrap_or(0.0))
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
    if !path.is_file() {
        return Err(format!("Media file not found: {}", path.display()));
    }
    let original_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if format.is_lossless() {
        return Ok(CompressResult {
            original_bytes,
            final_bytes: original_bytes,
            saved_bytes: 0,
            width: 0,
            height: 0,
            replaced: false,
        });
    }
    let ffmpeg = tools.ffmpeg.as_deref().ok_or_else(|| {
        "FFmpeg not found. Install FFmpeg to compress videos and audios.".to_string()
    })?;
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let tmp_path = work_file_path(parent, format.extension());

    let outcome = encode_compressed_copy(ffmpeg, path, &tmp_path, format).and_then(|()| {
        let tmp_bytes = std::fs::metadata(&tmp_path).map(|m| m.len()).unwrap_or(0);
        if tmp_bytes == 0 || tmp_bytes >= original_bytes {
            return Ok(None);
        }
        ensure_same_duration(tools, path, &tmp_path, format)?;
        // Never copied over the original: a crash half way would leave the only copy broken.
        crate::store::retry_while_locked(|| std::fs::rename(&tmp_path, path)).map_err(|err| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            format!(
                "Could not replace '{name}' with its compressed version, the file is in use ({err}). The original was kept."
            )
        })?;
        Ok(Some(tmp_bytes))
    });
    if !matches!(outcome, Ok(Some(_))) {
        let _ = std::fs::remove_file(&tmp_path);
    }
    let compressed_bytes = outcome?;
    let final_bytes = compressed_bytes.unwrap_or(original_bytes);

    let probe = probe_local_media(tools, path).unwrap_or(MediaProbe {
        size_bytes: final_bytes,
        ..MediaProbe::default()
    });
    Ok(CompressResult {
        original_bytes,
        final_bytes,
        saved_bytes: original_bytes.saturating_sub(final_bytes),
        width: probe.width,
        height: probe.height,
        replaced: compressed_bytes.is_some(),
    })
}

/// Name an import gets from what the user typed, or from the source file when nothing was typed.
/// Unlike other operations it repairs a name that is too short or too long instead of refusing it.
#[must_use]
pub fn import_stem(custom_name: Option<&str>, source_path: &Path) -> String {
    let raw_name = custom_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| source_path.file_stem().and_then(|s| s.to_str()))
        .unwrap_or("uploaded_clip");
    validate_asset_name(raw_name).unwrap_or_else(|_| {
        let fallback = sanitize_filename(raw_name, "clip");
        if fallback.chars().count() < 4 {
            format!("clip_{fallback}")
        } else {
            fallback
        }
    })
}

/// Imports a local video (`.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, ...) or audio
/// (`.mp3`, `.wav`, `.m4a`, `.ogg`, `.flac`, ...) into a Vault folder, enforcing the 2-hour
/// ceiling and automatically compressing it into compact `.mp4` or `.mp3` format.
///
/// # Errors
/// Returns an error if the format is unsupported, duration > 2 hours, or FFmpeg conversion fails.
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

    let stem = import_stem(custom_name, source_path);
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
        if format.is_video() {
            let enc = select_video_encoder_args(ffmpeg);
            cmd.args(["-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2"])
                .args(&enc)
                .args(["-c:a", "aac", "-b:a", "96k", "-movflags", "+faststart"]);
        } else {
            cmd.args(["-vn", "-c:a", "libmp3lame", "-q:a", MP3_VBR_QUALITY]);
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
    let thumbnail_path = if format.is_video() {
        let _ = std::fs::create_dir_all(thumb_dir);
        let candidate = new_poster_path(thumb_dir);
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
        subtitles: Vec::new(),
    })
}

/// Copies a clip to `dir/<name>.<ext>`. It is written aside and renamed, so that a stop half way
/// leaves a work file and never half a clip.
///
/// # Errors
/// Returns a Portuguese error message when the file cannot be copied.
pub fn copy_clip(source: &Path, dir: &Path, name: &str, ext: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir)
        .map_err(|err| format!("Erro ao preparar pasta de destino: {err}"))?;
    let dest = dir.join(format!("{name}.{ext}"));
    if dest.exists() {
        return Err(format!(
            "File '{name}.{ext}' already exists. Choose a unique name."
        ));
    }
    let partial = work_file_path(dir, ext);
    std::fs::copy(source, &partial)
        .and_then(|_| std::fs::rename(&partial, &dest))
        .map_err(|err| {
            let _ = std::fs::remove_file(&partial);
            format!("Erro ao copiar arquivo para a nova pasta: {err}")
        })?;
    Ok(dest)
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
    fn programs_are_not_taken_from_the_app_folder_or_a_relative_one() {
        let root = tempfile::tempdir().expect("temp dir");
        let file_name = format!("gh{}", std::env::consts::EXE_SUFFIX);
        let app_dir = root.path().join("Downloads");
        let tools = root.path().join("tools");
        for dir in [&app_dir, &tools] {
            std::fs::create_dir_all(dir).expect("create dir");
            std::fs::write(dir.join(&file_name), b"").expect("write program");
        }
        let skipped = [app_dir.clone()];

        assert_eq!(
            find_in_dirs([app_dir.clone(), tools.clone()], "gh", &skipped),
            Some(tools.join(&file_name))
        );
        assert_eq!(
            find_in_dirs([app_dir.join("..").join("Downloads")], "gh", &skipped),
            None
        );
        assert_eq!(find_in_dirs([PathBuf::from(".")], "Cargo", &[]), None);
    }

    #[test]
    fn two_jobs_at_the_same_instant_get_their_own_temporary_files() {
        let dir = Path::new("folder");
        let names: std::collections::HashSet<PathBuf> = std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        (0..200)
                            .map(|_| work_file_path(dir, "mp3"))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|job| job.join().expect("thread"))
                .collect()
        });

        assert_eq!(names.len(), 8 * 200);
        assert!(
            names.iter().all(|name| {
                is_work_file(&name.file_name().unwrap_or_default().to_string_lossy())
            })
        );
    }

    #[test]
    fn output_template_escapes_percent_signs() {
        let dir = Path::new("exports/100%_hits/audio");
        let template = ytdlp_output_template(dir, "clip_50%_(mix)");
        assert!(template.ends_with(".%(ext)s"), "{template}");
        assert!(template.contains("100%%_hits"), "{template}");
        assert!(template.contains("clip_50%%_(mix).%(ext)s"), "{template}");
    }

    #[test]
    fn only_an_mp3_above_the_download_quality_is_compressed_again() {
        // A minute at 128 kbit/s and at 320 kbit/s.
        assert!(!is_oversized_mp3(960_000, 60.0));
        assert!(is_oversized_mp3(2_400_000, 60.0));
        assert!(!is_oversized_mp3(2_400_000, 0.0));
    }

    #[test]
    fn a_refusal_for_too_many_requests_is_told_apart() {
        for stderr in [
            "ERROR: [youtube] abc: Unable to download: HTTP Error 429: Too Many Requests",
            "ERROR: [youtube] abc: Sign in to confirm you\u{2019}re not a bot.",
            "ERROR: unable to download video data: HTTP Error 403: Forbidden",
        ] {
            assert!(is_throttled_error(stderr), "{stderr}");
        }
        for stderr in [
            "ERROR: [youtube] abc: Sign in to confirm your age.",
            "ERROR: [youtube] abc: Video unavailable",
        ] {
            assert!(!is_throttled_error(stderr), "{stderr}");
        }
    }

    #[test]
    fn a_playlists_page_lists_playlists() {
        let listing = parse_collection(
            br#"{"_type": "playlist", "title": "Name - Playlists", "channel": "Name", "entries": [
                {"_type": "url", "ie_key": "YoutubeTab", "title": "First",
                 "url": "https://www.youtube.com/playlist?list=PL1"},
                {"_type": "url", "ie_key": "YoutubeTab", "title": null,
                 "url": "https://www.youtube.com/playlist?list=PL2"},
                null
            ]}"#,
        )
        .expect("listing");

        assert_eq!(listing.owner, "Name");
        assert_eq!(listing.unavailable, 1);
        assert_eq!(
            listing.items,
            CollectionItems::Playlists(vec![ListedPlaylist {
                title: "First".into(),
                url: "https://www.youtube.com/playlist?list=PL1".into(),
                videos: None,
            }])
        );
    }

    #[test]
    fn a_playlist_counts_private_and_deleted_videos_apart() {
        let listing = parse_collection(
            br#"{"title": "Mix", "uploader": "Someone", "entries": [
                {"ie_key": "Youtube", "id": "aaa", "title": "Song", "duration": 61,
                 "url": "https://www.youtube.com/watch?v=aaa"},
                {"ie_key": "Youtube", "id": "bbb", "title": "[Private video]"},
                {"ie_key": "Youtube", "id": "ccc", "title": "[Deleted video]"},
                {"ie_key": "Youtube", "id": "ddd", "title": "Now", "live_status": "is_live"}
            ]}"#,
        )
        .expect("listing");

        assert_eq!(listing.owner, "Someone");
        assert_eq!(listing.unavailable, 2);
        let CollectionItems::Videos(videos) = listing.items else {
            panic!("a playlist holds videos");
        };
        assert_eq!(videos.len(), 2);
        assert_eq!((videos[0].duration_secs, videos[0].is_live), (61.0, false));
        assert_eq!(videos[1].url, "https://www.youtube.com/watch?v=ddd");
        assert!(videos[1].is_live);
    }

    #[test]
    fn each_tab_of_a_channel_is_a_playlist() {
        let listing = parse_collection(
            br#"{"title": "Name", "channel": "Name", "entries": [
                {"_type": "playlist", "title": "Name - Videos",
                 "webpage_url": "https://www.youtube.com/@name/videos",
                 "entries": [{"ie_key": "Youtube", "id": "aaa", "title": "Song"}]},
                {"_type": "playlist", "title": "Name - Shorts",
                 "webpage_url": "https://www.youtube.com/@name/shorts",
                 "entries": [{"ie_key": "Youtube", "id": "bbb", "title": "[Private video]"}]}
            ]}"#,
        )
        .expect("listing");

        let CollectionItems::Playlists(tabs) = listing.items else {
            panic!("a channel holds its tabs");
        };
        let counts: Vec<(&str, usize, usize)> = tabs
            .iter()
            .map(|tab| {
                let listed = tab.videos.as_ref().expect("already listed");
                (tab.title.as_str(), listed.videos.len(), listed.unavailable)
            })
            .collect();
        assert_eq!(counts, [("Name - Videos", 1, 0), ("Name - Shorts", 0, 1)]);
    }

    #[test]
    fn a_single_video_and_invalid_or_private_urls_are_not_listed() {
        assert!(parse_collection(br#"{"title": "Song", "id": "aaa"}"#).is_err());
        let tools = MediaTools::default();
        for url in [
            "https://127.0.0.1/playlist",
            "http://localhost/list",
            "https://vimeo.com/channels/x",
            "--exec=calc",
            "",
        ] {
            assert!(list_collection(&tools, url).is_err(), "{url}");
        }
    }

    #[test]
    fn the_same_video_is_recognised_in_any_form_of_address() {
        for url in [
            "https://youtu.be/dQw4w9WgXcQ?si=abc",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=PL1&index=2",
            "https://music.youtube.com/watch?list=PL1&v=dQw4w9WgXcQ#t=1",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "http://youtube.com/embed/dQw4w9WgXcQ",
        ] {
            assert_eq!(
                youtube_video_id(url).as_deref(),
                Some("dQw4w9WgXcQ"),
                "{url}"
            );
        }
        for url in [
            "https://www.youtube.com/playlist?list=PL1",
            "https://www.youtube.com/@name",
            "https://vimeo.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/",
        ] {
            assert_eq!(youtube_video_id(url), None, "{url}");
        }
    }

    #[test]
    fn finds_the_published_hash_of_the_right_file() {
        let hash = "AB".repeat(32);
        let sums = format!(
            "{}  yt-dlp\n{hash}  yt-dlp.exe\n{}  yt-dlp.exe.sig\nshort  yt-dlp_linux\n",
            "1".repeat(64),
            "2".repeat(64)
        );

        assert_eq!(published_sha256(&sums, "yt-dlp.exe"), Some("ab".repeat(32)));
        assert_eq!(published_sha256(&sums, "yt-dlp_macos"), None);
        assert_eq!(published_sha256(&sums, "yt-dlp_linux"), None);
        assert_eq!(published_sha256("", "yt-dlp.exe"), None);
    }

    #[test]
    #[ignore = "requires live internet access"]
    fn installs_the_verified_yt_dlp_over_an_old_one() {
        let dir = tempfile::tempdir().expect("temp dir");
        let old = dir
            .path()
            .join(format!("yt-dlp{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&old, b"old").expect("write old binary");

        let installed = install_yt_dlp_into(dir.path()).expect("install");

        assert_eq!(installed, old);
        let version = new_hidden_command(&installed)
            .arg("--version")
            .output()
            .expect("run yt-dlp");
        assert!(version.status.success());
        assert_eq!(std::fs::read_dir(dir.path()).expect("read dir").count(), 1);
    }

    #[cfg(windows)]
    #[test]
    fn windows_tools_have_a_full_path() {
        let cmd = system_tool("cmd.exe", "cmd");
        assert!(cmd.is_absolute() && cmd.is_file(), "{cmd:?}");
        // One that is missing must fail to start, not be searched by its bare name.
        assert!(system_tool("doclip-none.exe", "doclip-none").is_absolute());
    }

    #[test]
    fn unfinished_downloads_and_compressions_are_not_clips() {
        for work in [
            ".doclip_cmp_1.mp4",
            "a.f137.mp4",
            "a.f251-drc.mp3",
            "a.fhls-1080.mp4",
            "a.temp.mp4",
        ] {
            assert!(is_work_file(work), "{work}");
        }
        for clip in [
            "a.mp4",
            "f137.mp4",
            "temp.mp4",
            "monaco.f1.mp4",
            "john.frank.mp4",
        ] {
            assert!(!is_work_file(clip), "{clip}");
        }
    }

    #[test]
    fn a_compressed_copy_may_differ_by_a_second_or_one_percent() {
        assert!(durations_match(10.0, 9.0));
        assert!(!durations_match(10.0, 8.9));
        assert!(durations_match(7200.0, 7130.0));
        assert!(!durations_match(7200.0, 7100.0));
        assert!(!durations_match(60.0, 0.0));
    }

    #[test]
    fn posters_come_from_a_tenth_of_the_video() {
        for (duration, seek) in [
            (0.0, 1.0),
            (0.5, 0.25),
            (10.0, 1.0),
            (60.0, 6.0),
            (7200.0, 30.0),
        ] {
            assert!(
                (poster_seek_secs(duration) - seek).abs() < 1e-9,
                "{duration}"
            );
        }
    }

    #[test]
    fn split_generates_every_part_unless_some_are_picked() {
        let plan = plan_60s_splits(145.0).expect("2m25s splits");

        assert_eq!(select_split_segments(&plan, None), Ok(plan.clone()));
        let picked = select_split_segments(&plan, Some(&[3, 1, 3])).expect("known parts");
        let indexes: Vec<usize> = picked.iter().map(|seg| seg.index).collect();
        assert_eq!(indexes, [1, 3]);
        assert_eq!(
            split_part_stem("clip", picked[1].index, plan.len()),
            "clip_parte03"
        );
    }

    #[test]
    fn split_rejects_an_empty_or_unknown_part_selection() {
        let plan = plan_60s_splits(145.0).expect("2m25s splits");

        assert!(select_split_segments(&plan, Some(&[])).is_err());
        assert!(select_split_segments(&plan, Some(&[4])).is_err());
        assert!(select_split_segments(&plan, Some(&[0, 1])).is_err());
    }

    #[test]
    fn split_names_are_known_before_encoding() {
        assert_eq!(
            planned_split_stems("clip", 145.0, Some(&[1, 3])),
            Ok(vec!["clip_parte01".into(), "clip_parte03".into()])
        );
        assert_eq!(
            planned_split_stems("clip", 145.0, None).map(|names| names.len()),
            Ok(3)
        );
        assert!(planned_split_stems("clip", 30.0, None).is_err());
        // 120 characters are a valid name, but not once "_parte01" is added to 121.
        assert!(planned_split_stems(&"a".repeat(120), 145.0, None).is_ok());
        assert!(planned_split_stems(&"a".repeat(121), 145.0, None).is_err());
    }

    #[test]
    fn filmstrip_frames_cover_the_whole_clip() {
        assert_eq!(filmstrip_timestamp(160.0, 0), 5.0);
        assert_eq!(filmstrip_timestamp(160.0, FILMSTRIP_FRAMES - 1), 155.0);
        assert_eq!(filmstrip_index_at(160.0, 0.0), 0);
        assert_eq!(filmstrip_index_at(160.0, 75.0), 7);
        assert_eq!(filmstrip_index_at(160.0, 160.0), FILMSTRIP_FRAMES - 1);
        assert_eq!(filmstrip_index_at(0.0, 10.0), 0);
    }

    #[test]
    fn filmstrip_skips_missing_videos_and_out_of_range_frames() {
        let tools = MediaTools::default();
        let missing = Path::new("no-such-video.mp4");
        let cache = Path::new("no-such-cache");

        assert_eq!(filmstrip_frame(&tools, missing, cache, 60.0, 0), None);
        assert_eq!(
            filmstrip_frame(&tools, missing, cache, 60.0, FILMSTRIP_FRAMES),
            None
        );
    }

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

    #[test]
    fn progress_keeps_going_past_a_line_that_is_not_utf8() {
        let output = b"DOCLIP_PCT: 10.0%\n[download] Destination: Jos\xE9\\a\xE7\xE3o.mp4\r\nDOCLIP_PCT: 55.5%\r\nDOCLIP_PCT:100.0%";
        let mut seen = Vec::new();

        read_ytdlp_progress(&output[..], |pct| seen.push(pct));

        assert_eq!(seen, [10.0, 55.5, 100.0]);
    }

    #[test]
    fn live_streams_are_refused_and_a_missing_duration_is_not() {
        let check = |json: &str| {
            ensure_not_live(&serde_json::from_str::<YtDlpJson>(json).expect("probe json"))
        };

        assert!(check(r#"{"title":"radio","is_live":true}"#).is_err());
        assert!(check(r#"{"title":"radio","live_status":"is_live"}"#).is_err());
        assert!(check(r#"{"title":"show","is_live":false,"live_status":"is_upcoming"}"#).is_err());
        assert!(check(r#"{"title":"clip"}"#).is_ok());
        assert!(check(r#"{"title":"clip","is_live":null,"live_status":null}"#).is_ok());
        assert!(check(r#"{"title":"vod","is_live":false,"live_status":"was_live"}"#).is_ok());
    }

    #[test]
    fn a_three_hour_video_survives_container_rounding() {
        assert!(validate_downloaded_duration(10_800.0).is_ok());
        assert!(validate_downloaded_duration(10_802.0).is_ok());
        assert!(validate_downloaded_duration(10_802.1).is_err());
        assert!(validate_downloaded_duration(0.0).is_err());
    }

    #[test]
    fn pruning_removes_only_old_previews() {
        let dir = tempfile::tempdir().expect("temp dir");
        let now = SystemTime::now();
        let add = |name: &str, age: Duration| {
            let path = dir.path().join(name);
            let file = std::fs::File::create(&path).expect("create file");
            file.set_modified(now - age).expect("set modified time");
            path
        };
        let hour = Duration::from_secs(60 * 60);
        let old_preview = add("remote_preview_1.jpg", hour * 25);
        let recent_preview = add("remote_preview_2.jpg", hour * 23);
        let old_thumbnail = add("my_clip.jpg", hour * 500);

        remove_old_files(dir.path(), PREVIEW_PREFIX, now);

        assert!(!old_preview.exists());
        assert!(recent_preview.exists());
        assert!(old_thumbnail.exists());
    }

    #[test]
    fn audio_sources_and_out_of_range_trims_are_refused() {
        assert!(ensure_video_source(Path::new("faixa.mp3")).is_err());
        assert!(ensure_video_source(Path::new("faixa.wav")).is_err());
        assert!(ensure_video_source(Path::new("clipe.mp4")).is_ok());

        let trim = |end| TrimRange {
            start_secs: 0.0,
            end_secs: end,
        };
        assert!(ensure_trim_fits(trim(200.4), 200.0).is_ok());
        assert!(ensure_trim_fits(trim(5000.0), 200.0).is_err());
    }

    const FORBIDDEN: &str = "ERROR: unable to download video data: HTTP Error 403: Forbidden";

    /// Runs the retry loop over scripted outcomes (the last one repeats) and counts the attempts.
    fn run_scripted(outcomes: &[Result<(), &'static str>]) -> (Result<(), &'static str>, usize) {
        let mut attempts = 0;
        let result = retry_on_http_403(
            Duration::ZERO,
            || {
                let outcome = outcomes[attempts.min(outcomes.len() - 1)];
                attempts += 1;
                outcome
            },
            |run| matches!(run, Err(stderr) if is_http_403_error(stderr)),
        );
        (result, attempts)
    }

    #[test]
    fn retries_http_403_up_to_five_attempts() {
        assert_eq!(run_scripted(&[Err(FORBIDDEN)]), (Err(FORBIDDEN), 5));
        assert!(format_ytdlp_error(FORBIDDEN, Lang::Pt).contains("5 tentativas"));
        assert!(format_ytdlp_error(FORBIDDEN, Lang::En).contains("5 attempts"));
        assert!(format_ytdlp_error(FORBIDDEN, Lang::Es).contains("5 intentos"));
        // 403 error must not tell users to configure cookies.
        for &lang in Lang::all() {
            assert!(!error_suggests_cookies(&format_ytdlp_error(
                FORBIDDEN, lang
            )));
        }
    }

    #[test]
    fn stops_retrying_once_an_attempt_succeeds() {
        assert_eq!(
            run_scripted(&[Err(FORBIDDEN), Err(FORBIDDEN), Ok(())]),
            (Ok(()), 3)
        );
    }

    #[test]
    fn does_not_retry_other_failures() {
        let private = "ERROR: [youtube] x: Private video";
        assert_eq!(run_scripted(&[Err(private)]), (Err(private), 1));
    }

    #[test]
    fn reddit_embed_fixture_extracts_video_id_packaged_json_and_poster() {
        // Sanitized snippet from a real embed.reddit.com video post (no usernames).
        let html = r#"
            <a href="https://www.reddit.com/r/aww/comments/90bu6w/sample_post/?utm_source=embedv2&amp;utm_content=post_title">Sample</a>
            <shreddit-player src="https://v.redd.it/gyh95hiqc0b11/HLSPlaylist.m3u8?f=hd%2CsubsAll&amp;v=1"
                poster="https://external-preview.redd.it/sample-poster.png?width=640&amp;format=pjpg"
                packaged-media-json="{&quot;playbackMp4s&quot;:{&quot;duration&quot;:14,&quot;permutations&quot;:[{&quot;source&quot;:{&quot;dimensions&quot;:{&quot;height&quot;:480,&quot;width&quot;:270}}},{&quot;source&quot;:{&quot;dimensions&quot;:{&quot;height&quot;:720,&quot;width&quot;:404}}}]}}">
            </shreddit-player>
        "#;
        let parsed = parse_reddit_embed_html(html, Some("90bu6w")).expect("native video");
        assert_eq!(
            parsed,
            RedditEmbedContent::NativeVideo {
                video_id: "gyh95hiqc0b11".into(),
                duration_secs: 14.0,
                width: 404,
                height: 720,
                poster_url: Some(
                    "https://external-preview.redd.it/sample-poster.png?width=640&format=pjpg"
                        .into()
                ),
                canonical_post_url: Some(
                    "https://www.reddit.com/r/aww/comments/90bu6w/sample_post/".into()
                ),
            }
        );
    }

    #[test]
    fn reddit_embed_ignores_v_redd_it_link_asset_urls() {
        // Sanitized snippet from a text post with inline rich-text video (`v.redd.it/link/...`).
        let html = r#"
            <shreddit-player src="https://v.redd.it/link/wzqkxp/asset/ln81tq2lyhk91/HLSPlaylist.m3u8?v=1">
                <source src="https://v.redd.it/link/wzqkxp/asset/ln81tq2lyhk91/HLSPlaylist.m3u8" />
            </shreddit-player>
        "#;
        assert_eq!(
            parse_reddit_embed_html(html, Some("wzqkxp")),
            Err(RedditResolveError::NoVideo)
        );
    }

    #[test]
    fn reddit_embed_handles_no_video_deleted_crosspost_and_external_links() {
        let image_post = r#"data-ctx="{&quot;post&quot;:{&quot;id&quot;:&quot;t3_a1b2c3&quot;,&quot;url&quot;:&quot;https://i.redd.it/sample123.jpg&quot;,&quot;nsfw&quot;:false}}""#;
        assert_eq!(
            parse_reddit_embed_html(image_post, Some("a1b2c3")),
            Err(RedditResolveError::NoVideo)
        );

        let not_found = r#"<link href="https://www.reddit.com/svc/events/preload-head?pageType=page_not_found&amp;ts=1" />"#;
        assert_eq!(
            parse_reddit_embed_html(not_found, Some("missing")),
            Err(RedditResolveError::RemovedOrPrivate)
        );

        let deleted_undefined = r#"data-ctx="{&quot;post&quot;:{&quot;id&quot;:&quot;t3_63945x&quot;,&quot;url&quot;:&quot;https://www.reddit.com/r/videos/comments/63945x/undefined&quot;}}""#;
        assert_eq!(
            parse_reddit_embed_html(deleted_undefined, Some("63945x")),
            Err(RedditResolveError::RemovedOrPrivate)
        );

        let youtube_post = r#"data-ctx="{&quot;post&quot;:{&quot;id&quot;:&quot;t3_345123&quot;,&quot;url&quot;:&quot;https://www.youtube.com/watch?v=jNQXAC9IVRw&quot;,&quot;nsfw&quot;:false}}""#;
        assert_eq!(
            parse_reddit_embed_html(youtube_post, Some("345123")),
            Ok(RedditEmbedContent::ExternalMedia {
                platform: MediaPlatform::YouTube,
                url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".into(),
                canonical_post_url: None,
            })
        );

        let crosspost = r#"data-ctx="{&quot;post&quot;:{&quot;id&quot;:&quot;t3_child1&quot;,&quot;url&quot;:&quot;https://www.reddit.com/r/aww/comments/90bu6w/orig/&quot;}}""#;
        assert_eq!(
            parse_reddit_embed_html(crosspost, Some("child1")),
            Ok(RedditEmbedContent::Crosspost {
                target_url: "https://www.reddit.com/r/aww/comments/90bu6w/orig/".into(),
            })
        );
    }

    #[test]
    fn reddit_embed_rejects_pages_above_four_megabytes() {
        let huge = "a".repeat(REDDIT_MAX_PAGE_BYTES + 1);
        assert_eq!(
            parse_reddit_embed_html(&huge, Some("abc123")),
            Err(RedditResolveError::PageTooLarge)
        );
    }

    #[test]
    fn reddit_redirect_validation_blocks_other_hosts_and_plain_http() {
        let start = "https://www.reddit.com/r/aww/s/AbCdEf1234";
        assert_eq!(
            validate_reddit_redirect(start, "https://www.reddit.com/r/aww/comments/90bu6w/slug/"),
            Ok("https://www.reddit.com/r/aww/comments/90bu6w/slug/".into())
        );
        assert_eq!(
            validate_reddit_redirect(start, "/r/aww/comments/90bu6w/slug/"),
            Ok("https://www.reddit.com/r/aww/comments/90bu6w/slug/".into())
        );
        for bad in [
            "https://evil.example/r/aww/comments/90bu6w/",
            "https://reddit.com.evil.example/r/aww/comments/90bu6w/",
            "http://www.reddit.com/r/aww/comments/90bu6w/",
            "//evil.example/path",
            "file:///etc/passwd",
            "",
        ] {
            assert_eq!(
                validate_reddit_redirect(start, bad),
                Err(RedditResolveError::UnsafeRedirect),
                "{bad}"
            );
        }
    }

    #[test]
    fn classifies_every_supported_reddit_url_form() {
        assert_eq!(
            classify_reddit_url("https://www.reddit.com/r/aww/comments/90bu6w/sample/"),
            Ok(RedditUrlKind::Post {
                subreddit: Some("aww".into()),
                post_id: "90bu6w".into(),
            })
        );
        assert_eq!(
            classify_reddit_url("https://old.reddit.com/r/videos/comments/6rrwyj/slug/?utm=1"),
            Ok(RedditUrlKind::Post {
                subreddit: Some("videos".into()),
                post_id: "6rrwyj".into(),
            })
        );
        assert_eq!(
            classify_reddit_url("https://new.reddit.com/r/videos/comments/6rrwyj/"),
            Ok(RedditUrlKind::Post {
                subreddit: Some("videos".into()),
                post_id: "6rrwyj".into(),
            })
        );
        assert_eq!(
            classify_reddit_url("https://redd.it/90bu6w"),
            Ok(RedditUrlKind::Post {
                subreddit: None,
                post_id: "90bu6w".into(),
            })
        );
        assert_eq!(
            classify_reddit_url("https://v.redd.it/zv89llsvexdz"),
            Ok(RedditUrlKind::DirectVideo {
                video_id: "zv89llsvexdz".into(),
            })
        );
        assert_eq!(
            classify_reddit_url("https://v.redd.it/zv89llsvexdz/HLSPlaylist.m3u8"),
            Ok(RedditUrlKind::DirectVideo {
                video_id: "zv89llsvexdz".into(),
            })
        );
        assert_eq!(
            classify_reddit_url("https://www.reddit.com/r/aww/s/AbCd1234"),
            Ok(RedditUrlKind::ShortShare {
                https_url: "https://www.reddit.com/r/aww/s/AbCd1234".into(),
            })
        );
        assert_eq!(
            classify_reddit_url("https://v.redd.it/link/wzqkxp/asset/abc/HLSPlaylist.m3u8"),
            Err(RedditResolveError::NoVideo)
        );
        assert_eq!(
            classify_reddit_url("https://www.reddit.com/r/aww/"),
            Err(RedditResolveError::NotAPost)
        );
    }

    #[test]
    fn cookies_are_always_tried_last() {
        let mut calls = Vec::new();
        let res = run_cookies_last(
            true,
            |with_cookies| -> Result<&'static str, ()> {
                calls.push(with_cookies);
                Ok("ok")
            },
            |_| false,
        );
        assert_eq!(res, Ok("ok"));
        assert_eq!(calls, [false]);

        let mut auth_calls = Vec::new();
        let res = run_cookies_last(
            true,
            |with_cookies| -> Result<&'static str, ()> {
                auth_calls.push(with_cookies);
                Ok(if with_cookies { "ok" } else { "login required" })
            },
            |out| *out == "login required",
        );
        assert_eq!(res, Ok("ok"));
        assert_eq!(auth_calls, [false, true]);

        let mut no_cookie_calls = Vec::new();
        let res = run_cookies_last(
            false,
            |with_cookies| -> Result<&'static str, ()> {
                no_cookie_calls.push(with_cookies);
                Ok("login required")
            },
            |out| *out == "login required",
        );
        assert_eq!(res, Ok("login required"));
        assert_eq!(no_cookie_calls, [false]);
    }

    #[test]
    fn managed_yt_dlp_updates_at_most_once_per_day_and_never_touches_user_copy() {
        let tmp = tempfile::tempdir().expect("temp dir");
        let managed_dir = tmp.path().join("managed");
        let user_dir = tmp.path().join("user");
        std::fs::create_dir_all(&managed_dir).expect("managed dir");
        std::fs::create_dir_all(&user_dir).expect("user dir");
        let managed_bin = managed_dir.join("yt-dlp.exe");
        let user_bin = user_dir.join("yt-dlp.exe");
        std::fs::write(&managed_bin, b"old").expect("write managed");
        std::fs::write(&user_bin, b"user").expect("write user");

        let day1 = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let site_break = "ERROR: Unable to extract nsig function";
        let mut updates = 0usize;

        // 1. User-installed yt-dlp is never updated.
        assert!(!try_auto_update_with(
            &user_bin,
            &managed_dir,
            site_break,
            day1,
            |_| {
                updates += 1;
                Ok(true)
            }
        ));
        assert_eq!(updates, 0);

        // 2. Auth, removed, geo-blocked, and length errors never trigger an update.
        for non_update in [
            "ERROR: Account authentication is required",
            "ERROR: Video unavailable",
            "ERROR: This video is not available in your country",
            "ERROR: Exceeds the maximum 2-hour limit",
            "ERROR: Failed to resolve host",
        ] {
            assert!(
                !try_auto_update_with(&managed_bin, &managed_dir, non_update, day1, |_| {
                    updates += 1;
                    Ok(true)
                }),
                "{non_update}"
            );
        }
        assert_eq!(updates, 0);

        // 3. First eligible site failure updates the managed binary once.
        assert!(try_auto_update_with(
            &managed_bin,
            &managed_dir,
            site_break,
            day1,
            |_| {
                updates += 1;
                Ok(true)
            }
        ));
        assert_eq!(updates, 1);

        // 4. Second failure within 24 hours does NOT update again.
        assert!(!try_auto_update_with(
            &managed_bin,
            &managed_dir,
            site_break,
            day1 + Duration::from_secs(3600),
            |_| {
                updates += 1;
                Ok(true)
            }
        ));
        assert_eq!(updates, 1);

        // 5. Next day (> 24h later) allows checking again.
        assert!(try_auto_update_with(
            &managed_bin,
            &managed_dir,
            site_break,
            day1 + Duration::from_secs(24 * 60 * 60 + 1),
            |_| {
                updates += 1;
                Ok(true)
            }
        ));
        assert_eq!(updates, 2);
    }

    #[test]
    fn plain_language_errors_translate_and_only_suggest_cookies_for_auth() {
        for &lang in Lang::all() {
            let removed = format_ytdlp_error("ERROR: Video unavailable", lang);
            let geo = format_ytdlp_error("ERROR: Video is not available in your country", lang);
            let auth = format_ytdlp_error("ERROR: Login required to view this video", lang);
            let offline = format_ytdlp_error("ERROR: Failed to resolve host", lang);

            assert!(!removed.is_empty() && !error_suggests_cookies(&removed));
            assert!(!geo.is_empty() && !error_suggests_cookies(&geo));
            assert!(!offline.is_empty() && !error_suggests_cookies(&offline));
            assert!(!auth.is_empty() && error_suggests_cookies(&auth));
            let drm = format_ytdlp_error("ERROR: This video is DRM protected (Widevine)", lang);
            assert!(!drm.is_empty() && !error_suggests_cookies(&drm));
        }
    }

    #[test]
    fn probes_qualities_and_subtitles_from_ytdlp_json() {
        let json = r#"{
            "title": "Demo 4K",
            "duration": 120.0,
            "width": 3840,
            "height": 2160,
            "formats": [
                {"height": 360, "vcodec": "avc1", "acodec": "none", "filesize": 5000000},
                {"height": 720, "vcodec": "avc1", "acodec": "none", "filesize": 15000000},
                {"height": 1080, "vcodec": "avc1", "acodec": "none", "filesize": 30000000},
                {"height": 2160, "vcodec": "vp9", "acodec": "none", "filesize": 120000000},
                {"height": null, "vcodec": "none", "acodec": "opus", "filesize": 2000000}
            ],
            "subtitles": {
                "en": [{"name": "English"}],
                "pt": [{"name": "Portuguese"}],
                "live_chat": [{"name": "Chat"}]
            },
            "automatic_captions": {
                "en": [{"name": "English"}],
                "es": [{"name": "Spanish"}]
            }
        }"#;
        let parsed: YtDlpJson = serde_json::from_str(json).expect("ytdlp json");
        let qualities = extract_available_qualities(&parsed.formats, 2160, 120.0);
        let heights: Vec<u32> = qualities.iter().map(|q| q.height).collect();
        assert_eq!(heights, [2160, 1080, 720, 360]);
        assert_eq!(qualities[0].estimated_bytes, Some(122_000_000));

        let subs = extract_subtitle_tracks(&parsed);
        assert_eq!(subs.len(), 3);
        assert_eq!(subs[0].lang, "en");
        assert!(!subs[0].auto_generated);
        assert_eq!(subs[1].lang, "pt");
        assert!(!subs[1].auto_generated);
        assert_eq!(subs[2].lang, "es");
        assert!(subs[2].auto_generated);
    }

    #[test]
    fn builds_format_and_subtitle_args_for_all_core_formats() {
        let mp4_720 = build_ytdlp_format_args(DownloadFormat::Mp4, Some(720));
        assert!(mp4_720.iter().any(|a| a.contains("[height<=720]")));
        assert!(mp4_720.contains(&"mp4".to_string()));

        let mkv_2160 = build_ytdlp_format_args(DownloadFormat::Mkv, Some(2160));
        assert!(mkv_2160.iter().any(|a| a.contains("[height<=2160]")));
        assert!(mkv_2160.contains(&"mkv".to_string()));

        let mov_auto = build_ytdlp_format_args(DownloadFormat::Mov, None);
        assert!(mov_auto.contains(&"--remux-video".to_string()));
        assert!(mov_auto.contains(&"mov".to_string()));

        let ogg = build_ytdlp_format_args(DownloadFormat::Ogg, None);
        assert!(ogg.contains(&"vorbis".to_string()));

        let flac = build_ytdlp_format_args(DownloadFormat::Flac, None);
        assert!(flac.contains(&"flac".to_string()));
        assert!(!flac.contains(&"--audio-quality".to_string()));

        let subs_only =
            build_ytdlp_subtitle_args(Some("pt-BR"), Some(SubtitleFormat::Vtt), true, true);
        assert!(subs_only.contains(&"--write-subs".to_string()));
        assert!(subs_only.contains(&"--write-auto-subs".to_string()));
        assert!(subs_only.contains(&"pt-BR".to_string()));
        assert!(subs_only.contains(&"vtt".to_string()));
        assert!(subs_only.contains(&"--skip-download".to_string()));
    }

    #[test]
    fn companion_subtitles_list_move_and_delete_with_clip() {
        let dir = tempfile::tempdir().expect("temp dir");
        let video_a = dir.path().join("my_clip.mp4");
        let sub_en = dir.path().join("my_clip.en.srt");
        let sub_pt = dir.path().join("my_clip.pt.vtt");
        let other = dir.path().join("other_clip.en.srt");
        std::fs::write(&video_a, b"vid").expect("write video");
        std::fs::write(&sub_en, b"1\n00:00:00,000 --> 00:00:01,000\nhi\n").expect("write en");
        std::fs::write(&sub_pt, b"WEBVTT\n\n00:00.000 --> 00:01.000\noi\n").expect("write pt");
        std::fs::write(&other, b"other").expect("write other");

        let listed = list_clip_subtitles(&video_a);
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].lang, "en");
        assert_eq!(listed[0].format, SubtitleFormat::Srt);
        assert_eq!(listed[1].lang, "pt");
        assert_eq!(listed[1].format, SubtitleFormat::Vtt);

        let moved_dir = dir.path().join("dest");
        let video_b = moved_dir.join("renamed_clip.mp4");
        move_clip_subtitles(&video_a, &video_b);
        assert!(!sub_en.exists());
        assert!(!sub_pt.exists());
        assert!(moved_dir.join("renamed_clip.en.srt").is_file());
        assert!(moved_dir.join("renamed_clip.pt.vtt").is_file());
        assert!(other.is_file());

        remove_clip_subtitles(&video_b);
        assert!(!moved_dir.join("renamed_clip.en.srt").exists());
        assert!(!moved_dir.join("renamed_clip.pt.vtt").exists());
        assert!(other.is_file());
    }

    #[test]
    fn lossless_formats_are_never_lossy_compressed() {
        let dir = tempfile::tempdir().expect("temp dir");
        let flac = dir.path().join("track.flac");
        std::fs::write(&flac, b"fLaC-demo").expect("write flac");
        let res = compress_media_in_place(&MediaTools::default(), &flac, DownloadFormat::Flac)
            .expect("lossless skip");
        assert!(!res.replaced);
        assert_eq!(res.saved_bytes, 0);
        assert_eq!(std::fs::read(&flac).expect("read"), b"fLaC-demo");
    }

    #[test]
    fn cancelling_active_download_kills_child_and_leaves_no_part_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        let vault_dir = dir.path().join("vault");
        let thumb_dir = dir.path().join("thumbs");
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let cancel_bg = std::sync::Arc::clone(&cancel);

        // Build a fake yt-dlp script that creates a .part file and sleeps long enough to cancel.
        #[cfg(windows)]
        let fake_ytdlp = {
            let script = dir.path().join("fake-yt-dlp.bat");
            let video_dir = vault_dir.join("video");
            std::fs::create_dir_all(&video_dir).expect("video dir");
            let part = video_dir.join("cancel_demo.mp4.part");
            std::fs::write(
                &script,
                format!(
                    "@echo off\r\necho DOCLIP_PCT: 25.0%%\r\necho partial>\"{}\"\r\nping -n 20 127.0.0.1 >nul\r\n",
                    part.display()
                ),
            )
            .expect("write bat");
            script
        };
        #[cfg(not(windows))]
        let fake_ytdlp = {
            use std::os::unix::fs::PermissionsExt as _;
            let script = dir.path().join("fake-yt-dlp.sh");
            let video_dir = vault_dir.join("video");
            std::fs::create_dir_all(&video_dir).expect("video dir");
            let part = video_dir.join("cancel_demo.mp4.part");
            std::fs::write(
                &script,
                format!(
                    "#!/bin/sh\necho 'DOCLIP_PCT: 25.0%'\necho partial > \"{}\"\nsleep 20\n",
                    part.display()
                ),
            )
            .expect("write sh");
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
                .expect("chmod");
            script
        };

        let trigger = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(350));
            cancel_bg.store(true, Ordering::Relaxed);
        });

        let tools = MediaTools {
            yt_dlp: Some(fake_ytdlp),
            ..MediaTools::default()
        };
        let probe = RemoteProbe {
            title: "Cancel Demo".into(),
            duration_secs: 30.0,
            width: 1280,
            height: 720,
            thumbnail_url: String::new(),
            uploader: String::new(),
            local_thumbnail: None,
            available_qualities: Vec::new(),
            subtitles: Vec::new(),
        };
        let req = DownloadRequest {
            platform: MediaPlatform::YouTube,
            url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".into(),
            custom_name: "cancel_demo".into(),
            format: DownloadFormat::Mp4,
            output_dir: vault_dir.clone(),
            thumb_dir,
            max_height: None,
            subtitle_lang: None,
            subtitle_format: None,
            subtitle_auto: false,
            subtitles_only: false,
            extra: DownloadExtraOptions::default(),
        };

        let res =
            download_from_platform_cancellable(&tools, &req, Some(probe), Some(&cancel), |_| {});
        let _ = trigger.join();

        let err = res.expect_err("must cancel");
        assert!(is_download_cancelled_error(&err), "unexpected error: {err}");
        let leftovers: Vec<_> = std::fs::read_dir(vault_dir.join("video"))
            .expect("read video dir")
            .flatten()
            .collect();
        assert!(leftovers.is_empty(), "leftover files: {leftovers:?}");
    }

    #[test]
    fn parse_scoop_shim_target_unwraps_paths_and_respects_args() {
        let shim_dir = Path::new(r"C:\Users\demo\scoop\shims");

        assert_eq!(
            parse_scoop_shim_target(
                "path = \"C:\\Users\\demo\\scoop\\apps\\yt-dlp\\current\\yt-dlp.exe\"\r\n",
                shim_dir,
            ),
            Some(PathBuf::from(
                r"C:\Users\demo\scoop\apps\yt-dlp\current\yt-dlp.exe"
            ))
        );
        assert_eq!(
            parse_scoop_shim_target(
                "\u{feff}# comment\nPATH = C:\\tools\\ffmpeg.exe\nargs = \n",
                shim_dir,
            ),
            Some(PathBuf::from(r"C:\tools\ffmpeg.exe"))
        );
        assert_eq!(
            parse_scoop_shim_target("path = ../apps/yt-dlp/yt-dlp.exe\n", shim_dir),
            Some(shim_dir.join("../apps/yt-dlp/yt-dlp.exe"))
        );
        // A shim with extra arguments must not be unwrapped, or its arguments would be dropped.
        assert_eq!(
            parse_scoop_shim_target(
                "path = \"C:\\Python\\python.exe\"\nargs = \"C:\\scripts\\yt-dlp.py\"\n",
                shim_dir,
            ),
            None
        );
    }

    #[test]
    fn strip_nt_path_prefix_normalizes_verbatim_and_unc_paths() {
        assert_eq!(
            strip_nt_path_prefix(PathBuf::from(r"\\?\C:\Users\demo\yt-dlp.exe")),
            PathBuf::from(r"C:\Users\demo\yt-dlp.exe")
        );
        assert_eq!(
            strip_nt_path_prefix(PathBuf::from(r"\??\C:\Users\demo\yt-dlp.exe")),
            PathBuf::from(r"C:\Users\demo\yt-dlp.exe")
        );
        assert_eq!(
            strip_nt_path_prefix(PathBuf::from(r"\\?\UNC\server\share\yt-dlp.exe")),
            PathBuf::from(r"\\server\share\yt-dlp.exe")
        );
        assert_eq!(
            strip_nt_path_prefix(PathBuf::from(r"\??\UNC\server\share\yt-dlp.exe")),
            PathBuf::from(r"\\server\share\yt-dlp.exe")
        );
        assert_eq!(
            strip_nt_path_prefix(PathBuf::from("/usr/bin/yt-dlp")),
            PathBuf::from("/usr/bin/yt-dlp")
        );
    }

    #[test]
    fn is_yt_dlp_binary_distinguishes_yt_dlp_from_youtube_dl() {
        assert!(is_yt_dlp_binary(&Path::new("tools").join("yt-dlp.exe")));
        assert!(is_yt_dlp_binary(&Path::new("tools").join("YT-DLP.EXE")));
        assert!(is_yt_dlp_binary(&Path::new("tools").join("yt-dlp_x86.exe")));
        assert!(is_yt_dlp_binary(Path::new("/usr/local/bin/yt-dlp")));
        assert!(!is_yt_dlp_binary(
            &Path::new("tools").join("youtube-dl.exe")
        ));
        assert!(!is_yt_dlp_binary(&Path::new("tools").join("ffmpeg.exe")));
        assert!(!is_yt_dlp_binary(
            &Path::new("temp").join("fake-yt-dlp.bat")
        ));
    }

    #[cfg(unix)]
    #[test]
    fn resolve_reparse_components_expands_unix_symlink_chain() {
        let dir = tempfile::tempdir().expect("temp dir");
        let version_dir = dir.path().join("2026.08.19");
        let current_link = dir.path().join("current");
        std::fs::create_dir_all(&version_dir).expect("version dir");
        let real_bin = version_dir.join("yt-dlp");
        std::fs::write(&real_bin, b"real").expect("write real bin");
        std::os::unix::fs::symlink(&version_dir, &current_link).expect("create symlink");
        assert_eq!(
            resolve_reparse_components(&current_link.join("yt-dlp")),
            resolve_reparse_components(&real_bin)
        );
    }

    #[cfg(windows)]
    #[test]
    fn resolve_binary_unwraps_scoop_shim_and_junctions_and_skips_broken_shim() {
        let dir = tempfile::tempdir().expect("temp dir");
        let shims_dir = dir.path().join("shims");
        let app_root = dir.path().join("apps").join("yt-dlp");
        let version_dir = app_root.join("2026.08.19");
        let current_junction = app_root.join("current");
        let managed_dir = dir.path().join("managed");
        std::fs::create_dir_all(&shims_dir).expect("shims dir");
        std::fs::create_dir_all(&version_dir).expect("version dir");
        std::fs::create_dir_all(&managed_dir).expect("managed dir");

        let real_bin = version_dir.join("yt-dlp.exe");
        std::fs::write(&real_bin, b"real").expect("write real bin");

        // Create an NTFS directory junction (`current` -> `2026.08.19`), matching Scoop's layout.
        let mklink = new_hidden_command(&system_tool("cmd.exe", "cmd"))
            .args(["/C", "mklink", "/J"])
            .arg(&current_junction)
            .arg(&version_dir)
            .output()
            .expect("run mklink /J");
        assert!(
            mklink.status.success(),
            "mklink /J failed: {}",
            String::from_utf8_lossy(&mklink.stderr)
        );

        let junction_bin = current_junction.join("yt-dlp.exe");
        assert_eq!(resolve_reparse_components(&junction_bin), real_bin);

        // 1. Valid Scoop shim pointing through `current` junction unwraps directly to `2026.08.19\yt-dlp.exe`.
        let shim_exe = shims_dir.join("yt-dlp.exe");
        let shim_meta = shims_dir.join("yt-dlp.shim");
        std::fs::write(&shim_exe, b"shim").expect("write shim exe");
        std::fs::write(
            &shim_meta,
            format!("path = \"{}\"\r\n", junction_bin.display()),
        )
        .expect("write shim meta");

        let resolved = resolve_binary_in(
            "",
            &["yt-dlp.exe"],
            std::slice::from_ref(&shims_dir),
            std::slice::from_ref(&managed_dir),
        );
        assert_eq!(resolved, Some(real_bin.clone()));

        // 2. Shim with extra `args` is preserved so its arguments are not dropped.
        std::fs::write(
            &shim_meta,
            format!(
                "path = \"{}\"\r\nargs = \"--custom\"\r\n",
                real_bin.display()
            ),
        )
        .expect("write shim with args");
        let kept = resolve_binary_in(
            "",
            &["yt-dlp.exe"],
            std::slice::from_ref(&shims_dir),
            std::slice::from_ref(&managed_dir),
        );
        assert_eq!(kept, Some(shim_exe.clone()));

        // 3. Broken shim (missing target) is skipped when a working managed binary exists.
        let missing_target = version_dir.join("deleted.exe");
        std::fs::write(
            &shim_meta,
            format!("path = \"{}\"\r\n", missing_target.display()),
        )
        .expect("write broken shim");
        let managed_bin = managed_dir.join("yt-dlp.exe");
        std::fs::write(&managed_bin, b"managed").expect("write managed bin");
        let recovered = resolve_binary_in(
            "",
            &["yt-dlp.exe"],
            std::slice::from_ref(&shims_dir),
            std::slice::from_ref(&managed_dir),
        );
        assert_eq!(recovered, Some(managed_bin));
    }

    #[test]
    fn builds_extra_ytdlp_flags_and_converts_synthetic_video_to_gif() {
        let extra = DownloadExtraOptions {
            section: Some(SectionSpec {
                start_secs: Some(15.0),
                end_secs: Some(45.0),
            }),
            sponsors_remove: Some("default".into()),
            sponsors_mark: Some("intro".into()),
            rate_limit: Some("2M".into()),
            proxy: Some("socks5://127.0.0.1:1080".into()),
        };
        let args = build_ytdlp_extra_args(&extra);
        assert!(
            args.windows(2)
                .any(|w| w == ["--download-sections", "*15.000-45.000"])
        );
        assert!(args.iter().any(|a| a == "--force-keyframes-at-cuts"));
        assert!(
            args.windows(2)
                .any(|w| w == ["--sponsorblock-remove", "default"])
        );
        assert!(
            args.windows(2)
                .any(|w| w == ["--sponsorblock-mark", "intro"])
        );
        assert!(args.windows(2).any(|w| w == ["--limit-rate", "2M"]));
        assert!(
            args.windows(2)
                .any(|w| w == ["--proxy", "socks5://127.0.0.1:1080"])
        );

        let tools = discover_tools("", "", "");
        if let Some(ffmpeg) = tools.ffmpeg.as_deref() {
            let tmp = tempfile::tempdir().expect("tempdir");
            let mp4 = tmp.path().join("sample.mp4");
            let gif = tmp.path().join("sample.gif");
            let status = new_hidden_command(ffmpeg)
                .args([
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc=duration=2:size=320x180:rate=15",
                    "-pix_fmt",
                    "yuv420p",
                ])
                .arg(&mp4)
                .status()
                .expect("spawn ffmpeg");
            assert!(status.success(), "generate synthetic mp4");

            let res = convert_video_to_gif(
                &tools,
                &GifRequest {
                    input_path: mp4,
                    output_path: gif.clone(),
                    start_secs: Some(0.0),
                    end_secs: Some(1.5),
                    width: 240,
                    fps: 10,
                },
            )
            .expect("convert gif");
            assert!(res.size_bytes > 100);
            let bytes = std::fs::read(&gif).expect("read gif");
            assert!(bytes.starts_with(b"GIF89a"), "valid GIF89a header");
        }
    }

    #[test]
    fn resolve_downloaded_output_ignores_subtitles_recovers_single_fragment_and_reports_unmerged_streams()
     {
        // Regression test for issue #29: subtitles/partials must not shadow media, single `.f18.mp4`
        // should be recovered cleanly, and unmerged split streams must report missing/broken FFmpeg.
        let tmp = tempfile::tempdir().expect("tempdir");

        // 1. Subtitle sidecar alone must not be mistaken for the media file.
        std::fs::write(
            tmp.path().join("clip.en.srt"),
            b"1\n00:00:00,000 --> 00:00:01,000\nhi\n",
        )
        .unwrap();
        std::fs::write(tmp.path().join("clip.srt"), b"1\n").unwrap();
        assert!(find_downloaded_file(tmp.path(), "clip", "mp4").is_none());

        // 2. Single progressive format-id file is renamed cleanly to `clip.mp4`.
        let single_frag = tmp.path().join("clip.f18.mp4");
        std::fs::write(&single_frag, b"progressive-mp4").unwrap();
        let recovered =
            resolve_downloaded_output(tmp.path(), "clip", "mp4", &[], "").expect("recover");
        assert_eq!(recovered, tmp.path().join("clip.mp4"));
        assert!(!single_frag.exists());
        assert_eq!(std::fs::read(&recovered).unwrap(), b"progressive-mp4");
        std::fs::remove_file(&recovered).unwrap();

        // 3. Unmerged video + audio fragments report a clear FFmpeg postprocessing error and clean up.
        let v_frag = tmp.path().join("clip.f137.mp4");
        let a_frag = tmp.path().join("clip.f140.m4a");
        std::fs::write(&v_frag, b"video").unwrap();
        std::fs::write(&a_frag, b"audio").unwrap();
        let err = resolve_downloaded_output(tmp.path(), "clip", "mp4", &[], "").unwrap_err();
        assert!(err.contains("ffmpeg not found"), "unexpected err: {err}");
        assert!(!v_frag.exists() && !a_frag.exists());
    }

    #[test]
    fn format_args_fall_back_to_progressive_stream_when_ffmpeg_is_absent() {
        let without_ff = build_ytdlp_format_args_with_ffmpeg(DownloadFormat::Mp4, Some(720), false);
        assert_eq!(
            without_ff,
            vec!["-f", "b[height<=720][ext=mp4]/b[height<=720]/b[ext=mp4]/b"]
        );
        assert!(!without_ff.iter().any(|a| a == "--merge-output-format"));

        let with_ff = build_ytdlp_format_args_with_ffmpeg(DownloadFormat::Mp4, Some(720), true);
        assert!(with_ff.iter().any(|a| a == "--merge-output-format"));
    }

    #[test]
    fn verify_ffmpeg_runnable_rejects_missing_or_failing_binary() {
        let missing = PathBuf::from("/nonexistent-doclip-ffmpeg-test-bin");
        let err = verify_ffmpeg_runnable(&missing).unwrap_err();
        assert!(err.contains("ffmpeg not found"), "unexpected err: {err}");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let tmp = tempfile::tempdir().expect("tempdir");
            let broken = tmp.path().join("ffmpeg");
            std::fs::write(
                &broken,
                "#!/bin/sh\necho 'dyld: Library not loaded: libx265' >&2\nexit 134\n",
            )
            .unwrap();
            std::fs::set_permissions(&broken, std::fs::Permissions::from_mode(0o755)).unwrap();
            let err = verify_ffmpeg_runnable(&broken).unwrap_err();
            assert!(
                err.contains("ffmpeg failed to start"),
                "unexpected err: {err}"
            );
            assert!(err.contains("libx265"), "missing stderr detail: {err}");
        }
    }

    #[test]
    fn bundled_bin_dirs_for_exe_covers_macos_linux_and_windows_layouts() {
        let mac_dirs = bundled_bin_dirs_for_exe(Path::new(
            "/Applications/DoClip.app/Contents/MacOS/doclip-desktop",
        ));
        assert!(
            mac_dirs.contains(&PathBuf::from(
                "/Applications/DoClip.app/Contents/Resources/engines/bin"
            )),
            "{mac_dirs:?}"
        );

        let linux_dirs = bundled_bin_dirs_for_exe(Path::new("/tmp/AppDir/usr/bin/doclip-desktop"));
        assert!(
            linux_dirs.contains(&PathBuf::from("/tmp/AppDir/usr/engines/bin")),
            "{linux_dirs:?}"
        );

        let win_dirs = bundled_bin_dirs_for_exe(Path::new("/opt/DoClip/doclip-desktop.exe"));
        assert!(
            win_dirs.contains(&PathBuf::from("/opt/DoClip/engines/bin")),
            "{win_dirs:?}"
        );
    }
}
