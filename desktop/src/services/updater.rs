use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::media::system_tool;

/// GitHub Releases remote update check is ENABLED for the public open-source
/// repository (`AlexGalhardo/doclip`), polling `/releases/latest` at session start
/// and every 1 hour when Auto-Upgrade is enabled in Settings.
pub const GITHUB_RELEASE_UPGRADE_ENABLED: bool = true;
pub const GITHUB_REPO: &str = crate::domain::GITHUB_REPO;
pub const GITHUB_LATEST_RELEASE_URL: &str = crate::domain::GITHUB_LATEST_RELEASE_API_URL;

/// Chronologically comparable build timestamp extracted from `DD-MM-YYYY_HH-MM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BuildStamp {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

impl BuildStamp {
    #[must_use]
    pub fn display(self) -> String {
        format!(
            "{:02}/{:02}/{:04} {:02}:{:02}",
            self.day, self.month, self.year, self.hour, self.minute
        )
    }

    /// Parses a build stamp from filenames (`doclip-desktop_15-12-2026_11-30.exe`,
    /// `doclip-mobile_15-12-2026_11-30.apk`, `doclip-web_15-12-2026_11-30.exe`),
    /// build tags (`doclip-desktop_15-12-2026_11-30`), or GitHub release tags
    /// (`v1.1.0-15-12-2026_11-30`).
    #[must_use]
    pub fn parse_from_tag(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let without_ext = trimmed
            .strip_suffix(".exe")
            .or_else(|| trimmed.strip_suffix(".EXE"))
            .or_else(|| trimmed.strip_suffix(".apk"))
            .or_else(|| trimmed.strip_suffix(".APK"))
            .unwrap_or(trimmed);

        let stamp_part = if let Some(rest) = without_ext.strip_prefix("doclip-desktop_") {
            rest
        } else if let Some(rest) = without_ext.strip_prefix("doclip-mobile_") {
            rest
        } else if let Some(rest) = without_ext.strip_prefix("doclip-web_") {
            rest
        } else if let Some((_, rest)) = without_ext.split_once('-') {
            if rest.contains('_') {
                rest
            } else {
                without_ext
            }
        } else {
            without_ext
        };

        let (date_part, time_part) = stamp_part.split_once('_')?;
        let d: Vec<&str> = date_part.split('-').collect();
        let t: Vec<&str> = time_part.split('-').collect();
        if d.len() != 3 || t.len() < 2 {
            return None;
        }
        let day: u8 = d[0].parse().ok()?;
        let month: u8 = d[1].parse().ok()?;
        let year: u16 = d[2].parse().ok()?;
        let hour: u8 = t[0].parse().ok()?;
        let minute: u8 = t[1].parse().ok()?;
        if !(1..=31).contains(&day)
            || !(1..=12).contains(&month)
            || !(2020..=2200).contains(&year)
            || hour > 23
            || minute > 59
        {
            return None;
        }
        Some(Self {
            year,
            month,
            day,
            hour,
            minute,
        })
    }
}

/// Newer local Windows executable discovered by the local updater.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalUpdate {
    pub path: PathBuf,
    pub file_name: String,
    pub build_tag: String,
    pub build_display: String,
    pub stamp: BuildStamp,
}

/// Remote GitHub Release candidate (inactive while `GITHUB_RELEASE_UPGRADE_ENABLED` is `false`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubReleaseCandidate {
    pub tag_name: String,
    pub asset_name: String,
    pub download_url: String,
    pub build_display: String,
    pub stamp: BuildStamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckResult {
    Available(LocalUpdate),
    UpToDate {
        current_display: String,
        scanned_dir: String,
    },
}

/// Summary of obsolete local `.exe` and `.apk` files removed during cleanup.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CleanupReport {
    pub removed_files: Vec<String>,
}

#[derive(Deserialize)]
struct GitHubReleasePayload {
    tag_name: String,
    #[serde(default)]
    assets: Vec<GitHubReleaseAsset>,
}

#[derive(Deserialize)]
struct GitHubReleaseAsset {
    name: String,
    browser_download_url: String,
}

