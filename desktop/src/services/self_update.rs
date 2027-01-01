//! In-app update of the desktop app from GitHub release assets: download, verify SHA-256,
//! replace the running executable or app bundle (or run the installer), and relaunch.

use std::ffi::OsString;
use std::io::{Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ring::digest::{Context, SHA256};
use ring::rand::{SecureRandom as _, SystemRandom};
use serde::Deserialize;

use crate::domain::{GITHUB_REPO, SemVer};
use crate::media::system_tool;

/// In-app self-update is supported on Windows x64, macOS Apple Silicon (`.app` bundle via `.dmg`
/// and portable `.tar.gz`), and Linux x64 (`.AppImage` and portable `.tar.gz`).
pub const IN_APP_UPDATE_SUPPORTED: bool = cfg!(windows)
    || (cfg!(target_os = "macos") && cfg!(target_arch = "aarch64"))
    || (cfg!(target_os = "linux") && cfg!(target_arch = "x86_64"));

const PORTABLE_ASSET: &str = "doclip-desktop-windows-x64.exe";
const MACOS_PORTABLE_ASSET: &str = "doclip-macos-arm64.tar.gz";
const MACOS_PORTABLE_DESKTOP_ENTRY: &str = "doclip-desktop-macos-arm64";
const MACOS_PORTABLE_WEB_ENTRY: &str = "doclip-web-macos-arm64";
const LINUX_PORTABLE_ASSET: &str = "doclip-linux-x64.tar.gz";
const LINUX_PORTABLE_DESKTOP_ENTRY: &str = "doclip-desktop-linux-x64";
const LINUX_PORTABLE_WEB_ENTRY: &str = "doclip-web-linux-x64";
const INSTALLED_EXE_NAME: &str = "doclip-desktop.exe";
/// `AppId` of `packaging/windows/doclip.iss`, which Inno Setup writes into its uninstall log.
const INSTALLER_APP_ID: &[u8] = b"7B4F9E3C-2C19-4C4B-9D8A-1F5E8C3B9D10";
const MAX_ASSET_BYTES: u64 = 1 << 30;
const TEMP_DIR_PREFIX: &str = "doclip-update-";
/// A new build that dies this quickly with an error is rolled back.
const LAUNCH_GRACE: Duration = Duration::from_millis(1500);

static IN_PROGRESS: AtomicBool = AtomicBool::new(false);
static CANCELLED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallKind {
    /// A single Windows `.exe` in a writable folder, replaced in place.
    Portable,
    /// Updated by the Windows release installer, elevated when the folder is not writable.
    Installer { all_users: bool },
    /// A macOS `DoClip.app` bundle, updated in place from the release `.dmg`.
    MacAppBundle { app_bundle: PathBuf },
    /// A standalone macOS `doclip-desktop` binary, updated from `doclip-macos-arm64.tar.gz`.
    MacPortable,
    /// A Linux `.AppImage` (detected via `APPIMAGE`), replaced in place from the release `.AppImage`.
    LinuxAppImage { appimage: PathBuf },
    /// A standalone Linux `doclip-desktop` binary, updated from `doclip-linux-x64.tar.gz`.
    LinuxPortable,
}

/// The release asset to install, with what GitHub says its bytes must be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdatePlan {
    pub version: String,
    pub asset_name: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// A downloaded and verified update. Dropping it before it is installed deletes the download.
#[derive(Debug)]
pub struct StagedUpdate {
    kind: InstallKind,
    exe: PathBuf,
    file: PathBuf,
    /// Checked again when the file is used, as it sits in a folder the user can write to.
    size: u64,
    sha256: String,
    handed_over: bool,
}

impl Drop for StagedUpdate {
    fn drop(&mut self) {
        if !self.handed_over {
            discard_download(&self.file, &self.kind);
        }
    }
}

#[derive(Deserialize)]
struct ReleasePayload {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    digest: Option<String>,
}

fn parse_sha256(digest: &str) -> Option<String> {
    let hex = digest.strip_prefix("sha256:")?;
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| hex.to_ascii_lowercase())
}

/// Only an asset of this repository's own release is accepted. The comparison is exact because
/// curl would resolve `..` segments into another repository.
fn is_release_asset_url(url: &str, tag: &str, asset_name: &str) -> bool {
    let plain_tag = !tag.starts_with('.')
        && tag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'+'));
    plain_tag
        && url == format!("https://github.com/{GITHUB_REPO}/releases/download/{tag}/{asset_name}")
}

/// Picks the asset for this kind of installation from a `/releases/latest` payload.
///
/// # Errors
/// When there is no newer release, or its asset cannot be trusted (URL, size or digest).
pub fn plan_update(
    body: &str,
    current_version: &str,
    kind: &InstallKind,
) -> Result<UpdatePlan, String> {
    let release: ReleasePayload = serde_json::from_str(body)
        .map_err(|err| format!("Invalid GitHub latest release JSON: {err}"))?;
    let newer = SemVer::parse(&release.tag_name)
        .zip(SemVer::parse(current_version))
        .filter(|(remote, current)| remote > current)
        .filter(|_| !release.draft && !release.prerelease);
    let Some((remote, _)) = newer else {
        return Err("There is no newer DoClip release.".into());
    };
    let version = format!("{}.{}.{}", remote.major, remote.minor, remote.patch);
    let asset_name = match kind {
        InstallKind::Portable => PORTABLE_ASSET.to_string(),
        InstallKind::Installer { .. } => format!("doclip-setup-{version}-windows-x64.exe"),
        InstallKind::MacAppBundle { .. } => format!("DoClip-{version}-macos-arm64.dmg"),
        InstallKind::MacPortable => MACOS_PORTABLE_ASSET.to_string(),
        InstallKind::LinuxAppImage { .. } => format!("DoClip-{version}-x86_64.AppImage"),
        InstallKind::LinuxPortable => LINUX_PORTABLE_ASSET.to_string(),
    };
    let Some(asset) = release.assets.into_iter().find(|a| a.name == asset_name) else {
        return Err(format!("Release {version} has no {asset_name}."));
    };
    if !is_release_asset_url(&asset.browser_download_url, &release.tag_name, &asset_name) {
        return Err("The release asset URL is not an official DoClip download.".into());
    }
    if asset.size == 0 || asset.size > MAX_ASSET_BYTES {
        return Err("The release asset has no usable size.".into());
    }
    let Some(sha256) = asset.digest.as_deref().and_then(parse_sha256) else {
        return Err("The release asset has no SHA-256 digest, so it cannot be verified.".into());
    };
    Ok(UpdatePlan {
        version,
        asset_name,
        url: asset.browser_download_url,
        size: asset.size,
        sha256,
    })
}

fn has_installer_log(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if !(name.starts_with("unins") && name.ends_with(".dat")) {
            return false;
        }
        let mut header = Vec::new();
        std::fs::File::open(entry.path())
            .and_then(|file| file.take(512).read_to_end(&mut header))
            .is_ok_and(|_| {
                header
                    .windows(INSTALLER_APP_ID.len())
                    .any(|w| w.eq_ignore_ascii_case(INSTALLER_APP_ID))
            })
    })
}

fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".doclip-write-probe-{}", std::process::id()));
    let created = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();
    if created {
        let _ = std::fs::remove_file(&probe);
    }
    created
}

