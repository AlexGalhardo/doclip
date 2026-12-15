use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

/// GitHub Releases remote update check is implemented below, but kept DISABLED
/// while the repository (`AlexGalhardo/meme-vault`) is private.
/// Desktop auto-upgrade currently checks locally only.
pub const GITHUB_RELEASE_UPGRADE_ENABLED: bool = false;
pub const GITHUB_REPO: &str = "AlexGalhardo/meme-vault";
pub const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/AlexGalhardo/meme-vault/releases/latest";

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

    /// Parses a build stamp from filenames (`memevault-desktop_15-12-2026_11-30.exe`,
    /// `memevault-mobile_15-12-2026_11-30.apk`, `memevault-web_15-12-2026_11-30.exe`),
    /// build tags (`memevault-desktop_15-12-2026_11-30`), or GitHub release tags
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

        let stamp_part = if let Some(rest) = without_ext.strip_prefix("memevault-desktop_") {
            rest
        } else if let Some(rest) = without_ext.strip_prefix("memevault-mobile_") {
            rest
        } else if let Some(rest) = without_ext.strip_prefix("memevault-web_") {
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
        a.name.starts_with("memevault-desktop_") && a.name.to_ascii_lowercase().ends_with(".exe")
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

/// Checks GitHub Releases for a newer Windows build.
/// Currently disabled (`GITHUB_RELEASE_UPGRADE_ENABLED == false`) because the repository is private.
pub fn check_github_release_update() -> Result<Option<GitHubReleaseCandidate>, String> {
    if !GITHUB_RELEASE_UPGRADE_ENABLED {
        return Ok(None);
    }
    Err(format!(
        "Verificação remota em {GITHUB_LATEST_RELEASE_URL} ({GITHUB_REPO}) requer ativação explícita."
    ))
}

/// Returns directories to scan for newer local `memevault-desktop_DD-MM-YYYY_HH-MM.exe` builds.
#[must_use]
pub fn candidate_update_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(raw) = std::env::var("MEMEVAULT_UPDATE_DIR") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let p = PathBuf::from(trimmed);
            if p.is_dir() {
                dirs.push(p);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        if !dirs.iter().any(|d| d == exe_dir) {
            dirs.push(exe_dir.to_path_buf());
        }
        // When launched from `desktop/target/{debug,release}`, also check `desktop/`.
        if let Some(target_dir) = exe_dir.parent()
            && target_dir
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("target"))
            && let Some(desktop_dir) = target_dir.parent()
            && desktop_dir.is_dir()
            && !dirs.iter().any(|d| d == desktop_dir)
        {
            dirs.push(desktop_dir.to_path_buf());
        }
    }
    dirs
}

/// Scans `dirs` for a local `memevault-desktop_DD-MM-YYYY_HH-MM.exe` newer than `current_tag`.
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
            if !file_name.starts_with("memevault-desktop_")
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
    if !file_name.starts_with("memevault-desktop_")
        || !file_name.to_ascii_lowercase().ends_with(".exe")
    {
        return false;
    }
    BuildStamp::parse_from_tag(file_name).is_some_and(|stamp| stamp < keep_stamp)
}

fn is_obsolete_web_binary(file_name: &str, keep_stamp: BuildStamp) -> bool {
    if !file_name.starts_with("memevault-web_") || !file_name.to_ascii_lowercase().ends_with(".exe")
    {
        return false;
    }
    BuildStamp::parse_from_tag(file_name).is_some_and(|stamp| stamp < keep_stamp)
}

fn is_obsolete_mobile_apk(file_name: &str, keep_stamp: BuildStamp) -> bool {
    if !file_name.starts_with("memevault-mobile_")
        || !file_name.to_ascii_lowercase().ends_with(".apk")
    {
        return false;
    }
    BuildStamp::parse_from_tag(file_name).is_some_and(|stamp| stamp < keep_stamp)
}