/// Parses a GitHub `/releases/latest` JSON payload and returns a candidate if it is newer than `current_tag`.
pub fn parse_github_release_json(
    body: &str,
    current_tag: &str,
) -> Result<Option<GitHubReleaseCandidate>, String> {
    let payload: GitHubReleasePayload = serde_json::from_str(body)
        .map_err(|e| format!("resposta GitHub Releases inválida: {e}"))?;
    let Some(remote_stamp) = BuildStamp::parse_from_tag(&payload.tag_name) else {
        return Ok(None);
    };
    let current_stamp = BuildStamp::parse_from_tag(current_tag);
    if current_stamp.is_some_and(|cur| remote_stamp <= cur) {
        return Ok(None);
    }
    let Some(asset) = payload.assets.into_iter().find(|a| {
        a.name.starts_with("doclip-desktop_") && a.name.to_ascii_lowercase().ends_with(".exe")
    }) else {
        return Ok(None);
    };
    Ok(Some(GitHubReleaseCandidate {
        tag_name: payload.tag_name,
        asset_name: asset.name,
        download_url: asset.browser_download_url,
        build_display: remote_stamp.display(),
        stamp: remote_stamp,
    }))
}

#[cfg(windows)]
fn powershell() -> PathBuf {
    system_tool("WindowsPowerShell\\v1.0\\powershell.exe", "powershell")
}

/// Fetches raw JSON from the public GitHub `/releases/latest` API endpoint without blocking UI.
pub fn fetch_github_latest_release_json() -> Result<String, String> {
    if !GITHUB_RELEASE_UPGRADE_ENABLED {
        return Err("GitHub Releases update check is disabled.".into());
    }

    let mut cmd = Command::new(system_tool("curl.exe", "curl"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = cmd
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: DoClip-Desktop-Updater",
            GITHUB_LATEST_RELEASE_URL,
        ])
        .output();

    if let Ok(out) = output
        && out.status.success()
    {
        let body = String::from_utf8_lossy(&out.stdout).into_owned();
        if !body.trim().is_empty() {
            return Ok(body);
        }
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let ps = Command::new(powershell())
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!(
                    "$ProgressPreference='SilentlyContinue'; \
                     (Invoke-WebRequest -UseBasicParsing -TimeoutSec 10 \
                       -Headers @{{'User-Agent'='DoClip-Desktop-Updater';'Accept'='application/vnd.github+json'}} \
                       -Uri '{GITHUB_LATEST_RELEASE_URL}').Content"
                ),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|err| format!("Failed to query GitHub Releases: {err}"))?;
        if ps.status.success() {
            let body = String::from_utf8_lossy(&ps.stdout).into_owned();
            if !body.trim().is_empty() {
                return Ok(body);
            }
        }
        Err("Unable to reach GitHub Releases API (offline or rate-limited).".into())
    }

    #[cfg(not(windows))]
    {
        Err("Unable to reach GitHub Releases API via curl.".into())
    }
}

/// Checks GitHub Releases (`latest`) against the running DoClip version (`CARGO_PKG_VERSION`).
pub fn check_github_latest_release_for_current()
-> Result<Option<crate::domain::RemoteReleaseInfo>, String> {
    if !GITHUB_RELEASE_UPGRADE_ENABLED {
        return Ok(None);
    }
    let body = fetch_github_latest_release_json()?;
    #[cfg(target_os = "windows")]
    let suffixes = &["-windows-x64.exe", ".exe"];
    #[cfg(target_os = "macos")]
    let suffixes = &[".dmg"];
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let suffixes = &[".AppImage", ".deb"];

    crate::domain::parse_github_latest_release(&body, crate::VERSION, suffixes)
}