/// Returns the enclosing `.app` bundle when `exe` lives at `<Name>.app/Contents/MacOS/<bin>`.
#[must_use]
pub fn detect_macos_app_bundle(exe: &Path) -> Option<PathBuf> {
    let macos_dir = exe.parent()?;
    if !macos_dir
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("MacOS"))
    {
        return None;
    }
    let contents_dir = macos_dir.parent()?;
    if !contents_dir
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("Contents"))
    {
        return None;
    }
    let bundle_dir = contents_dir.parent()?;
    bundle_dir
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
        .then(|| bundle_dir.to_path_buf())
}

/// Detects the Windows installation kind for `exe`.
#[must_use]
pub fn detect_windows_install_kind(exe: &Path) -> InstallKind {
    let Some(dir) = exe.parent() else {
        return InstallKind::Installer { all_users: true };
    };
    let writable = is_writable(dir);
    let installed = exe
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case(INSTALLED_EXE_NAME))
        && has_installer_log(dir);
    if installed || !writable {
        InstallKind::Installer {
            all_users: !writable,
        }
    } else {
        InstallKind::Portable
    }
}

/// Detects the macOS installation kind for `exe`.
#[must_use]
pub fn detect_macos_install_kind(exe: &Path) -> InstallKind {
    match detect_macos_app_bundle(exe) {
        Some(app_bundle) => InstallKind::MacAppBundle { app_bundle },
        None => InstallKind::MacPortable,
    }
}

/// Detects the Linux installation kind for `exe` and an optional `APPIMAGE` environment path.
#[must_use]
pub fn detect_linux_install_kind(_exe: &Path, appimage_env: Option<&Path>) -> InstallKind {
    match appimage_env.filter(|p| !p.as_os_str().is_empty()) {
        Some(appimage) => InstallKind::LinuxAppImage {
            appimage: appimage.to_path_buf(),
        },
        None => InstallKind::LinuxPortable,
    }
}

/// How the executable at `exe` got there, which decides how it is replaced.
#[must_use]
pub fn detect_install_kind(exe: &Path) -> InstallKind {
    #[cfg(windows)]
    {
        detect_windows_install_kind(exe)
    }
    #[cfg(target_os = "macos")]
    {
        detect_macos_install_kind(exe)
    }
    #[cfg(target_os = "linux")]
    {
        let appimage = std::env::var_os("APPIMAGE").map(PathBuf::from);
        detect_linux_install_kind(exe, appimage.as_deref())
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = exe;
        InstallKind::Portable
    }
}

fn hidden_command(program: PathBuf) -> Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn create_download_file(path: &Path) -> std::io::Result<std::fs::File> {
    // `create_new` never writes through a file or link that was already there.
    let _ = std::fs::remove_file(path);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        const FILE_SHARE_READ: u32 = 0x1;
        // Keeps the start-up cleanup of another instance from deleting a download in progress.
        options.share_mode(FILE_SHARE_READ);
    }
    options.open(path)
}

/// Copies `source` into `dest`, stopping as soon as it exceeds the announced size.
fn stream_to_file(
    source: &mut dyn Read,
    dest: &Path,
    expected: u64,
    progress: &dyn Fn(u64),
) -> Result<(), String> {
    let mut file =
        create_download_file(dest).map_err(|err| format!("Cannot write the update: {err}"))?;
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut received = 0_u64;
    loop {
        if CANCELLED.load(Ordering::Relaxed) {
            return Err("Update cancelled.".into());
        }
        let read = source
            .read(&mut buffer)
            .map_err(|err| format!("Download interrupted: {err}"))?;
        if read == 0 {
            break;
        }
        received += read as u64;
        if received > expected {
            return Err("The download is larger than the release asset.".into());
        }
        file.write_all(&buffer[..read])
            .map_err(|err| format!("Cannot write the update: {err}"))?;
        progress(received);
    }
    file.flush()
        .map_err(|err| format!("Cannot write the update: {err}"))
}

fn fetch_to_file(plan: &UpdatePlan, dest: &Path, progress: &dyn Fn(u64)) -> Result<(), String> {
    let mut child: Child = hidden_command(system_tool("curl.exe", "curl"))
        .args([
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "20",
            "--speed-limit",
            "1024",
            "--speed-time",
            "60",
            "-H",
            "User-Agent: DoClip-Desktop-Updater",
        ])
        .arg(&plan.url)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("Cannot start curl: {err}"))?;

    // Reading through a pipe gives exact progress and leaves no orphan if the app is closed.
    let streamed = match child.stdout.take() {
        Some(mut stdout) => stream_to_file(&mut stdout, dest, plan.size, progress),
        None => Err("curl has no output.".into()),
    };
    if let Err(err) = streamed {
        let _ = child.kill();
        let _ = child.wait();
        return Err(err);
    }
    let output = child
        .wait_with_output()
        .map_err(|err| format!("Download failed: {err}"))?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Download failed: {}", reason.trim()));
    }
    Ok(())
}

/// Opens `path` so that nothing can write, rename or delete it while the handle lives (Windows)
/// and checks the bytes behind that handle against the published size and SHA-256. Keep the
/// handle until the file has been used.
fn lock_verified(path: &Path, size: u64, sha256: &str) -> Result<std::fs::File, String> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        const FILE_SHARE_READ: u32 = 0x1;
        options.share_mode(FILE_SHARE_READ);
    }
    let mut file = options
        .open(path)
        .map_err(|err| format!("Cannot read the download: {err}"))?;
    let mut context = Context::new(&SHA256);
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut length = 0_u64;
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|err| format!("Cannot read the download: {err}"))?;
        if read == 0 {
            break;
        }
        length += read as u64;
        context.update(&buffer[..read]);
    }
    if length != size {
        return Err(format!(
            "The download is incomplete ({length} of {size} bytes)."
        ));
    }
    if !hex(context.finish().as_ref()).eq_ignore_ascii_case(sha256) {
        return Err("The download does not match the release SHA-256 digest.".into());
    }
    Ok(file)
}

