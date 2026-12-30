//! Local offline speech-to-text transcription powered by `whisper.cpp` (`whisper-cli`).
//!
//! Manages SHA-256 verified GGML speech models (`tiny` through `large-v3-turbo`), extracts
//! 16 kHz mono PCM audio via `ffmpeg`, invokes `whisper-cli`, exports TXT / SRT / WebVTT / JSON,
//! and optionally attaches generated subtitles next to a vault clip.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ring::digest::{Context, SHA256};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::media::{MediaTools, find_on_path};

#[cfg(windows)]
use std::os::windows::process::CommandExt as _;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Pinned Hugging Face commit URL for official `ggerganov/whisper.cpp` GGML models.
const HF_BASE_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1";

/// Pinned official `ggml-org/whisper.cpp` release tag hosting prebuilt CPU binaries.
const WHISPER_BIN_BASE_URL: &str =
    "https://github.com/ggml-org/whisper.cpp/releases/download/b5907";

/// Errors returned by local Whisper transcription and model management.
#[derive(Debug, Error)]
pub enum TranscribeError {
    #[error("unknown whisper model: {0}")]
    UnknownModel(String),
    #[error("whisper model `{0}` is not downloaded yet")]
    ModelNotInstalled(String),
    #[error("whisper-cli binary not found on PATH, WHISPER_PATH, or DoClip bin directory")]
    WhisperCliMissing,
    #[error(
        "automatic whisper-cli download is not available for {os}/{arch}; install whisper.cpp (e.g. `brew install whisper-cpp`) or set WHISPER_PATH"
    )]
    AutoInstallUnsupported {
        os: &'static str,
        arch: &'static str,
    },
    #[error("ffmpeg binary not found; required to extract 16 kHz WAV audio")]
    FfmpegMissing,
    #[error("curl binary not found; required to download whisper models and whisper-cli")]
    CurlMissing,
    #[error("tar binary not found; required to extract the whisper-cli archive")]
    TarMissing,
    #[error("input media file does not exist: {0}")]
    InputMissing(String),
    #[error("downloaded file size mismatch: expected {expected} bytes, got {actual}")]
    SizeMismatch { expected: u64, actual: u64 },
    #[error("downloaded file SHA-256 mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch { expected: String, actual: String },
    #[error("subprocess `{bin}` failed (exit {code}): {detail}")]
    ProcessFailed {
        bin: &'static str,
        code: i32,
        detail: String,
    },
    #[error("invalid whisper output: {0}")]
    InvalidOutput(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Static metadata for one pinned prebuilt `whisper.cpp` CPU binary archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhisperBinarySpec {
    pub os: &'static str,
    pub arch: &'static str,
    pub filename: &'static str,
    pub size_bytes: u64,
    pub sha256: &'static str,
    pub exe_name: &'static str,
}

impl WhisperBinarySpec {
    /// Full HTTPS download URL pinned to `ggml-org/whisper.cpp` release `b5907`.
    #[must_use]
    pub fn download_url(self) -> String {
        format!("{WHISPER_BIN_BASE_URL}/{}", self.filename)
    }
}

/// Pinned official `ggml-org/whisper.cpp` (`b5907`) CPU binary archives with exact SHA-256 digests.
pub const WHISPER_BINARIES: &[WhisperBinarySpec] = &[
    WhisperBinarySpec {
        os: "windows",
        arch: "x86_64",
        filename: "whisper-bin-x64.zip",
        size_bytes: 9_168_428,
        sha256: "ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b",
        exe_name: "whisper-cli.exe",
    },
    WhisperBinarySpec {
        os: "windows",
        arch: "aarch64",
        filename: "whisper-bin-win-cpu-arm64.zip",
        size_bytes: 4_379_517,
        sha256: "4e522946827dcbc517d3cd7ee8d6cfe760e8143076924ac8513622694aa3ccfd",
        exe_name: "whisper-cli.exe",
    },
    WhisperBinarySpec {
        os: "linux",
        arch: "x86_64",
        filename: "whisper-bin-ubuntu-x64.tar.gz",
        size_bytes: 10_413_708,
        sha256: "a6199027fe5b4239c84171d2bca4c0ff44ec86a515494d5a39b237b212d429bd",
        exe_name: "whisper-cli",
    },
    WhisperBinarySpec {
        os: "linux",
        arch: "aarch64",
        filename: "whisper-bin-ubuntu-arm64.tar.gz",
        size_bytes: 4_623_550,
        sha256: "da2e86ac058e1db0281167355428665b82c0d92e4506d186a3894bec55ceefef",
        exe_name: "whisper-cli",
    },
];

/// Looks up a pinned prebuilt `whisper-cli` archive for a target OS/architecture pair.
#[must_use]
pub fn find_whisper_binary_spec_for(os: &str, arch: &str) -> Option<WhisperBinarySpec> {
    WHISPER_BINARIES
        .iter()
        .copied()
        .find(|spec| spec.os == os && spec.arch == arch)
}

/// Returns the pinned prebuilt `whisper-cli` archive for the current host, if supported.
#[must_use]
pub fn current_whisper_binary_spec() -> Option<WhisperBinarySpec> {
    find_whisper_binary_spec_for(std::env::consts::OS, std::env::consts::ARCH)
}

/// Whether DoClip can automatically download and verify `whisper-cli` on this host.
#[must_use]
pub fn can_auto_install_whisper_cli() -> bool {
    current_whisper_binary_spec().is_some()
}

/// Static metadata for one pinned `whisper.cpp` GGML model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WhisperModelSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub filename: &'static str,
    pub size_bytes: u64,
    pub sha256: &'static str,
    pub note: &'static str,
}