/// Opens the official GitHub Release download or release page URL in the OS default browser.
pub fn open_release_upgrade_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    let is_one_token = !trimmed.contains(|c: char| c == '"' || c.is_whitespace() || c.is_control());
    if !(is_one_token
        && (trimmed.starts_with("https://github.com/")
            || trimmed.starts_with("https://objects.githubusercontent.com/")))
    {
        return Err("Invalid update URL.".into());
    }
    #[cfg(windows)]
    {
        crate::services::backend::explorer_command("", trimmed.as_ref())
            .spawn()
            .map_err(|err| format!("Failed to open browser for update: {err}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(trimmed)
            .spawn()
            .map_err(|err| format!("Failed to open browser for update: {err}"))?;
        Ok(())
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|err| format!("Failed to open browser for update: {err}"))?;
        Ok(())
    }
}

/// Legacy signature kept for unit tests; use `check_github_latest_release_for_current()` for live SemVer checks.
pub fn check_github_release_update() -> Result<Option<GitHubReleaseCandidate>, String> {
    Ok(None)
}

/// Returns the directories trusted to hold a newer local build: `DOCLIP_UPDATE_DIR`, and `desktop/`
/// when running from its own Cargo output. The folder of the executable is not one of them, because
/// a portable copy usually lives in Downloads, where any site can drop a file with the right name.
#[must_use]
pub fn candidate_update_dirs() -> Vec<PathBuf> {
    let configured = std::env::var("DOCLIP_UPDATE_DIR").unwrap_or_default();
    trusted_update_dirs(&configured, std::env::current_exe().ok().as_deref())
}

fn trusted_update_dirs(configured: &str, exe: Option<&Path>) -> Vec<PathBuf> {
    let configured = PathBuf::from(configured.trim());
    let mut dirs: Vec<PathBuf> = [Some(configured), exe.and_then(source_checkout_dir)]
        .into_iter()
        .flatten()
        .filter(|dir| dir.is_dir())
        .collect();
    dirs.dedup();
    dirs
}

/// `desktop/` for an executable in `desktop/target/{debug,release}`.
fn source_checkout_dir(exe: &Path) -> Option<PathBuf> {
    let named = |dir: &Path, names: &[&str]| {
        dir.file_name()
            .is_some_and(|dir_name| names.iter().any(|name| dir_name.eq_ignore_ascii_case(name)))
    };
    let profile_dir = exe.parent()?;
    let target_dir = profile_dir.parent()?;
    let desktop_dir = target_dir.parent()?;
    (named(profile_dir, &["debug", "release"])
        && named(target_dir, &["target"])
        && named(desktop_dir, &["desktop"]))
    .then(|| desktop_dir.to_path_buf())
}

/// Directories cleaned of obsolete builds. Removing an old build beside the executable is harmless,
/// so this includes the folder that [`candidate_update_dirs`] does not trust.
fn cleanup_dirs() -> Vec<PathBuf> {
    let mut dirs = candidate_update_dirs();
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
        && !dirs.iter().any(|dir| dir == exe_dir)
    {
        dirs.push(exe_dir.to_path_buf());
    }
    dirs
}

/// Scans `dirs` for a local `doclip-desktop_DD-MM-YYYY_HH-MM.exe` newer than `current_tag`.
pub fn check_local_update_in_dirs(
    dirs: &[PathBuf],
    current_tag: &str,
    current_exe: Option<&Path>,
) -> Result<UpdateCheckResult, String> {
    let current_stamp = BuildStamp::parse_from_tag(current_tag)
        .ok_or_else(|| format!("não foi possível interpretar a versão atual ({current_tag})"))?;
    let current_canonical = current_exe.and_then(|p| std::fs::canonicalize(p).ok());

    let mut best: Option<LocalUpdate> = None;
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !file_name.starts_with("doclip-desktop_")
                || !file_name.to_ascii_lowercase().ends_with(".exe")
            {
                continue;
            }
            if let (Some(cur), Ok(cand)) = (&current_canonical, std::fs::canonicalize(&path))
                && *cur == cand
            {
                continue;
            }
            let Some(stamp) = BuildStamp::parse_from_tag(file_name) else {
                continue;
            };
            if stamp <= current_stamp {
                continue;
            }
            if best.as_ref().is_none_or(|b| stamp > b.stamp) {
                let file_name_owned = file_name.to_string();
                let build_tag = file_name_owned
                    .strip_suffix(".exe")
                    .or_else(|| file_name_owned.strip_suffix(".EXE"))
                    .unwrap_or(&file_name_owned)
                    .to_string();
                best = Some(LocalUpdate {
                    path,
                    file_name: file_name_owned,
                    build_tag,
                    build_display: stamp.display(),
                    stamp,
                });
            }
        }
    }

    if let Some(found) = best {
        Ok(UpdateCheckResult::Available(found))
    } else {
        let scanned_dir = dirs
            .first()
            .map(|d| d.display().to_string())
            .unwrap_or_else(|| "pasta do executável".into());
        Ok(UpdateCheckResult::UpToDate {
            current_display: current_stamp.display(),
            scanned_dir,
        })
    }
}