fn verify_file(path: &Path, size: u64, sha256: &str) -> Result<(), String> {
    lock_verified(path, size, sha256).map(drop)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A new folder under `parent` whose name cannot be guessed, so nothing can be planted in it
/// beforehand.
fn create_staging_dir(parent: &Path) -> Result<PathBuf, String> {
    let mut random = [0_u8; 16];
    SystemRandom::new()
        .fill(&mut random)
        .map_err(|_| "No secure random numbers are available.".to_string())?;
    let dir = parent.join(format!("{TEMP_DIR_PREFIX}{}", hex(&random)));
    std::fs::create_dir(&dir).map_err(|err| format!("Cannot create the update folder: {err}"))?;
    Ok(dir)
}

fn uses_temp_staging_dir(kind: &InstallKind) -> bool {
    matches!(
        kind,
        InstallKind::Installer { .. }
            | InstallKind::MacAppBundle { .. }
            | InstallKind::MacPortable
            | InstallKind::LinuxPortable
    )
}

fn discard_download(file: &Path, kind: &InstallKind) {
    let _ = std::fs::remove_file(file);
    if uses_temp_staging_dir(kind)
        && let Some(dir) = file.parent()
    {
        let _ = std::fs::remove_dir(dir);
    }
}

fn sibling(exe: &Path, suffix: &str) -> PathBuf {
    let mut name = exe.file_name().map(OsString::from).unwrap_or_default();
    name.push(suffix);
    exe.with_file_name(name)
}

struct OneAtATime;

impl OneAtATime {
    fn acquire() -> Result<Self, String> {
        if IN_PROGRESS.swap(true, Ordering::SeqCst) {
            return Err("An update is already being downloaded.".into());
        }
        Ok(Self)
    }
}

impl Drop for OneAtATime {
    fn drop(&mut self) {
        IN_PROGRESS.store(false, Ordering::SeqCst);
    }
}

/// Downloads and verifies the planned asset. Nothing is left on disk when it fails.
///
/// # Errors
/// When another download is running, the transfer fails or the file does not verify.
pub fn download_update(
    plan: &UpdatePlan,
    exe: &Path,
    kind: InstallKind,
    progress: &dyn Fn(u64),
) -> Result<StagedUpdate, String> {
    let _guard = OneAtATime::acquire()?;
    let file = match &kind {
        // Same folder as the executable, so the final rename stays on one volume.
        InstallKind::Portable => sibling(exe, &format!(".{}.download", std::process::id())),
        InstallKind::LinuxAppImage { appimage } => {
            sibling(appimage, &format!(".{}.download", std::process::id()))
        }
        InstallKind::Installer { .. }
        | InstallKind::MacAppBundle { .. }
        | InstallKind::MacPortable
        | InstallKind::LinuxPortable => {
            create_staging_dir(&std::env::temp_dir())?.join(&plan.asset_name)
        }
    };
    let staged = StagedUpdate {
        kind,
        exe: exe.to_path_buf(),
        file,
        size: plan.size,
        sha256: plan.sha256.clone(),
        handed_over: false,
    };
    fetch_to_file(plan, &staged.file, progress)?;
    verify_file(&staged.file, plan.size, &plan.sha256)?;
    Ok(staged)
}

/// Stops a running download and waits briefly for its partial file to be removed.
pub fn cancel_and_wait() {
    CANCELLED.store(true, Ordering::Relaxed);
    let started = Instant::now();
    while IN_PROGRESS.load(Ordering::SeqCst) && started.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Moves the running executable aside, puts `downloaded` in its place and calls `launch`.
/// Windows allows renaming a running executable, not overwriting it. The new file is verified
/// where it will run and stays locked until it has been launched.
///
/// # Errors
/// When a step fails; the original executable is back at its path.
pub fn swap_and_launch(
    exe: &Path,
    downloaded: &Path,
    size: u64,
    sha256: &str,
    launch: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let mut old = sibling(exe, ".old");
    if old.exists() && std::fs::remove_file(&old).is_err() {
        // Another instance is still running from it.
        old = sibling(exe, &format!(".{}.old", std::process::id()));
    }
    std::fs::rename(exe, &old).map_err(|err| format!("Cannot set the running app aside: {err}"))?;
    let restore = |cause: String| match std::fs::rename(&old, exe) {
        Ok(()) => cause,
        Err(err) => format!("{cause} The previous version is kept as a .old file ({err})."),
    };
    if let Err(err) = std::fs::rename(downloaded, exe) {
        return Err(restore(format!(
            "Cannot put the new version in place: {err}."
        )));
    }
    let launched = lock_verified(exe, size, sha256).and_then(|_lock| launch(exe));
    if let Err(err) = launched {
        let _ = std::fs::rename(exe, downloaded);
        return Err(restore(err));
    }
    Ok(())
}

fn launch_and_confirm(exe: &Path, args: &[OsString]) -> Result<(), String> {
    let mut child = Command::new(exe)
        .args(args)
        .spawn()
        .map_err(|err| format!("Cannot start the new version: {err}."))?;
    let started = Instant::now();
    while started.elapsed() < LAUNCH_GRACE {
        match child.try_wait() {
            Ok(Some(status)) if !status.success() => {
                return Err(format!("The new version closed on start ({status})."));
            }
            Ok(Some(_)) => break,
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    Ok(())
}

/// Quotes one argument the way the Microsoft C runtime splits a command line.
fn quote_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
        return arg.to_string();
    }
    let mut quoted = String::from("\"");
    let mut backslashes = 0;
    for c in arg.chars() {
        if c == '\\' {
            backslashes += 1;
            continue;
        }
        if c == '"' {
            backslashes = backslashes * 2 + 1;
        }
        quoted.extend(std::iter::repeat_n('\\', backslashes));
        quoted.push(c);
        backslashes = 0;
    }
    quoted.extend(std::iter::repeat_n('\\', backslashes * 2));
    quoted.push('"');
    quoted
}

fn command_line(args: &[OsString]) -> String {
    args.iter()
        .map(|a| quote_arg(&a.to_string_lossy()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Values travel as environment variables, so no path is ever parsed as PowerShell code.
/// The installer is hashed through a handle that denies writing and deleting, which is held
/// until it exits, so what runs (possibly elevated) is what was verified.
const INSTALL_SCRIPT: &str = "\
    $app = Get-Process -Id $env:DOCLIP_UPDATE_PID -ErrorAction SilentlyContinue; \
    if ($app) { $null = $app.WaitForExit(30000) }; \
    $code = 1; $lock = $null; \
    try { \
        $lock = [IO.File]::Open($env:DOCLIP_UPDATE_SETUP, 'Open', 'Read', 'Read'); \
        $hash = [Security.Cryptography.SHA256]::Create().ComputeHash($lock); \
        if ([BitConverter]::ToString($hash).Replace('-', '') -eq $env:DOCLIP_UPDATE_SHA256) { \
            $setup = Start-Process -FilePath $env:DOCLIP_UPDATE_SETUP \
                -ArgumentList $env:DOCLIP_UPDATE_SETUP_ARGS -WindowStyle Hidden -PassThru -ErrorAction Stop; \
            $null = $setup.Handle; $setup.WaitForExit(); $code = $setup.ExitCode \
        } \
    } catch {} finally { if ($lock) { $lock.Dispose() } }; \
    $target = $env:DOCLIP_UPDATE_APP; \
    if ($code -ne 0 -or -not (Test-Path -LiteralPath $target)) { $target = $env:DOCLIP_UPDATE_FALLBACK }; \
    if ($env:DOCLIP_UPDATE_APP_ARGS) { \
        Start-Process -FilePath $target -ArgumentList $env:DOCLIP_UPDATE_APP_ARGS \
    } else { \
        Start-Process -FilePath $target \
    }; \
    Remove-Item -LiteralPath $env:DOCLIP_UPDATE_SETUP -Force -ErrorAction SilentlyContinue; \
    try { [IO.Directory]::Delete((Split-Path -Parent $env:DOCLIP_UPDATE_SETUP)) } catch {}";

struct InstallerRun<'a> {
    wait_pid: u32,
    setup: &'a Path,
    sha256: &'a str,
    setup_args: &'a str,
    app: &'a Path,
    fallback_app: &'a Path,
    args: &'a [OsString],
}

/// Spawns the hidden helper that outlives this process: it waits for it to exit, runs the
/// installer and starts the app again, the previous one if the installer failed.
fn spawn_installer_helper(run: &InstallerRun<'_>) -> Result<Child, String> {
    hidden_command(system_tool(
        "WindowsPowerShell\\v1.0\\powershell.exe",
        "powershell",
    ))
    .args(["-NoProfile", "-NonInteractive", "-Command", INSTALL_SCRIPT])
    .env("DOCLIP_UPDATE_PID", run.wait_pid.to_string())
    .env("DOCLIP_UPDATE_SETUP", run.setup)
    .env("DOCLIP_UPDATE_SHA256", run.sha256)
    .env("DOCLIP_UPDATE_SETUP_ARGS", run.setup_args)
    .env("DOCLIP_UPDATE_APP", run.app)
    .env("DOCLIP_UPDATE_FALLBACK", run.fallback_app)
    .env("DOCLIP_UPDATE_APP_ARGS", command_line(run.args))
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .map_err(|err| format!("Cannot schedule the installer: {err}"))
}

fn setup_arguments(dir: &Path, all_users: bool) -> String {
    let scope = if all_users {
        "/ALLUSERS"
    } else {
        "/CURRENTUSER"
    };
    format!(
        "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- {scope} /DIR=\"{}\"",
        dir.display()
    )
}

fn set_executable(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
            .map_err(|err| format!("Cannot mark the updated binary executable: {err}"))?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

fn sha256_of_file(path: &Path) -> Result<(u64, String), String> {
    let mut file =
        std::fs::File::open(path).map_err(|err| format!("Cannot read extracted update: {err}"))?;
    let mut context = Context::new(&SHA256);
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut length = 0_u64;
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|err| format!("Cannot read extracted update: {err}"))?;
        if read == 0 {
            break;
        }
        length += read as u64;
        context.update(&buffer[..read]);
    }
    Ok((length, hex(context.finish().as_ref())))
}

/// Escapes one string as a single-quoted POSIX shell literal (`'...'`).
fn shell_quote(raw: &str) -> String {
    format!("'{}'", raw.replace('\'', r"'\''"))
}

struct DmgMount {
    mount_point: PathBuf,
}

impl Drop for DmgMount {
    fn drop(&mut self) {
        let _ = Command::new("hdiutil")
            .args(["detach", "-force"])
            .arg(&self.mount_point)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn copy_bundle_dir(src: &Path, dst: &Path) -> Result<(), String> {
    let status = Command::new("ditto")
        .arg(src)
        .arg(dst)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|err| format!("Cannot copy DoClip.app with ditto: {err}"))?;
    if !status.status.success() {
        let stderr = String::from_utf8_lossy(&status.stderr);
        return Err(format!("Failed to copy DoClip.app: {}", stderr.trim()));
    }
    Ok(())
}

fn launch_macos_app_bundle(app_bundle: &Path, args: &[OsString]) -> Result<(), String> {
    let mut cmd = Command::new("open");
    cmd.arg("-n").arg(app_bundle);
    if !args.is_empty() {
        cmd.arg("--args").args(args);
    }
    let output = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|err| format!("Cannot relaunch {}: {err}", app_bundle.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "Failed to relaunch {}: {}",
            app_bundle.display(),
            stderr.trim()
        ));
    }
    Ok(())
}

/// Replaces `app_bundle` with `new_bundle` and calls `launch`. On failure restores the previous
/// bundle in place.
pub fn swap_app_bundle_and_launch(
    app_bundle: &Path,
    new_bundle: &Path,
    launch: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let backup = sibling(app_bundle, ".old");
    if backup.exists() {
        let _ = std::fs::remove_dir_all(&backup);
    }
    std::fs::rename(app_bundle, &backup)
        .map_err(|err| format!("Cannot move current app bundle aside: {err}"))?;

    let restore = |cause: String| match std::fs::rename(&backup, app_bundle) {
        Ok(()) => cause,
        Err(err) => format!(
            "{cause} Previous bundle kept at {} ({err}).",
            backup.display()
        ),
    };

    // `rename` fails with EXDEV across volumes (e.g. /var/folders -> /Applications); fall back to `ditto`.
    let placed = if std::fs::rename(new_bundle, app_bundle).is_ok() {
        Ok(())
    } else {
        copy_bundle_dir(new_bundle, app_bundle).inspect(|()| {
            let _ = std::fs::remove_dir_all(new_bundle);
        })
    };
    if let Err(err) = placed {
        let _ = std::fs::remove_dir_all(app_bundle);
        return Err(restore(err));
    }

    if let Err(err) = launch(app_bundle) {
        let _ = std::fs::remove_dir_all(app_bundle);
        return Err(restore(err));
    }

    let _ = std::fs::remove_dir_all(&backup);
    Ok(())
}

fn install_mac_app_bundle(
    staged: &StagedUpdate,
    app_bundle: &Path,
    args: &[OsString],
) -> Result<(), String> {
    verify_file(&staged.file, staged.size, &staged.sha256)?;

    let work_dir = create_staging_dir(&std::env::temp_dir())?;
    let mount_dir = work_dir.join("mnt");
    std::fs::create_dir(&mount_dir)
        .map_err(|err| format!("Cannot create DMG mount folder: {err}"))?;

    let result = (|| -> Result<(), String> {
        let attach = Command::new("hdiutil")
            .args(["attach", "-nobrowse", "-readonly", "-mountpoint"])
            .arg(&mount_dir)
            .arg(&staged.file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|err| format!("Cannot mount release DMG: {err}"))?;
        if !attach.status.success() {
            let stderr = String::from_utf8_lossy(&attach.stderr);
            return Err(format!("Failed to mount release DMG: {}", stderr.trim()));
        }
        let mount_guard = DmgMount {
            mount_point: mount_dir.clone(),
        };

        let dmg_app = mount_dir.join("DoClip.app");
        let dmg_exe = dmg_app.join("Contents/MacOS/doclip-desktop");
        if !dmg_exe.is_file() {
            return Err("The downloaded DMG does not contain DoClip.app.".into());
        }

        let staged_app = work_dir.join("DoClip.app");
        copy_bundle_dir(&dmg_app, &staged_app)?;
        drop(mount_guard);

        let _ = Command::new("xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(&staged_app)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        let parent = app_bundle
            .parent()
            .ok_or("The macOS Applications folder cannot be found.")?;
        if is_writable(parent) {
            swap_app_bundle_and_launch(app_bundle, &staged_app, |bundle| {
                launch_macos_app_bundle(bundle, args)
            })?;
        } else {
            // Non-admin macOS account updating inside /Applications: request elevation once.
            let backup = sibling(app_bundle, ".old");
            let shell_cmd = format!(
                "rm -rf {bak} && mv {dst} {bak} && (ditto {src} {dst} && rm -rf {bak} || (rm -rf {dst}; mv {bak} {dst}; exit 1))",
                bak = shell_quote(&backup.to_string_lossy()),
                dst = shell_quote(&app_bundle.to_string_lossy()),
                src = shell_quote(&staged_app.to_string_lossy()),
            );
            let apple_script = format!(
                "do shell script \"{}\" with administrator privileges",
                shell_cmd.replace('\\', "\\\\").replace('"', "\\\"")
            );
            let out = Command::new("osascript")
                .args(["-e", &apple_script])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .output()
                .map_err(|err| format!("Cannot run macOS administrator install: {err}"))?;
            if !out.status.success() {
                let stderr = String::from_utf8_lossy(&out.stderr);
                return Err(format!(
                    "Administrator install was cancelled or failed: {}",
                    stderr.trim()
                ));
            }
            launch_macos_app_bundle(app_bundle, args)?;
        }
        Ok(())
    })();

    let _ = std::fs::remove_dir_all(&work_dir);
    if result.is_ok() {
        discard_download(&staged.file, &staged.kind);
    }
    result
}

fn install_tarball_portable(
    staged: &StagedUpdate,
    desktop_entry: &str,
    web_entry: &str,
    args: &[OsString],
) -> Result<(), String> {
    verify_file(&staged.file, staged.size, &staged.sha256)?;

    let extract_dir = create_staging_dir(&std::env::temp_dir())?;
    let result = (|| -> Result<(), String> {
        let out = Command::new("tar")
            .arg("-xzf")
            .arg(&staged.file)
            .arg("-C")
            .arg(&extract_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|err| format!("Cannot extract release archive: {err}"))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(format!(
                "Failed to extract release archive: {}",
                stderr.trim()
            ));
        }

        let extracted_desktop = extract_dir.join(desktop_entry);
        if !extracted_desktop.is_file() {
            return Err(format!("Release archive does not contain {desktop_entry}."));
        }

        let staged_bin = sibling(&staged.exe, &format!(".{}.download", std::process::id()));
        std::fs::copy(&extracted_desktop, &staged_bin)
            .map_err(|err| format!("Cannot stage updated binary: {err}"))?;
        set_executable(&staged_bin)?;
        let (bin_size, bin_sha256) = sha256_of_file(&staged_bin)?;

        let swapped = swap_and_launch(&staged.exe, &staged_bin, bin_size, &bin_sha256, |exe| {
            launch_and_confirm(exe, args)
        });
        if swapped.is_err() {
            let _ = std::fs::remove_file(&staged_bin);
            return swapped;
        }

        // Keep sibling doclip-web in sync when present next to the portable desktop binary.
        let extracted_web = extract_dir.join(web_entry);
        if let Some(dir) = staged.exe.parent() {
            let sibling_web = dir.join("doclip-web");
            if sibling_web.is_file() && extracted_web.is_file() {
                let web_tmp = sibling(&sibling_web, &format!(".{}.new", std::process::id()));
                if std::fs::copy(&extracted_web, &web_tmp).is_ok()
                    && set_executable(&web_tmp).is_ok()
                {
                    let _ = std::fs::rename(&web_tmp, &sibling_web);
                } else {
                    let _ = std::fs::remove_file(&web_tmp);
                }
            }
        }
        Ok(())
    })();

    let _ = std::fs::remove_dir_all(&extract_dir);
    if result.is_ok() {
        discard_download(&staged.file, &staged.kind);
    }
    result
}

/// Installs a verified update and starts the new version with `args`. On success the caller
/// must quit the app.
///
/// # Errors
/// When the update cannot be applied; the running installation is left as it was.
pub fn install(mut staged: StagedUpdate, args: &[OsString]) -> Result<(), String> {
    match &staged.kind {
        InstallKind::Portable => swap_and_launch(
            &staged.exe,
            &staged.file,
            staged.size,
            &staged.sha256,
            |exe| launch_and_confirm(exe, args),
        )?,
        InstallKind::Installer { all_users } => {
            let all_users = *all_users;
            let dir = staged
                .exe
                .parent()
                .ok_or("The app folder cannot be found.")?;
            // The helper checks it again; this one can still report the problem on screen.
            verify_file(&staged.file, staged.size, &staged.sha256)?;
            spawn_installer_helper(&InstallerRun {
                wait_pid: std::process::id(),
                setup: &staged.file,
                sha256: &staged.sha256,
                setup_args: &setup_arguments(dir, all_users),
                app: &dir.join(INSTALLED_EXE_NAME),
                fallback_app: &staged.exe,
                args,
            })?;
        }
        InstallKind::MacAppBundle { app_bundle } => {
            let bundle = app_bundle.clone();
            install_mac_app_bundle(&staged, &bundle, args)?;
        }
        InstallKind::MacPortable => {
            install_tarball_portable(
                &staged,
                MACOS_PORTABLE_DESKTOP_ENTRY,
                MACOS_PORTABLE_WEB_ENTRY,
                args,
            )?;
        }
        InstallKind::LinuxAppImage { appimage } => {
            verify_file(&staged.file, staged.size, &staged.sha256)?;
            set_executable(&staged.file)?;
            let target = appimage.clone();
            swap_and_launch(&target, &staged.file, staged.size, &staged.sha256, |exe| {
                launch_and_confirm(exe, args)
            })?;
        }
        InstallKind::LinuxPortable => {
            install_tarball_portable(
                &staged,
                LINUX_PORTABLE_DESKTOP_ENTRY,
                LINUX_PORTABLE_WEB_ENTRY,
                args,
            )?;
        }
    }
    staged.handed_over = true;
    Ok(())
}

fn is_leftover(file_name: &str, exe_name: &str) -> bool {
    let Some(rest) = file_name.strip_prefix(exe_name) else {
        return false;
    };
    let numbered = |suffix: &str| {
        rest.strip_prefix('.')
            .and_then(|r| r.strip_suffix(suffix))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    rest == ".old" || numbered(".old") || numbered(".download")
}

/// Deletes what an earlier update left next to `exe` and returns how many files are still locked.
pub fn cleanup_leftovers(exe: &Path) -> usize {
    let Some((dir, exe_name)) = exe.parent().zip(exe.file_name().and_then(|n| n.to_str())) else {
        return 0;
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_str()
                .is_some_and(|n| is_leftover(n, exe_name))
        })
        .filter(|e| std::fs::remove_file(e.path()).is_err())
        .count()
}

/// Installer downloads orphaned by a crash. Recent ones may belong to a helper still running.
fn cleanup_stale_temp_dirs() {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for entry in entries.flatten() {
        let stale = entry
            .file_name()
            .to_string_lossy()
            .starts_with(TEMP_DIR_PREFIX)
            && entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| m.elapsed().ok())
                .is_some_and(|age| age > Duration::from_secs(24 * 3600));
        if stale {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Start-up cleanup. Retries because the replaced process may still be exiting.
pub fn cleanup_in_background() {
    if !IN_APP_UPDATE_SUPPORTED {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    std::thread::spawn(move || {
        cleanup_stale_temp_dirs();
        if let Some(bundle) = detect_macos_app_bundle(&exe) {
            let backup = sibling(&bundle, ".old");
            if backup.is_dir() {
                let _ = std::fs::remove_dir_all(&backup);
            }
        }
        for _ in 0..30 {
            if cleanup_leftovers(&exe) == 0 {
                break;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    const DIGEST_OF_ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn release(tag: &str, asset: &str, url: &str, size: u64, digest: &str) -> String {
        serde_json::json!({
            "tag_name": tag,
            "assets": [{
                "name": asset,
                "browser_download_url": url,
                "size": size,
                "digest": digest,
            }],
        })
        .to_string()
    }

    fn official_url(tag: &str, asset: &str) -> String {
        format!("https://github.com/AlexGalhardo/doclip/releases/download/{tag}/{asset}")
    }

    #[test]
    fn plans_the_asset_of_each_kind_with_its_size_digest_and_version() {
        let digest = format!("sha256:{DIGEST_OF_ABC}");
        let url = official_url("v0.16.0", PORTABLE_ASSET);
        let body = release("v0.16.0", PORTABLE_ASSET, &url, 3, &digest);
        let plan = plan_update(&body, "0.15.0", &InstallKind::Portable).unwrap();
        assert_eq!(plan.version, "0.16.0");
        assert_eq!(plan.url, url);
        assert_eq!(plan.size, 3);
        assert_eq!(plan.sha256, DIGEST_OF_ABC);

        let setup = "doclip-setup-0.16.0-windows-x64.exe";
        let body = release(
            "v0.16.0",
            setup,
            &official_url("v0.16.0", setup),
            3,
            &digest,
        );
        let kind = InstallKind::Installer { all_users: false };
        assert_eq!(
            plan_update(&body, "0.15.0", &kind).unwrap().asset_name,
            setup
        );
        assert!(plan_update(&body, "0.15.0", &InstallKind::Portable).is_err());

        // macOS .app bundle (.dmg) & portable (.tar.gz)
        let dmg = "DoClip-0.20.3-macos-arm64.dmg";
        let dmg_body = release("v0.20.3", dmg, &official_url("v0.20.3", dmg), 3, &digest);
        let mac_app = InstallKind::MacAppBundle {
            app_bundle: PathBuf::from("/Applications/DoClip.app"),
        };
        assert_eq!(
            plan_update(&dmg_body, "0.20.2", &mac_app)
                .unwrap()
                .asset_name,
            dmg
        );

        let mac_tar_body = release(
            "v0.20.3",
            MACOS_PORTABLE_ASSET,
            &official_url("v0.20.3", MACOS_PORTABLE_ASSET),
            3,
            &digest,
        );
        assert_eq!(
            plan_update(&mac_tar_body, "0.20.2", &InstallKind::MacPortable)
                .unwrap()
                .asset_name,
            MACOS_PORTABLE_ASSET
        );

        // Linux AppImage & portable (.tar.gz)
        let appimage = "DoClip-0.20.3-x86_64.AppImage";
        let appimage_body = release(
            "v0.20.3",
            appimage,
            &official_url("v0.20.3", appimage),
            3,
            &digest,
        );
        let linux_ai = InstallKind::LinuxAppImage {
            appimage: PathBuf::from("/home/user/DoClip.AppImage"),
        };
        assert_eq!(
            plan_update(&appimage_body, "0.20.2", &linux_ai)
                .unwrap()
                .asset_name,
            appimage
        );

        let linux_tar_body = release(
            "v0.20.3",
            LINUX_PORTABLE_ASSET,
            &official_url("v0.20.3", LINUX_PORTABLE_ASSET),
            3,
            &digest,
        );
        assert_eq!(
            plan_update(&linux_tar_body, "0.20.2", &InstallKind::LinuxPortable)
                .unwrap()
                .asset_name,
            LINUX_PORTABLE_ASSET
        );
    }

    #[test]
    fn rejects_releases_that_cannot_be_trusted() {
        let digest = format!("sha256:{DIGEST_OF_ABC}");
        let url = official_url("v0.16.0", PORTABLE_ASSET);
        let plan = |body: String| plan_update(&body, "0.15.0", &InstallKind::Portable);

        for bad in ["", "md5:abc", "sha256:1234", DIGEST_OF_ABC] {
            let body = release("v0.16.0", PORTABLE_ASSET, &url, 3, bad);
            assert!(plan(body).is_err(), "digest {bad:?}");
        }
        let no_digest = format!(
            r#"{{"tag_name":"v0.16.0","assets":[{{"name":"{PORTABLE_ASSET}","browser_download_url":"{url}","size":3,"digest":null}}]}}"#
        );
        assert!(plan(no_digest).unwrap_err().contains("SHA-256"));
        assert!(plan(release("v0.16.0", PORTABLE_ASSET, &url, 0, &digest)).is_err());

        for url in [
            format!(
                "http://github.com/AlexGalhardo/doclip/releases/download/v0.16.0/{PORTABLE_ASSET}"
            ),
            format!("https://github.com/evil/doclip/releases/download/v0.16.0/{PORTABLE_ASSET}"),
            format!(
                "https://github.com/AlexGalhardo/doclip/releases/download/../../../../evil/x/{PORTABLE_ASSET}"
            ),
            format!("https://evil.example/{PORTABLE_ASSET}"),
        ] {
            let body = release("v0.16.0", PORTABLE_ASSET, &url, 3, &digest);
            assert!(plan(body).is_err(), "url {url}");
        }

        for old in ["v0.15.0", "v0.14.9", "nightly"] {
            let body = release(
                old,
                PORTABLE_ASSET,
                &official_url(old, PORTABLE_ASSET),
                3,
                &digest,
            );
            assert!(plan(body).is_err(), "tag {old}");
        }
    }

    #[test]
    fn verification_fails_on_any_difference() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("asset.exe");
        std::fs::write(&file, b"abc").unwrap();
        verify_file(&file, 3, DIGEST_OF_ABC).unwrap();
        assert!(verify_file(&file, 4, DIGEST_OF_ABC).is_err());
        std::fs::write(&file, b"abd").unwrap();
        assert!(
            verify_file(&file, 3, DIGEST_OF_ABC)
                .unwrap_err()
                .contains("digest")
        );
        assert!(verify_file(&dir.path().join("missing"), 3, DIGEST_OF_ABC).is_err());
    }

    #[test]
    fn streaming_reports_progress_and_stops_when_oversized() {
        let dir = tempdir().unwrap();
        let dest = dir.path().join("asset.download");
        let last = std::cell::Cell::new(0);
        stream_to_file(&mut &b"abc"[..], &dest, 3, &|n| last.set(n)).unwrap();
        assert_eq!(last.get(), 3);
        assert_eq!(std::fs::read(&dest).unwrap(), b"abc");
        assert!(stream_to_file(&mut &b"abcd"[..], &dest, 3, &|_| {}).is_err());
    }

    #[test]
    fn an_update_dropped_before_install_removes_its_download() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("app.exe.1.download");
        std::fs::write(&file, b"new").unwrap();
        drop(StagedUpdate {
            kind: InstallKind::Portable,
            exe: dir.path().join("app.exe"),
            file: file.clone(),
            size: 3,
            sha256: String::new(),
            handed_over: false,
        });
        assert!(!file.exists());
    }

    /// SHA-256 and size of the "new" bytes written by `swap_fixture`.
    const DIGEST_OF_NEW: &str = "11507a0e2f5e69d5dfa40a62a1bd7b6ee57e6bcd85c67c9b8431b36fff21c437";

    fn swap(
        exe: &Path,
        downloaded: &Path,
        launch: impl FnOnce(&Path) -> Result<(), String>,
    ) -> Result<(), String> {
        swap_and_launch(exe, downloaded, 3, DIGEST_OF_NEW, launch)
    }

    fn swap_fixture(dir: &Path) -> (PathBuf, PathBuf) {
        let exe = dir.join("doclip-desktop-windows-x64.exe");
        let downloaded = sibling(&exe, ".1.download");
        std::fs::write(&exe, b"old").unwrap();
        std::fs::write(&downloaded, b"new").unwrap();
        (exe, downloaded)
    }

    #[test]
    fn swap_puts_the_new_binary_at_the_original_path() {
        let dir = tempdir().unwrap();
        let (exe, downloaded) = swap_fixture(dir.path());
        std::fs::write(sibling(&exe, ".old"), b"older").unwrap();
        swap(&exe, &downloaded, |launched| {
            assert_eq!(std::fs::read(launched).unwrap(), b"new");
            // Nothing can replace it between the check and the launch.
            if cfg!(windows) {
                assert!(std::fs::write(launched, b"bad").is_err());
                assert!(std::fs::rename(launched, launched.with_extension("x")).is_err());
                assert!(std::fs::remove_file(launched).is_err());
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
        assert_eq!(std::fs::read(sibling(&exe, ".old")).unwrap(), b"old");
        assert!(!downloaded.exists());

        assert_eq!(cleanup_leftovers(&exe), 0);
        assert!(!sibling(&exe, ".old").exists());
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
    }

    #[test]
    fn swap_restores_the_original_when_the_launch_fails() {
        let dir = tempdir().unwrap();
        let (exe, downloaded) = swap_fixture(dir.path());
        let err = swap(&exe, &downloaded, |_| Err("boom".into())).unwrap_err();
        assert_eq!(err, "boom");
        assert_eq!(std::fs::read(&exe).unwrap(), b"old");
        assert!(!sibling(&exe, ".old").exists());
    }

    #[test]
    fn swap_restores_the_original_when_the_download_is_gone() {
        let dir = tempdir().unwrap();
        let (exe, downloaded) = swap_fixture(dir.path());
        std::fs::remove_file(&downloaded).unwrap();
        assert!(swap(&exe, &downloaded, |_| panic!("must not launch")).is_err());
        assert_eq!(std::fs::read(&exe).unwrap(), b"old");
    }

    #[test]
    fn a_download_changed_after_verification_is_not_launched() {
        let dir = tempdir().unwrap();
        let (exe, downloaded) = swap_fixture(dir.path());
        std::fs::write(&downloaded, b"bad").unwrap();
        let err = swap(&exe, &downloaded, |_| panic!("must not launch")).unwrap_err();
        assert!(err.contains("digest"), "{err}");
        assert_eq!(std::fs::read(&exe).unwrap(), b"old");
    }

    #[test]
    fn install_refuses_a_tampered_download_of_either_kind() {
        let temp_bundle = tempdir().unwrap();
        let kinds = [
            InstallKind::Portable,
            InstallKind::Installer { all_users: false },
            InstallKind::MacAppBundle {
                app_bundle: temp_bundle.path().join("DoClip.app"),
            },
            InstallKind::MacPortable,
            InstallKind::LinuxAppImage {
                appimage: temp_bundle.path().join("DoClip.AppImage"),
            },
            InstallKind::LinuxPortable,
        ];
        for kind in kinds {
            let dir = tempdir().unwrap();
            let (exe, downloaded) = swap_fixture(dir.path());
            std::fs::write(&downloaded, b"bad").unwrap();
            let staged = StagedUpdate {
                kind: kind.clone(),
                exe: exe.clone(),
                file: downloaded.clone(),
                size: 3,
                sha256: DIGEST_OF_NEW.into(),
                handed_over: false,
            };
            let err = install(staged, &[]).unwrap_err();
            assert!(err.contains("digest"), "{kind:?}: {err}");
            assert_eq!(std::fs::read(&exe).unwrap(), b"old", "{kind:?}");
            assert!(!downloaded.exists(), "{kind:?}");
        }
    }

    /// The test binary stands in for the new version: the lock held over it must not stop
    /// Windows from starting it.
    #[test]
    fn a_locked_executable_can_still_be_launched() {
        let dir = tempdir().unwrap();
        let exe = dir.path().join("app.exe");
        let downloaded = sibling(&exe, ".1.download");
        std::fs::write(&exe, b"old").unwrap();
        std::fs::copy(std::env::current_exe().unwrap(), &downloaded).unwrap();
        let bytes = std::fs::read(&downloaded).unwrap();
        let sha256 = hex(ring::digest::digest(&SHA256, &bytes).as_ref());
        let args = ["--exact", "no-such-test", "--quiet"].map(OsString::from);
        swap_and_launch(&exe, &downloaded, bytes.len() as u64, &sha256, |exe| {
            launch_and_confirm(exe, &args)
        })
        .unwrap();
    }

    #[test]
    fn staging_folders_are_new_and_unpredictable() {
        let dir = tempdir().unwrap();
        let first = create_staging_dir(dir.path()).unwrap();
        let second = create_staging_dir(dir.path()).unwrap();
        assert_ne!(first, second);
        let name = first.file_name().unwrap().to_str().unwrap();
        assert_eq!(name.len(), TEMP_DIR_PREFIX.len() + 32);
    }

    #[test]
    fn cleanup_only_touches_leftovers_of_this_executable() {
        let dir = tempdir().unwrap();
        let exe = dir.path().join("app.exe");
        let leftovers = ["app.exe.old", "app.exe.42.old", "app.exe.42.download"];
        let others = [
            "app.exe",
            "other.exe.old",
            "app.exe.bak",
            "app.exe.x.old",
            "notes.old",
        ];
        for name in leftovers.iter().chain(&others) {
            std::fs::write(dir.path().join(name), b"x").unwrap();
        }
        assert_eq!(cleanup_leftovers(&exe), 0);
        for name in leftovers {
            assert!(!dir.path().join(name).exists(), "{name}");
        }
        for name in others {
            assert!(dir.path().join(name).exists(), "{name}");
        }
    }

    #[test]
    fn detects_portable_and_installed_copies() {
        let dir = tempdir().unwrap();
        let installed = dir.path().join(INSTALLED_EXE_NAME);
        assert_eq!(
            detect_windows_install_kind(&installed),
            InstallKind::Portable
        );

        let mut log = b"Inno Setup Uninstall Log (b) 64-bit".to_vec();
        log.resize(64, 0);
        log.extend_from_slice(b"{");
        log.extend_from_slice(INSTALLER_APP_ID);
        log.extend_from_slice(b"}");
        std::fs::write(dir.path().join("unins000.dat"), log).unwrap();
        assert_eq!(
            detect_windows_install_kind(&installed),
            InstallKind::Installer { all_users: false }
        );
        assert_eq!(
            detect_windows_install_kind(&dir.path().join(PORTABLE_ASSET)),
            InstallKind::Portable
        );

        let app_exe = PathBuf::from("/Applications/DoClip.app/Contents/MacOS/doclip-desktop");
        assert_eq!(
            detect_macos_install_kind(&app_exe),
            InstallKind::MacAppBundle {
                app_bundle: PathBuf::from("/Applications/DoClip.app")
            }
        );
        assert_eq!(
            detect_macos_install_kind(Path::new("/usr/local/bin/doclip-desktop")),
            InstallKind::MacPortable
        );

        let appimage = PathBuf::from("/home/user/DoClip.AppImage");
        assert_eq!(
            detect_linux_install_kind(Path::new("/tmp/.mount/doclip-desktop"), Some(&appimage)),
            InstallKind::LinuxAppImage { appimage }
        );
        assert_eq!(
            detect_linux_install_kind(Path::new("/usr/local/bin/doclip-desktop"), None),
            InstallKind::LinuxPortable
        );
    }

    #[test]
    fn swap_app_bundle_replaces_and_rolls_back_on_failure() {
        let dir = tempdir().unwrap();
        let app = dir.path().join("DoClip.app");
        let new_app = dir.path().join("new-DoClip.app");
        std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        std::fs::write(app.join("Contents/MacOS/doclip-desktop"), b"old-mac").unwrap();
        std::fs::create_dir_all(new_app.join("Contents/MacOS")).unwrap();
        std::fs::write(new_app.join("Contents/MacOS/doclip-desktop"), b"new-mac").unwrap();

        swap_app_bundle_and_launch(&app, &new_app, |launched| {
            assert_eq!(
                std::fs::read(launched.join("Contents/MacOS/doclip-desktop")).unwrap(),
                b"new-mac"
            );
            Ok(())
        })
        .unwrap();
        assert_eq!(
            std::fs::read(app.join("Contents/MacOS/doclip-desktop")).unwrap(),
            b"new-mac"
        );
        assert!(!sibling(&app, ".old").exists());

        // Rollback when relaunch fails
        let bad_app = dir.path().join("bad-DoClip.app");
        std::fs::create_dir_all(bad_app.join("Contents/MacOS")).unwrap();
        std::fs::write(bad_app.join("Contents/MacOS/doclip-desktop"), b"broken").unwrap();
        let err = swap_app_bundle_and_launch(&app, &bad_app, |_| Err("launch failed".into()))
            .unwrap_err();
        assert_eq!(err, "launch failed");
        assert_eq!(
            std::fs::read(app.join("Contents/MacOS/doclip-desktop")).unwrap(),
            b"new-mac"
        );
    }

    #[test]
    fn shell_quote_escapes_single_quotes() {
        assert_eq!(
            shell_quote("/Applications/DoClip.app"),
            "'/Applications/DoClip.app'"
        );
        assert_eq!(
            shell_quote("/Users/o'hara/DoClip.app"),
            r"'/Users/o'\''hara/DoClip.app'"
        );
    }

    #[test]
    fn installer_app_id_matches_the_inno_script() {
        let script = include_str!("../../../packaging/windows/doclip.iss");
        assert!(script.contains(std::str::from_utf8(INSTALLER_APP_ID).unwrap()));
    }

    #[test]
    fn quotes_arguments_like_the_c_runtime_expects() {
        assert_eq!(quote_arg("--db"), "--db");
        assert_eq!(quote_arg(""), "\"\"");
        assert_eq!(quote_arg(r"C:\a b\x.sqlite"), r#""C:\a b\x.sqlite""#);
        assert_eq!(quote_arg(r"C:\a b\"), r#""C:\a b\\""#);
        assert_eq!(quote_arg(r#"say "hi""#), r#""say \"hi\"""#);
    }

    /// Runs the helper against a batch file standing in for the installer and returns what the
    /// relaunched app received. wscript has no console, so nothing flashes on screen.
    #[cfg(windows)]
    fn run_installer_helper(setup_exit_code: u8, tampered: bool) -> Vec<String> {
        let dir = tempdir().unwrap();
        let setup_dir = dir.path().join("setup dir");
        std::fs::create_dir(&setup_dir).unwrap();
        let setup = setup_dir.join("fake-setup.cmd");
        // It also tries to append to itself, which the lock must refuse.
        let batch = format!(
            "@echo off\r\n> \"%~1\" echo ran\r\n\
             (>>\"%~f0\" echo rem) 2>nul && >\"%~1\" echo writable\r\n\
             exit /b {setup_exit_code}\r\n"
        );
        std::fs::write(&setup, &batch).unwrap();
        let sha256 = if tampered {
            DIGEST_OF_ABC.to_string()
        } else {
            hex(ring::digest::digest(&SHA256, batch.as_bytes()).as_ref())
        };
        let script = dir.path().join("record args.vbs");
        std::fs::write(
            &script,
            "Set out = CreateObject(\"Scripting.FileSystemObject\")\
             .CreateTextFile(WScript.Arguments(0), True)\r\n\
             For i = 1 To WScript.Arguments.Count - 1\r\n\
             out.WriteLine WScript.Arguments(i)\r\n\
             Next\r\n",
        )
        .unwrap();
        let setup_ran = dir.path().join("setup-ran.txt");
        let relaunched = dir.path().join("relaunched.txt");
        let args: Vec<OsString> = vec![
            "//B".into(),
            script.into(),
            relaunched.clone().into(),
            "--db".into(),
            r"C:\a folder\it's.sqlite".into(),
        ];
        let wscript = system_tool("wscript.exe", "wscript");
        let missing = dir.path().join("never-installed.exe");
        let mut exited = hidden_command(system_tool("cmd.exe", "cmd"))
            .args(["/C", "exit"])
            .spawn()
            .unwrap();
        exited.wait().unwrap();

        let status = spawn_installer_helper(&InstallerRun {
            wait_pid: exited.id(),
            setup: &setup,
            sha256: &sha256,
            setup_args: &command_line(&[setup_ran.clone().into()]),
            app: if setup_exit_code == 0 {
                &wscript
            } else {
                &missing
            },
            fallback_app: &wscript,
            args: &args,
        })
        .unwrap()
        .wait()
        .unwrap();
        assert!(status.success());

        let started = Instant::now();
        let mut recorded = String::new();
        while recorded.lines().count() < 2 && started.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(100));
            recorded = std::fs::read_to_string(&relaunched).unwrap_or_default();
        }
        if tampered {
            assert!(!setup_ran.exists(), "a tampered installer ran");
        } else {
            let marker = std::fs::read_to_string(&setup_ran).expect("the installer did not run");
            assert_eq!(marker.trim(), "ran", "the running installer was writable");
        }
        assert!(!setup_dir.exists(), "the download was left behind");
        recorded.lines().map(String::from).collect()
    }

    #[cfg(windows)]
    #[test]
    fn installer_helper_relaunches_with_the_same_arguments() {
        assert_eq!(
            run_installer_helper(0, false),
            ["--db", r"C:\a folder\it's.sqlite"]
        );
    }

    #[cfg(windows)]
    #[test]
    fn installer_helper_relaunches_the_previous_app_when_setup_fails() {
        assert_eq!(
            run_installer_helper(1, false),
            ["--db", r"C:\a folder\it's.sqlite"]
        );
    }

    #[cfg(windows)]
    #[test]
    fn installer_helper_refuses_an_installer_changed_after_verification() {
        assert_eq!(
            run_installer_helper(0, true),
            ["--db", r"C:\a folder\it's.sqlite"]
        );
    }

    #[test]
    #[ignore = "downloads the latest release asset (about 60 MB) from GitHub"]
    fn live_latest_release_downloads_verifies_and_swaps() {
        let body = crate::services::updater::fetch_github_latest_release_json().unwrap();
        let plan = plan_update(&body, "0.0.0", &InstallKind::Portable).unwrap();
        let dir = tempdir().unwrap();
        let exe = dir.path().join(PORTABLE_ASSET);
        std::fs::write(&exe, b"dummy").unwrap();

        let last = std::cell::Cell::new(0);
        let staged = download_update(&plan, &exe, InstallKind::Portable, &|n| last.set(n)).unwrap();
        assert_eq!(last.get(), plan.size);
        swap_and_launch(&staged.exe, &staged.file, plan.size, &plan.sha256, |_| {
            Ok(())
        })
        .unwrap();
        verify_file(&exe, plan.size, &plan.sha256).unwrap();
        assert_eq!(cleanup_leftovers(&exe), 0);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        println!("verified {} {} bytes", plan.version, plan.size);
    }
}