/// Removes obsolete stamped `.exe` and `.apk` builds while preserving the build matching
/// `keep_stamp` (or newer) and canonical launchers (`memevault-desktop.exe`, `memevault-web.exe`,
/// `memevault-mobile.apk`).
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
                name.starts_with("memevault-mobile_") && name.to_ascii_lowercase().ends_with(".apk")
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
    let dirs = candidate_update_dirs();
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

    let dirs = candidate_update_dirs();
    let current_exe = std::env::current_exe().ok();
    let _ = cleanup_obsolete_builds_in_dirs(&dirs, update.stamp, current_exe.as_deref());

    let is_stable_launcher = current_exe
        .as_deref()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("memevault-desktop.exe"));

    #[cfg(windows)]
    if is_stable_launcher && let Some(launcher_path) = current_exe.as_deref() {
        return spawn_windows_launcher_swap(
            std::process::id(),
            &update.path,
            launcher_path,
            db_override,
        );
    }

    #[cfg(windows)]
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

    if let Some(parent) = update.path.parent() {
        let stable_launcher = parent.join("memevault-desktop.exe");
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
        let stable = ps_quote(&parent.join("memevault-desktop.exe"));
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

    Command::new("powershell")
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

    Command::new("powershell")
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
    fn parses_and_compares_memevault_build_stamps() {
        let older = BuildStamp::parse_from_tag("memevault-desktop_15-12-2026_10-03.exe").unwrap();
        let newer = BuildStamp::parse_from_tag("memevault-desktop_15-12-2026_11-30.exe").unwrap();
        let apk = BuildStamp::parse_from_tag("memevault-mobile_15-12-2026_11-30.apk").unwrap();
        let next_day = BuildStamp::parse_from_tag("v1.1.0-16-12-2026_08-00").unwrap();
        assert_eq!(newer, apk);
        assert!(newer > older);
        assert!(next_day > newer);
        assert_eq!(newer.display(), "15/12/2026 11:30");
    }

    #[test]
    fn finds_newest_local_exe_in_directory() {
        let dir = tempdir().unwrap();
        let cur_exe = dir.path().join("memevault-desktop_15-12-2026_10-03.exe");
        let new_exe = dir.path().join("memevault-desktop_15-12-2026_12-15.exe");
        let mid_exe = dir.path().join("memevault-desktop_15-12-2026_11-20.exe");
        for p in [&cur_exe, &mid_exe, &new_exe] {
            std::fs::write(p, b"MZ").unwrap();
        }

        let res = check_local_update_in_dirs(
            &[dir.path().to_path_buf()],
            "memevault-desktop_15-12-2026_10-03",
            Some(&cur_exe),
        )
        .unwrap();
        match res {
            UpdateCheckResult::Available(u) => {
                assert_eq!(u.file_name, "memevault-desktop_15-12-2026_12-15.exe");
                assert_eq!(u.build_display, "15/12/2026 12:15");
            }
            other => panic!("expected available update, got {other:?}"),
        }

        let up_to_date = check_local_update_in_dirs(
            &[dir.path().to_path_buf()],
            "memevault-desktop_15-12-2026_12-15",
            Some(&new_exe),
        )
        .unwrap();
        assert!(matches!(up_to_date, UpdateCheckResult::UpToDate { .. }));
    }

    #[test]
    fn github_release_check_is_disabled_and_parser_ready() {
        const { assert!(!GITHUB_RELEASE_UPGRADE_ENABLED) };
        assert!(check_github_release_update().unwrap().is_none());

        let sample = r#"{
            "tag_name": "v1.1.0-16-12-2026_09-30",
            "assets": [
                {
                    "name": "memevault-desktop_16-12-2026_09-30.exe",
                    "browser_download_url": "https://github.com/AlexGalhardo/meme-vault/releases/download/v1.1.0-16-12-2026_09-30/memevault-desktop_16-12-2026_09-30.exe"
                }
            ]
        }"#;
        let parsed = parse_github_release_json(sample, "memevault-desktop_15-12-2026_10-03")
            .unwrap()
            .expect("newer release candidate");
        assert_eq!(parsed.asset_name, "memevault-desktop_16-12-2026_09-30.exe");
        assert_eq!(parsed.build_display, "16/12/2026 09:30");
    }

    #[test]
    fn cleans_obsolete_exe_and_apk_keeping_current_builds_only() {
        let root = tempdir().unwrap();
        let desktop_dir = root.path().join("desktop");
        let mobile_dir = root.path().join("mobile");
        std::fs::create_dir_all(&desktop_dir).unwrap();
        std::fs::create_dir_all(&mobile_dir).unwrap();

        let keep_stamp =
            BuildStamp::parse_from_tag("memevault-desktop_15-12-2026_12-00.exe").unwrap();

        let keep_files = [
            desktop_dir.join("memevault-desktop.exe"),
            desktop_dir.join("memevault-desktop_15-12-2026_12-00.exe"),
            mobile_dir.join("memevault-mobile.apk"),
            mobile_dir.join("memevault-mobile_15-12-2026_12-00.apk"),
        ];
        let old_files = [
            desktop_dir.join("memevault-desktop_15-12-2026_10-03.exe"),
            mobile_dir.join("memevault-mobile_15-12-2026_10-03.apk"),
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
                "memevault-desktop_15-12-2026_10-03.exe",
                "memevault-mobile_15-12-2026_10-03.apk",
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