/// Checks for updates using local scan (GitHub Releases remains disabled while repo is private).
pub fn check_for_update() -> Result<UpdateCheckResult, String> {
    let _ = check_github_release_update()?;
    let dirs = candidate_update_dirs();
    let current_exe = std::env::current_exe().ok();
    check_local_update_in_dirs(&dirs, crate::BUILD_TAG, current_exe.as_deref())
}

fn candidate_sibling_dirs(desktop_dirs: &[PathBuf], sub: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for dir in desktop_dirs {
        let candidates = [
            Some(dir.join(sub)),
            dir.parent().map(|parent| parent.join(sub)),
        ];
        for candidate in candidates.into_iter().flatten() {
            if candidate.is_dir() && !out.iter().any(|d| d == &candidate) {
                out.push(candidate);
            }
        }
    }
    out
}

fn is_obsolete_desktop_binary(file_name: &str, keep_stamp: BuildStamp) -> bool {
    if !file_name.starts_with("doclip-desktop_")
        || !file_name.to_ascii_lowercase().ends_with(".exe")
    {
        return false;
    }
    BuildStamp::parse_from_tag(file_name).is_some_and(|stamp| stamp < keep_stamp)
}

fn is_obsolete_web_binary(file_name: &str, keep_stamp: BuildStamp) -> bool {
    if !file_name.starts_with("doclip-web_") || !file_name.to_ascii_lowercase().ends_with(".exe") {
        return false;
    }
    BuildStamp::parse_from_tag(file_name).is_some_and(|stamp| stamp < keep_stamp)
}

fn is_obsolete_mobile_apk(file_name: &str, keep_stamp: BuildStamp) -> bool {
    if !file_name.starts_with("doclip-mobile_") || !file_name.to_ascii_lowercase().ends_with(".apk")
    {
        return false;
    }
    BuildStamp::parse_from_tag(file_name).is_some_and(|stamp| stamp < keep_stamp)
}

/// Removes obsolete stamped `.exe` and `.apk` builds while preserving the build matching
/// `keep_stamp` (or newer) and canonical launchers (`doclip-desktop.exe`, `doclip-web.exe`,
/// `doclip-mobile.apk`).
pub fn cleanup_obsolete_builds_in_dirs(
    desktop_dirs: &[PathBuf],
    keep_stamp: BuildStamp,
    current_exe: Option<&Path>,
) -> CleanupReport {
    let current_canonical = current_exe.and_then(|p| std::fs::canonicalize(p).ok());
    let mut removed_files = Vec::new();

    for dir in desktop_dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !is_obsolete_desktop_binary(file_name, keep_stamp) {
                continue;
            }
            if let (Some(cur), Ok(cand)) = (&current_canonical, std::fs::canonicalize(&path))
                && *cur == cand
            {
                continue;
            }
            if std::fs::remove_file(&path).is_ok() {
                removed_files.push(file_name.to_string());
            }
        }
    }

    for web_dir in candidate_sibling_dirs(desktop_dirs, "web") {
        let Ok(entries) = std::fs::read_dir(&web_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if is_obsolete_web_binary(file_name, keep_stamp) && std::fs::remove_file(&path).is_ok()
            {
                removed_files.push(file_name.to_string());
            }
        }
    }

    for mobile_dir in candidate_sibling_dirs(desktop_dirs, "mobile") {
        let Ok(entries) = std::fs::read_dir(&mobile_dir) else {
            continue;
        };
        let files: Vec<(PathBuf, String)> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                if !path.is_file() {
                    return None;
                }
                let name = path.file_name()?.to_str()?.to_string();
                Some((path, name))
            })
            .collect();

        let latest_apk_stamp = files
            .iter()
            .filter(|(_, name)| {
                name.starts_with("doclip-mobile_") && name.to_ascii_lowercase().ends_with(".apk")
            })
            .filter_map(|(_, name)| BuildStamp::parse_from_tag(name))
            .max();
        let apk_keep = latest_apk_stamp.map_or(keep_stamp, |latest| latest.max(keep_stamp));

        for (path, file_name) in files {
            if is_obsolete_mobile_apk(&file_name, apk_keep) && std::fs::remove_file(&path).is_ok() {
                removed_files.push(file_name);
            }
        }
    }

    removed_files.sort();
    CleanupReport { removed_files }
}