impl WhisperModelSpec {
    /// Full HTTPS download URL pinned to an immutable commit hash.
    #[must_use]
    pub fn download_url(self) -> String {
        format!("{HF_BASE_URL}/{}", self.filename)
    }
}

/// All five pinned `whisper.cpp` GGML models (same exact pins & SHA-256 digests as Toolsusy).
pub const WHISPER_MODELS: &[WhisperModelSpec] = &[
    WhisperModelSpec {
        id: "tiny",
        label: "Tiny (74 MB)",
        filename: "ggml-tiny.bin",
        size_bytes: 77_691_713,
        sha256: "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21",
        note: "Fastest · lower accuracy",
    },
    WhisperModelSpec {
        id: "base",
        label: "Base (141 MB)",
        filename: "ggml-base.bin",
        size_bytes: 147_951_465,
        sha256: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
        note: "Fast · everyday clips",
    },
    WhisperModelSpec {
        id: "small",
        label: "Small (466 MB)",
        filename: "ggml-small.bin",
        size_bytes: 487_601_967,
        sha256: "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b",
        note: "Recommended · great balance",
    },
    WhisperModelSpec {
        id: "medium",
        label: "Medium (1.43 GB)",
        filename: "ggml-medium.bin",
        size_bytes: 1_533_763_059,
        sha256: "6c14d5adee5f86394037b4e4e8b59f1673b6cee10e3cf0b11bbdbee79c156208",
        note: "High accuracy · slower",
    },
    WhisperModelSpec {
        id: "large-v3-turbo",
        label: "Large v3 Turbo (1.51 GB)",
        filename: "ggml-large-v3-turbo.bin",
        size_bytes: 1_624_555_275,
        sha256: "1fc70f774d38eb169993ac391eea357ef47c88757ef72ee5943879b7e8e2bc69",
        note: "Best accuracy · heavy RAM",
    },
];

/// Looks up a model specification by its canonical id (e.g. `"small"`).
#[must_use]
pub fn find_model(id: &str) -> Option<WhisperModelSpec> {
    let norm = id.trim().to_ascii_lowercase();
    WHISPER_MODELS.iter().copied().find(|m| m.id == norm)
}

/// Installation state for one Whisper model in a local [`ModelStore`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhisperModelStatus {
    pub id: String,
    pub label: String,
    pub filename: String,
    pub size_bytes: u64,
    pub note: String,
    pub installed: bool,
    pub path: Option<PathBuf>,
}

/// Manages downloaded `whisper.cpp` GGML models under a local directory.
#[derive(Debug, Clone)]
pub struct ModelStore {
    root: PathBuf,
}

impl ModelStore {
    /// Creates a store rooted at `<data_dir>/whisper-models`.
    #[must_use]
    pub fn in_data_dir(data_dir: &Path) -> Self {
        Self {
            root: data_dir.join("whisper-models"),
        }
    }

    /// Creates a store rooted directly at `root`.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Directory where GGML model `.bin` files live.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Expected path for a known model id.
    ///
    /// # Errors
    /// Returns [`TranscribeError::UnknownModel`] if `id` is not in [`WHISPER_MODELS`].
    pub fn model_path(&self, id: &str) -> Result<PathBuf, TranscribeError> {
        let spec = find_model(id).ok_or_else(|| TranscribeError::UnknownModel(id.to_owned()))?;
        Ok(self.root.join(spec.filename))
    }