/// Cleans obsolete `.exe` and `.apk` files relative to an `UpdateCheckResult`.
pub fn cleanup_obsolete_builds_for_result(result: &UpdateCheckResult) -> CleanupReport {
    let keep_stamp = match result {
        UpdateCheckResult::Available(update) => Some(update.stamp),
        UpdateCheckResult::UpToDate { .. } => BuildStamp::parse_from_tag(crate::BUILD_TAG),
    };
    let Some(keep_stamp) = keep_stamp else {
        return CleanupReport::default();
    };
    let dirs = cleanup_dirs();
    let current_exe = std::env::current_exe().ok();
    cleanup_obsolete_builds_in_dirs(&dirs, keep_stamp, current_exe.as_deref())
}

/// Applies the local upgrade and launches the newer build.
pub fn launch_upgrade(update: &LocalUpdate, db_override: Option<&Path>) -> Result<(), String> {
    if !update.path.is_file() {
        return Err(format!(
            "Arquivo de atualização não encontrado: {}",
            update.path.display()
        ));
    }

    let dirs = cleanup_dirs();
    let current_exe = std::env::current_exe().ok();
    let _ = cleanup_obsolete_builds_in_dirs(&dirs, update.stamp, current_exe.as_deref());

    #[cfg(windows)]
    {
        let is_stable_launcher = current_exe
            .as_deref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("doclip-desktop.exe"));

        if is_stable_launcher && let Some(launcher_path) = current_exe.as_deref() {
            return spawn_windows_launcher_swap(
                std::process::id(),
                &update.path,
                launcher_path,
                db_override,
            );
        }

        if let Some(old_exe) = current_exe.as_deref()
            && old_exe != update.path
            && old_exe
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| is_obsolete_desktop_binary(n, update.stamp))
        {
            return spawn_windows_stamped_upgrade(
                std::process::id(),
                &update.path,
                old_exe,
                db_override,
            );
        }
    }

    if let Some(parent) = update.path.parent() {
        let stable_launcher = parent.join("doclip-desktop.exe");
        if current_exe.as_deref() != Some(stable_launcher.as_path()) {
            let _ = std::fs::copy(&update.path, &stable_launcher);
        }
    }

    let mut cmd = Command::new(&update.path);
    cmd.arg("--no-auto-upgrade");
    if let Some(db) = db_override {
        cmd.arg("--db").arg(db);
    }
    cmd.spawn()
        .map_err(|e| format!("falha ao iniciar nova versão {}: {e}", update.file_name))?;
    Ok(())
}

#[cfg(windows)]
fn spawn_windows_stamped_upgrade(
    pid: u32,
    new_exe: &Path,
    old_exe: &Path,
    db_override: Option<&Path>,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt as _;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let ps_quote = |p: &Path| p.display().to_string().replace('\'', "''");
    let src = ps_quote(new_exe);
    let old = ps_quote(old_exe);
    let stable_copy = new_exe.parent().map(|parent| {
        let stable = ps_quote(&parent.join("doclip-desktop.exe"));
        format!(
            "Copy-Item -LiteralPath '{src}' -Destination '{stable}' -Force -ErrorAction SilentlyContinue; "
        )
    });
    let stable_cmd = stable_copy.as_deref().unwrap_or("");
    let args_expr = match db_override {
        Some(db) => format!("@('--no-auto-upgrade', '--db', '{}')", ps_quote(db)),
        None => "@('--no-auto-upgrade')".to_string(),
    };
    let script = format!(
        "$p = Get-Process -Id {pid} -ErrorAction SilentlyContinue; \
         if ($p) {{ $p.WaitForExit(15000) | Out-Null }}; \
         Start-Sleep -Milliseconds 300; \
         {stable_cmd}\
         Remove-Item -LiteralPath '{old}' -Force -ErrorAction SilentlyContinue; \
         Start-Process -FilePath '{src}' -ArgumentList {args_expr}"
    );

    Command::new(powershell())
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("falha ao agendar atualização e limpeza da versão antiga: {e}"))?;
    Ok(())
}