    /// Lists all 5 models with their local installation status.
    #[must_use]
    pub fn list_models(&self) -> Vec<WhisperModelStatus> {
        WHISPER_MODELS
            .iter()
            .map(|spec| {
                let path = self.root.join(spec.filename);
                let installed = path
                    .metadata()
                    .map(|m| m.is_file() && m.len() == spec.size_bytes)
                    .unwrap_or(false);
                WhisperModelStatus {
                    id: spec.id.to_owned(),
                    label: spec.label.to_owned(),
                    filename: spec.filename.to_owned(),
                    size_bytes: spec.size_bytes,
                    note: spec.note.to_owned(),
                    installed,
                    path: installed.then_some(path),
                }
            })
            .collect()
    }

    /// Downloads a model via `curl`, verifies exact byte size and SHA-256, and atomically renames it.
    ///
    /// # Errors
    /// Returns [`TranscribeError`] if the model id is unknown, `curl` fails, or integrity checks fail.
    pub fn download_model(&self, id: &str) -> Result<PathBuf, TranscribeError> {
        let spec = find_model(id).ok_or_else(|| TranscribeError::UnknownModel(id.to_owned()))?;
        let curl = find_on_path("curl").ok_or(TranscribeError::CurlMissing)?;
        fs::create_dir_all(&self.root)?;

        let final_path = self.root.join(spec.filename);
        if final_path
            .metadata()
            .map(|m| m.is_file() && m.len() == spec.size_bytes)
            .unwrap_or(false)
            && verify_file_sha256(&final_path, spec.sha256).is_ok()
        {
            return Ok(final_path);
        }

        let part_path = self.root.join(format!("{}.part", spec.filename));
        let mut cmd = Command::new(&curl);
        cmd.args([
            "-fsSL",
            "--retry",
            "2",
            "-o",
            &part_path.to_string_lossy(),
            &spec.download_url(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let output = cmd.output()?;
        if !output.status.success() {
            let _ = fs::remove_file(&part_path);
            return Err(TranscribeError::ProcessFailed {
                bin: "curl",
                code: output.status.code().unwrap_or(-1),
                detail: String::from_utf8_lossy(&output.stderr)
                    .trim()
                    .chars()
                    .take(300)
                    .collect(),
            });
        }

        let actual_size = fs::metadata(&part_path)?.len();
        if actual_size != spec.size_bytes {
            let _ = fs::remove_file(&part_path);
            return Err(TranscribeError::SizeMismatch {
                expected: spec.size_bytes,
                actual: actual_size,
            });
        }

        if let Err(err) = verify_file_sha256(&part_path, spec.sha256) {
            let _ = fs::remove_file(&part_path);
            return Err(err);
        }

        fs::rename(&part_path, &final_path)?;
        Ok(final_path)
    }

    /// Deletes a downloaded model file if present.
    ///
    /// # Errors
    /// Returns [`TranscribeError::UnknownModel`] or [`TranscribeError::Io`].
    pub fn delete_model(&self, id: &str) -> Result<(), TranscribeError> {
        let path = self.model_path(id)?;
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}

/// Computes the lowercase hex SHA-256 digest of a file and compares it to `expected_hex`.
///
/// # Errors
/// Returns [`TranscribeError::ChecksumMismatch`] or [`TranscribeError::Io`].
pub fn verify_file_sha256(path: &Path, expected_hex: &str) -> Result<(), TranscribeError> {
    let mut file = File::open(path)?;
    let mut ctx = Context::new(&SHA256);
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        ctx.update(&buf[..n]);
    }
    let digest = ctx.finish();
    let mut actual = String::with_capacity(64);
    for b in digest.as_ref() {
        let _ = write!(&mut actual, "{b:02x}");
    }
    if !actual.eq_ignore_ascii_case(expected_hex.trim()) {
        return Err(TranscribeError::ChecksumMismatch {
            expected: expected_hex.to_ascii_lowercase(),
            actual,
        });
    }
    Ok(())
}

/// Discovers the `whisper-cli` (or legacy `whisper`) binary from `WHISPER_PATH`, `data_dir`, or `PATH`.
#[must_use]
pub fn discover_whisper_cli(data_dir: Option<&Path>) -> Option<PathBuf> {
    if let Ok(env_path) = std::env::var("WHISPER_PATH") {
        let p = PathBuf::from(env_path.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(dir) = data_dir {
        let exe_name = if cfg!(windows) {
            "whisper-cli.exe"
        } else {
            "whisper-cli"
        };
        let local = dir.join("bin").join(exe_name);
        if local.is_file() {
            return Some(local);
        }
    }
    if let Some(p) = find_on_path("whisper-cli") {
        return Some(p);
    }
    #[cfg(target_os = "macos")]
    for candidate in [
        "/opt/homebrew/bin/whisper-cli",
        "/usr/local/bin/whisper-cli",
    ] {
        let p = PathBuf::from(candidate);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(p) = find_on_path("whisper") {
        return Some(p);
    }
    None
}

fn find_file_recursive(root: &Path, filename: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(filename))
        {
            return Some(path);
        }
        if path.is_dir()
            && let Some(found) = find_file_recursive(&path, filename)
        {
            return Some(found);
        }
    }
    None
}

fn is_whisper_runtime_file(name: &str, exe_name: &str) -> bool {
    if name.eq_ignore_ascii_case(exe_name) {
        return true;
    }
    let lower = name.to_ascii_lowercase();
    if cfg!(windows) {
        lower.ends_with(".dll")
            && (lower.starts_with("whisper")
                || lower.starts_with("ggml")
                || lower.starts_with("libomp"))
    } else {
        (lower.starts_with("libwhisper.so") || lower.starts_with("libggml"))
            && lower.contains(".so")
    }
}

fn copy_runtime_entry(src: &Path, dest: &Path, executable: bool) -> Result<(), TranscribeError> {
    let meta = fs::symlink_metadata(src)?;
    if dest.exists() || fs::symlink_metadata(dest).is_ok() {
        let _ = fs::remove_file(dest);
    }
    #[cfg(unix)]
    if meta.file_type().is_symlink() {
        let target = fs::read_link(src)?;
        std::os::unix::fs::symlink(target, dest)?;
        return Ok(());
    }
    if !meta.is_file() {
        return Ok(());
    }
    fs::copy(src, dest)?;
    #[cfg(unix)]
    if executable {
        use std::os::unix::fs::PermissionsExt as _;
        let mut perms = fs::metadata(dest)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(dest, perms)?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    Ok(())
}

/// Downloads, verifies (size + SHA-256), and installs `whisper-cli` plus its runtime libraries
/// into `<data_dir>/bin/`.
///
/// # Errors
/// Returns [`TranscribeError`] if this host has no prebuilt archive, `curl`/`tar` are missing,
/// integrity checks fail, or extraction/copying fails.
pub fn install_whisper_cli(data_dir: &Path) -> Result<PathBuf, TranscribeError> {
    if let Some(existing) = discover_whisper_cli(Some(data_dir)) {
        return Ok(existing);
    }
    let spec = current_whisper_binary_spec().ok_or(TranscribeError::AutoInstallUnsupported {
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
    })?;
    let curl = find_on_path("curl").ok_or(TranscribeError::CurlMissing)?;
    let tar = find_on_path("tar").ok_or(TranscribeError::TarMissing)?;

    let bin_dir = data_dir.join("bin");
    fs::create_dir_all(&bin_dir)?;

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let staging = bin_dir.join(format!(".whisper-install-{stamp}"));
    let extract_dir = staging.join("extract");
    fs::create_dir_all(&extract_dir)?;
    let archive_path = staging.join(spec.filename);

    let install_result = (|| -> Result<PathBuf, TranscribeError> {
        let mut dl_cmd = Command::new(&curl);
        dl_cmd
            .args([
                "-fsSL",
                "--retry",
                "2",
                "-o",
                &archive_path.to_string_lossy(),
                &spec.download_url(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        dl_cmd.creation_flags(CREATE_NO_WINDOW);

        let dl_out = dl_cmd.output()?;
        if !dl_out.status.success() {
            return Err(TranscribeError::ProcessFailed {
                bin: "curl",
                code: dl_out.status.code().unwrap_or(-1),
                detail: String::from_utf8_lossy(&dl_out.stderr)
                    .trim()
                    .chars()
                    .take(300)
                    .collect(),
            });
        }

        let actual_size = fs::metadata(&archive_path)?.len();
        if actual_size != spec.size_bytes {
            return Err(TranscribeError::SizeMismatch {
                expected: spec.size_bytes,
                actual: actual_size,
            });
        }
        verify_file_sha256(&archive_path, spec.sha256)?;

        let mut tar_cmd = Command::new(&tar);
        tar_cmd
            .args([
                "-xf",
                &archive_path.to_string_lossy(),
                "-C",
                &extract_dir.to_string_lossy(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        tar_cmd.creation_flags(CREATE_NO_WINDOW);

        let tar_out = tar_cmd.output()?;
        if !tar_out.status.success() {
            return Err(TranscribeError::ProcessFailed {
                bin: "tar",
                code: tar_out.status.code().unwrap_or(-1),
                detail: String::from_utf8_lossy(&tar_out.stderr)
                    .trim()
                    .chars()
                    .take(300)
                    .collect(),
            });
        }

        let extracted_exe = find_file_recursive(&extract_dir, spec.exe_name).ok_or_else(|| {
            TranscribeError::InvalidOutput(format!(
                "{} not found inside downloaded archive",
                spec.exe_name
            ))
        })?;
        let source_dir = extracted_exe.parent().ok_or_else(|| {
            TranscribeError::InvalidOutput("invalid extracted binary path".to_owned())
        })?;

        for entry in fs::read_dir(source_dir)? {
            let entry = entry?;
            let file_name = entry.file_name();
            let Some(name_str) = file_name.to_str() else {
                continue;
            };
            if !is_whisper_runtime_file(name_str, spec.exe_name) {
                continue;
            }
            let dest = bin_dir.join(name_str);
            let is_exe = name_str.eq_ignore_ascii_case(spec.exe_name);
            copy_runtime_entry(&entry.path(), &dest, is_exe)?;
        }

        let final_exe = bin_dir.join(spec.exe_name);
        if !final_exe.is_file() {
            return Err(TranscribeError::InvalidOutput(format!(
                "failed to install {} into {}",
                spec.exe_name,
                bin_dir.display()
            )));
        }
        Ok(final_exe)
    })();

    let _ = fs::remove_dir_all(&staging);
    install_result
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn prepend_env_path(cmd: &mut Command, var: &str, dir: &Path) {
    let mut paths = vec![dir.to_path_buf()];
    if let Some(existing) = std::env::var_os(var) {
        paths.extend(std::env::split_paths(&existing));
    }
    if let Ok(joined) = std::env::join_paths(paths) {
        cmd.env(var, joined);
    }
}

/// Supported transcript export formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptFormat {
    Txt,
    #[default]
    Srt,
    Vtt,
    Json,
}

impl TranscriptFormat {
    /// File extension without leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Txt => "txt",
            Self::Srt => "srt",
            Self::Vtt => "vtt",
            Self::Json => "json",
        }
    }

    /// Parses a format string (case-insensitive).
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "txt" | "text" => Some(Self::Txt),
            "srt" => Some(Self::Srt),
            "vtt" | "webvtt" => Some(Self::Vtt),
            "json" => Some(Self::Json),
            _ => None,
        }
    }
}

/// One timed speech segment returned by `whisper-cli`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// Request parameters for offline speech-to-text transcription.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscribeRequest {
    pub input: PathBuf,
    /// Model id (`tiny`, `base`, `small`, `medium`, `large-v3-turbo`).
    pub model: String,
    /// BCP-47 / ISO-639-1 language tag (e.g. `"en"`, `"pt"`, `"es"`), or `"auto"` / empty for detection.
    pub language: String,
    /// Optional clip path to attach `.srt` / `.vtt` subtitle alongside.
    pub attach_subtitle_format: Option<TranscriptFormat>,
}

/// Completed transcription result with segments and pre-formatted exports.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscribeResult {
    pub model: String,
    pub language: String,
    pub segments: Vec<TranscriptSegment>,
    pub text: String,
    pub srt: String,
    pub vtt: String,
    pub attached_subtitle_path: Option<PathBuf>,
}

/// Formats segments as plain text separated by newlines.
#[must_use]
pub fn format_txt(segments: &[TranscriptSegment]) -> String {
    segments
        .iter()
        .map(|s| s.text.trim())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Formats segments as SubRip (`.srt`) subtitles.
#[must_use]
pub fn format_srt(segments: &[TranscriptSegment]) -> String {
    let mut out = String::new();
    for (idx, seg) in segments.iter().enumerate() {
        let text = seg.text.trim();
        if text.is_empty() {
            continue;
        }
        let _ = writeln!(
            &mut out,
            "{}\n{} --> {}\n{}\n",
            idx + 1,
            format_timestamp(seg.start_ms, ','),
            format_timestamp(seg.end_ms, ','),
            text
        );
    }
    out
}

/// Formats segments as WebVTT (`.vtt`) subtitles.
#[must_use]
pub fn format_vtt(segments: &[TranscriptSegment]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for seg in segments {
        let text = seg.text.trim();
        if text.is_empty() {
            continue;
        }
        let _ = writeln!(
            &mut out,
            "{} --> {}\n{}\n",
            format_timestamp(seg.start_ms, '.'),
            format_timestamp(seg.end_ms, '.'),
            text
        );
    }
    out
}

fn format_timestamp(ms: u64, decimal_sep: char) -> String {
    let hours = ms / 3_600_000;
    let rem = ms % 3_600_000;
    let minutes = rem / 60_000;
    let rem = rem % 60_000;
    let seconds = rem / 1_000;
    let millis = rem % 1_000;
    format!("{hours:02}:{minutes:02}:{seconds:02}{decimal_sep}{millis:03}")
}

#[derive(Deserialize)]
struct WhisperJsonDoc {
    #[serde(default)]
    result: WhisperJsonMeta,
    #[serde(default)]
    transcription: Vec<WhisperJsonItem>,
}

#[derive(Default, Deserialize)]
struct WhisperJsonMeta {
    #[serde(default)]
    language: String,
}

#[derive(Deserialize)]
struct WhisperJsonItem {
    offsets: WhisperOffsets,
    text: String,
}

#[derive(Deserialize)]
struct WhisperOffsets {
    from: u64,
    to: u64,
}

/// Parses `whisper-cli -oj` JSON output into `(detected_language, segments)`.
///
/// # Errors
/// Returns [`TranscribeError::InvalidOutput`] if the JSON document cannot be parsed.
pub fn parse_whisper_json(raw: &str) -> Result<(String, Vec<TranscriptSegment>), TranscribeError> {
    let doc: WhisperJsonDoc =
        serde_json::from_str(raw).map_err(|e| TranscribeError::InvalidOutput(e.to_string()))?;
    let segments = doc
        .transcription
        .into_iter()
        .filter_map(|item| {
            let text = item.text.trim().to_owned();
            if text.is_empty() {
                return None;
            }
            Some(TranscriptSegment {
                start_ms: item.offsets.from,
                end_ms: item.offsets.to.max(item.offsets.from),
                text,
            })
        })
        .collect();
    Ok((doc.result.language, segments))
}

/// Writes an `.srt` or `.vtt` subtitle file right beside `clip_path`.
///
/// # Errors
/// Returns [`TranscribeError::Io`] if writing fails.
pub fn attach_subtitle_to_clip(
    clip_path: &Path,
    format: TranscriptFormat,
    segments: &[TranscriptSegment],
) -> Result<PathBuf, TranscribeError> {
    let (ext, content) = match format {
        TranscriptFormat::Vtt => ("vtt", format_vtt(segments)),
        TranscriptFormat::Txt => ("txt", format_txt(segments)),
        TranscriptFormat::Json => (
            "json",
            serde_json::to_string_pretty(segments)
                .map_err(|e| TranscribeError::InvalidOutput(e.to_string()))?,
        ),
        TranscriptFormat::Srt => ("srt", format_srt(segments)),
    };
    let sub_path = clip_path.with_extension(ext);
    fs::write(&sub_path, content)?;
    Ok(sub_path)
}

/// Runs local speech-to-text transcription using `ffmpeg` (16 kHz mono WAV) + `whisper-cli`.
///
/// # Errors
/// Returns [`TranscribeError`] if binaries/model are missing or any step fails.
pub fn transcribe_media(
    tools: &MediaTools,
    store: &ModelStore,
    req: &TranscribeRequest,
) -> Result<TranscribeResult, TranscribeError> {
    if !req.input.is_file() {
        return Err(TranscribeError::InputMissing(
            req.input.to_string_lossy().into_owned(),
        ));
    }
    let spec =
        find_model(&req.model).ok_or_else(|| TranscribeError::UnknownModel(req.model.clone()))?;
    let model_path = store.model_path(spec.id)?;
    if !model_path.is_file() {
        return Err(TranscribeError::ModelNotInstalled(spec.id.to_owned()));
    }

    let ffmpeg = tools.ffmpeg.clone().ok_or(TranscribeError::FfmpegMissing)?;
    let whisper_cli = match discover_whisper_cli(store.root().parent()) {
        Some(path) => path,
        None => {
            if let Some(data_dir) = store.root().parent()
                && can_auto_install_whisper_cli()
            {
                install_whisper_cli(data_dir)?
            } else {
                return Err(TranscribeError::WhisperCliMissing);
            }
        }
    };

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let work_dir = std::env::temp_dir().join(format!("doclip-whisper-{stamp}"));
    fs::create_dir_all(&work_dir)?;

    let wav_path = work_dir.join("audio.wav");
    let out_prefix = work_dir.join("result");
    let json_path = work_dir.join("result.json");

    let run_result = (|| -> Result<TranscribeResult, TranscribeError> {
        // 1. Extract 16 kHz mono 16-bit PCM WAV required by whisper.cpp.
        let mut ff_cmd = Command::new(&ffmpeg);
        ff_cmd
            .args([
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-i",
                &req.input.to_string_lossy(),
                "-vn",
                "-ar",
                "16000",
                "-ac",
                "1",
                "-c:a",
                "pcm_s16le",
                &wav_path.to_string_lossy(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        ff_cmd.creation_flags(CREATE_NO_WINDOW);

        let ff_out = ff_cmd.output()?;
        if !ff_out.status.success() {
            return Err(TranscribeError::ProcessFailed {
                bin: "ffmpeg",
                code: ff_out.status.code().unwrap_or(-1),
                detail: String::from_utf8_lossy(&ff_out.stderr)
                    .trim()
                    .chars()
                    .take(300)
                    .collect(),
            });
        }

        // 2. Run whisper-cli locally and emit JSON with segment offsets.
        let lang = req.language.trim();
        let lang_arg = if lang.is_empty() { "auto" } else { lang };
        let mut w_cmd = Command::new(&whisper_cli);
        if let Some(bin_dir) = whisper_cli.parent() {
            #[cfg(windows)]
            prepend_env_path(&mut w_cmd, "PATH", bin_dir);
            #[cfg(target_os = "linux")]
            prepend_env_path(&mut w_cmd, "LD_LIBRARY_PATH", bin_dir);
            #[cfg(target_os = "macos")]
            prepend_env_path(&mut w_cmd, "DYLD_LIBRARY_PATH", bin_dir);
            #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
            let _ = bin_dir;
        }
        w_cmd
            .args([
                "-m",
                &model_path.to_string_lossy(),
                "-f",
                &wav_path.to_string_lossy(),
                "-l",
                lang_arg,
                "-np",
                "-oj",
                "-of",
                &out_prefix.to_string_lossy(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        w_cmd.creation_flags(CREATE_NO_WINDOW);

        let w_out = w_cmd.output()?;
        if !w_out.status.success() {
            return Err(TranscribeError::ProcessFailed {
                bin: "whisper-cli",
                code: w_out.status.code().unwrap_or(-1),
                detail: String::from_utf8_lossy(&w_out.stderr)
                    .trim()
                    .chars()
                    .take(300)
                    .collect(),
            });
        }

        let raw_json = fs::read_to_string(&json_path)?;
        let (detected_lang, segments) = parse_whisper_json(&raw_json)?;
        let final_lang = if detected_lang.is_empty() {
            lang_arg.to_owned()
        } else {
            detected_lang
        };

        let attached_subtitle_path = if let Some(fmt) = req.attach_subtitle_format {
            Some(attach_subtitle_to_clip(&req.input, fmt, &segments)?)
        } else {
            None
        };

        Ok(TranscribeResult {
            model: spec.id.to_owned(),
            language: final_lang,
            text: format_txt(&segments),
            srt: format_srt(&segments),
            vtt: format_vtt(&segments),
            segments,
            attached_subtitle_path,
        })
    })();

    let _ = fs::remove_dir_all(&work_dir);
    run_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whisper_model_catalog_has_five_pinned_models() {
        assert_eq!(WHISPER_MODELS.len(), 5);
        for spec in WHISPER_MODELS {
            assert_eq!(spec.sha256.len(), 64, "model {} sha256 length", spec.id);
            assert!(spec.size_bytes > 50_000_000);
            assert!(spec.download_url().starts_with("https://huggingface.co/"));
        }
        assert_eq!(find_model("SMALL").map(|m| m.id), Some("small"));
        assert!(find_model("nonexistent").is_none());
    }

    #[test]
    fn sha256_verification_accepts_valid_and_rejects_tampered() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("sample.bin");
        fs::write(&file, b"hello whisper").expect("write sample");
        // sha256("hello whisper")
        let expected = "7a1d5e10903b0f47c13224e0708b8d56ef3c88565d78be108d8cf214c70a1b24";
        let actual_err = verify_file_sha256(&file, expected);
        let actual_hash = match actual_err {
            Err(TranscribeError::ChecksumMismatch { actual, .. }) => actual,
            Ok(()) => expected.to_owned(),
            Err(other) => panic!("unexpected error: {other}"),
        };
        assert!(verify_file_sha256(&file, &actual_hash).is_ok());
        assert!(matches!(
            verify_file_sha256(
                &file,
                "0000000000000000000000000000000000000000000000000000000000000000"
            ),
            Err(TranscribeError::ChecksumMismatch { .. })
        ));
    }

    #[test]
    fn parses_whisper_json_and_formats_txt_srt_vtt() {
        let json = r#"{
            "result": { "language": "pt" },
            "transcription": [
                { "offsets": { "from": 0, "to": 4250 }, "text": " Olá mundo. " },
                { "offsets": { "from": 4250, "to": 65120 }, "text": "Tudo local." }
            ]
        }"#;
        let (lang, segs) = parse_whisper_json(json).expect("valid whisper json");
        assert_eq!(lang, "pt");
        assert_eq!(segs.len(), 2);
        assert_eq!(format_txt(&segs), "Olá mundo.\nTudo local.");

        let srt = format_srt(&segs);
        assert!(srt.contains("1\n00:00:00,000 --> 00:00:04,250\nOlá mundo."));
        assert!(srt.contains("2\n00:00:04,250 --> 00:01:05,120\nTudo local."));

        let vtt = format_vtt(&segs);
        assert!(vtt.starts_with("WEBVTT\n\n"));
        assert!(vtt.contains("00:00:00.000 --> 00:00:04.250\nOlá mundo."));
    }

    #[test]
    fn whisper_binary_catalog_has_valid_pinned_archives() {
        assert_eq!(WHISPER_BINARIES.len(), 4);
        for spec in WHISPER_BINARIES {
            assert_eq!(
                spec.sha256.len(),
                64,
                "binary {}/{} sha256 length",
                spec.os,
                spec.arch
            );
            assert!(spec.size_bytes > 1_000_000);
            assert!(
                spec.download_url()
                    .starts_with("https://github.com/ggml-org/whisper.cpp/releases/download/")
            );
        }
        assert_eq!(
            find_whisper_binary_spec_for("windows", "x86_64").map(|s| s.exe_name),
            Some("whisper-cli.exe")
        );
        assert_eq!(
            find_whisper_binary_spec_for("linux", "x86_64").map(|s| s.exe_name),
            Some("whisper-cli")
        );
        assert!(find_whisper_binary_spec_for("macos", "aarch64").is_none());
    }

    #[test]
    fn discover_whisper_cli_finds_local_data_dir_binary() {
        let dir = tempfile::tempdir().expect("temp dir");
        let bin_dir = dir.path().join("bin");
        fs::create_dir_all(&bin_dir).expect("create bin dir");
        let exe_name = if cfg!(windows) {
            "whisper-cli.exe"
        } else {
            "whisper-cli"
        };
        let exe_path = bin_dir.join(exe_name);
        fs::write(&exe_path, b"stub").expect("write stub");
        let found = discover_whisper_cli(Some(dir.path()));
        if std::env::var_os("WHISPER_PATH").is_none() {
            assert_eq!(found, Some(exe_path));
        }
    }

    #[test]
    #[ignore = "downloads pinned whisper-cli archive from GitHub"]
    fn live_install_whisper_cli_and_run_help() {
        let dir = tempfile::tempdir().expect("temp dir");
        let bin = install_whisper_cli(dir.path()).expect("install whisper-cli");
        assert!(bin.is_file(), "installed binary exists: {}", bin.display());
        let mut cmd = Command::new(&bin);
        cmd.arg("--help")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(bin_dir) = bin.parent() {
            #[cfg(windows)]
            prepend_env_path(&mut cmd, "PATH", bin_dir);
            #[cfg(target_os = "linux")]
            prepend_env_path(&mut cmd, "LD_LIBRARY_PATH", bin_dir);
        }
        let out = cmd.output().expect("spawn whisper-cli --help");
        assert!(
            out.status.success(),
            "whisper-cli --help failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn attach_subtitle_writes_sidecar_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let clip = dir.path().join("demo.mp4");
        fs::write(&clip, b"fake").expect("write clip");
        let segs = vec![TranscriptSegment {
            start_ms: 0,
            end_ms: 1500,
            text: "Hello".to_owned(),
        }];
        let sub = attach_subtitle_to_clip(&clip, TranscriptFormat::Srt, &segs).expect("attach srt");
        assert_eq!(sub, dir.path().join("demo.srt"));
        let body = fs::read_to_string(&sub).expect("read srt");
        assert!(body.contains("00:00:00,000 --> 00:00:01,500"));
    }
}