#[cfg(windows)]
fn spawn_windows_launcher_swap(
    pid: u32,
    source_exe: &Path,
    launcher_exe: &Path,
    db_override: Option<&Path>,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt as _;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let ps_quote = |p: &Path| p.display().to_string().replace('\'', "''");
    let src = ps_quote(source_exe);
    let dst = ps_quote(launcher_exe);
    let args_expr = match db_override {
        Some(db) => format!("@('--no-auto-upgrade', '--db', '{}')", ps_quote(db)),
        None => "@('--no-auto-upgrade')".to_string(),
    };
    let script = format!(
        "$p = Get-Process -Id {pid} -ErrorAction SilentlyContinue; \
         if ($p) {{ $p.WaitForExit(15000) | Out-Null }}; \
         Start-Sleep -Milliseconds 300; \
         Copy-Item -LiteralPath '{src}' -Destination '{dst}' -Force -ErrorAction SilentlyContinue; \
         $target = if (Test-Path -LiteralPath '{dst}') {{ '{dst}' }} else {{ '{src}' }}; \
         Start-Process -FilePath $target -ArgumentList {args_expr}"
    );

    Command::new(powershell())
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("falha ao agendar substituição do launcher: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_and_compares_doclip_build_stamps() {
        let older = BuildStamp::parse_from_tag("doclip-desktop_15-12-2026_10-03.exe").unwrap();
        let newer = BuildStamp::parse_from_tag("doclip-desktop_15-12-2026_11-30.exe").unwrap();
        let apk = BuildStamp::parse_from_tag("doclip-mobile_15-12-2026_11-30.apk").unwrap();
        let next_day = BuildStamp::parse_from_tag("v1.1.0-16-12-2026_08-00").unwrap();
        assert_eq!(newer, apk);
        assert!(newer > older);
        assert!(next_day > newer);
        assert_eq!(newer.display(), "15/12/2026 11:30");
    }

    #[test]
    fn only_a_configured_folder_or_the_source_checkout_can_hold_a_local_build() {
        let root = tempdir().unwrap();
        let downloads = root.path().join("Downloads");
        let desktop = root.path().join("desktop");
        let release = desktop.join("target").join("release");
        let configured = root.path().join("builds");
        for dir in [&downloads, &release, &configured] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let portable = downloads.join("doclip-desktop.exe");

        assert!(trusted_update_dirs("", Some(&portable)).is_empty());
        assert!(trusted_update_dirs("", Some(&desktop.join("doclip-desktop.exe"))).is_empty());
        assert_eq!(
            trusted_update_dirs("", Some(&release.join("doclip-desktop.exe"))),
            [desktop]
        );
        assert_eq!(
            trusted_update_dirs(&configured.display().to_string(), Some(&portable)),
            [configured]
        );
    }

    #[test]
    fn a_release_url_cannot_carry_a_second_argument() {
        for url in [
            "http://github.com/AlexGalhardo/doclip",
            "https://github.com/x\" /select,\"C:\\",
            "https://github.com/x y",
        ] {
            assert!(open_release_upgrade_url(url).is_err(), "{url}");
        }
    }

    #[test]
    fn finds_newest_local_exe_in_directory() {
        let dir = tempdir().unwrap();
        let cur_exe = dir.path().join("doclip-desktop_15-12-2026_10-03.exe");
        let new_exe = dir.path().join("doclip-desktop_15-12-2026_12-15.exe");
        let mid_exe = dir.path().join("doclip-desktop_15-12-2026_11-20.exe");
        for p in [&cur_exe, &mid_exe, &new_exe] {
            std::fs::write(p, b"MZ").unwrap();
        }

        let res = check_local_update_in_dirs(
            &[dir.path().to_path_buf()],
            "doclip-desktop_15-12-2026_10-03",
            Some(&cur_exe),
        )
        .unwrap();
        match res {
            UpdateCheckResult::Available(u) => {
                assert_eq!(u.file_name, "doclip-desktop_15-12-2026_12-15.exe");
                assert_eq!(u.build_display, "15/12/2026 12:15");
            }
            other => panic!("expected available update, got {other:?}"),
        }

        let up_to_date = check_local_update_in_dirs(
            &[dir.path().to_path_buf()],
            "doclip-desktop_15-12-2026_12-15",
            Some(&new_exe),
        )
        .unwrap();
        assert!(matches!(up_to_date, UpdateCheckResult::UpToDate { .. }));
    }

    #[test]
    fn github_release_check_is_enabled_and_parser_ready() {
        const { assert!(GITHUB_RELEASE_UPGRADE_ENABLED) };

        let sample = r#"{
            "tag_name": "v1.1.0-16-12-2026_09-30",
            "assets": [
                {
                    "name": "doclip-desktop_16-12-2026_09-30.exe",
                    "browser_download_url": "https://github.com/AlexGalhardo/doclip/releases/download/v1.1.0-16-12-2026_09-30/doclip-desktop_16-12-2026_09-30.exe"
                }
            ]
        }"#;
        let parsed = parse_github_release_json(sample, "doclip-desktop_15-12-2026_10-03")
            .unwrap()
            .expect("newer release candidate");
        assert_eq!(parsed.asset_name, "doclip-desktop_16-12-2026_09-30.exe");
        assert_eq!(parsed.build_display, "16/12/2026 09:30");
    }

    #[test]
    fn cleans_obsolete_exe_and_apk_keeping_current_builds_only() {
        let root = tempdir().unwrap();
        let desktop_dir = root.path().join("desktop");
        let mobile_dir = root.path().join("mobile");
        std::fs::create_dir_all(&desktop_dir).unwrap();
        std::fs::create_dir_all(&mobile_dir).unwrap();

        let keep_stamp = BuildStamp::parse_from_tag("doclip-desktop_15-12-2026_12-00.exe").unwrap();

        let keep_files = [
            desktop_dir.join("doclip-desktop.exe"),
            desktop_dir.join("doclip-desktop_15-12-2026_12-00.exe"),
            mobile_dir.join("doclip-mobile.apk"),
            mobile_dir.join("doclip-mobile_15-12-2026_12-00.apk"),
        ];
        let old_files = [
            desktop_dir.join("doclip-desktop_15-12-2026_10-03.exe"),
            mobile_dir.join("doclip-mobile_15-12-2026_10-03.apk"),
        ];
        for path in keep_files.iter().chain(old_files.iter()) {
            std::fs::write(path, b"bin").unwrap();
        }

        let report = cleanup_obsolete_builds_in_dirs(
            std::slice::from_ref(&desktop_dir),
            keep_stamp,
            Some(&keep_files[1]),
        );

        assert_eq!(
            report.removed_files,
            vec![
                "doclip-desktop_15-12-2026_10-03.exe",
                "doclip-mobile_15-12-2026_10-03.apk",
            ]
        );
        for path in &keep_files {
            assert!(path.exists(), "should keep {}", path.display());
        }
        for path in &old_files {
            assert!(!path.exists(), "should remove {}", path.display());
        }
    }
}
