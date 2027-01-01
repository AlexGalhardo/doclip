//! Error reporting that turns runtime failures into structured, sanitized GitHub issues.
//!
//! Nothing leaves the machine unless there is a way to authenticate: a token saved in Settings, or
//! a `gh` CLI logged in as the repository owner. Everyone else gets a pre-filled "new issue" URL.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::domain::GITHUB_REPO;
use crate::media::{MediaTools, find_on_path, system_tool};

pub const ISSUE_LABEL: &str = "auto-report";
const MAX_SENDS_PER_DAY: usize = 5;
const DAY_SECS: u64 = 86_400;
const MAX_MESSAGE_CHARS: usize = 4_000;
const MAX_CONTEXT_CHARS: usize = 200;
/// GitHub answers `414 URI Too Long` above roughly 8 KB.
const MAX_URL_CHARS: usize = 7_000;
const MAX_RECENT: usize = 10;
const MAX_TOKEN_CHARS: usize = 255;
const TOKEN_FILE: &str = "telemetry_token";
const STATE_FILE: &str = "telemetry_state.json";
/// Also written by `CrashReport.java` on Android.
const PENDING_CRASH_FILE: &str = "telemetry_pending_crash.json";
const WORKER_THREAD: &str = "doclip-telemetry";

/// Files whose names are titles chosen by the user.
const NAME_EXTENSIONS: [&str; 23] = [
    ".mp4", ".mp3", ".m4a", ".webm", ".mkv", ".mov", ".avi", ".m4v", ".wav", ".ogg", ".flac",
    ".jpg", ".jpeg", ".png", ".part", ".ytdl", ".webp", ".gif", ".srt", ".vtt", ".aac", ".opus",
    ".ts",
];
const DATA_EXTENSIONS: [&str; 9] = [
    ".json", ".txt", ".img", ".temp", ".tmp", ".sqlite", ".db", ".log", ".zip",
];
/// Source files keep their path (minus the user folder): a stack trace is useless without it.
const SOURCE_EXTENSIONS: [&str; 6] = [".rs", ".java", ".kt", ".py", ".js", ".tsx"];
/// Tool binaries keep their name.
const BINARY_EXTENSIONS: [&str; 3] = [".exe", ".dll", ".so"];
const UNIX_ROOTS: [&str; 12] = [
    "home/", "users/", "data/", "storage/", "sdcard/", "mnt/", "tmp/", "var/", "private/",
    "volumes/", "root/", "media/",
];
const RELATIVE_ROOTS: [&str; 10] = [
    "exports/",
    "exports\\",
    "uploads/",
    "uploads\\",
    "thumbnails/",
    "thumbnails\\",
    "vaults/",
    "vaults\\",
    "./",
    ".\\",
];
const TOKEN_PREFIXES: [&str; 6] = ["github_pat_", "ghp_", "gho_", "ghu_", "ghs_", "ghr_"];
const SECRET_HEADERS: [&str; 9] = [
    "authorization:",
    "authorization\":",
    "authorization':",
    "cookie:",
    "cookie\":",
    "cookie':",
    "x-api-key:",
    "token\":",
    "password\":",
];
const SECRET_KEYS: [&str; 8] = [
    "token=",
    "password=",
    "secret=",
    "key=",
    "sig=",
    "signature=",
    "sid=",
    "auth=",
];
const EXTRACTOR_TAGS: [&str; 6] = [
    "[youtube",
    "[twitter",
    "[reddit",
    "[instagram",
    "[tiktok",
    "[generic",
];

/// Failures caused by input, account state or the network. They are not bugs.
const EXPECTED_ERRORS: &[&str] = &[
    "já existe",
    "áudio não podem ser cortados",
    "passa da duração do vídeo",
    "moov atom not found",
    "already exists",
    "already been saved",
    "já é um arquivo de áudio",
    "excede o limite",
    "exceeds the maximum",
    "exceeds maximum",
    "private video",
    "video unavailable",
    "was removed, is private",
    "foi removido, é privado",
    "fue eliminada, es privada",
    "blocked in your country",
    "bloqueado no seu país",
    "bloqueado en tu país",
    "needs an account",
    "exige uma conta",
    "requiere una cuenta",
    "could not reach the site",
    "não foi possível alcançar o site",
    "no se pudo conectar con el sitio",
    "does not contain a video",
    "não contém um vídeo",
    "no contiene un video",
    "specific reddit post",
    "post específico do reddit",
    "publicación específica de reddit",
    "live event will begin",
    "premieres in",
    "has not yet started",
    "not started yet",
    "not currently live",
    "sign in",
    "login required",
    "requires authentication",
    "dpapi",
    "cookie database",
    "banco de cookies",
    "base de cookies",
    "netscape format cookies",
    "url inválida",
    "invalid url",
    "unsupported url",
    "o link deve começar",
    "informe o link",
    "unsupported media extension",
    "asset name",
    "4 e 128",
    "informe um",
    "tempo inválido",
    "tempo inicial",
    "tempo final",
    "tempo fora",
    "pelo menos",
    "até 1 minuto",
    "mais de 1 minuto",
    "não existe: este vídeo",
    "no space left",
    "not enough space",
    "disk is full",
    "the file is in use",
    "os error 112",
    "cancelad",
    "arquivo não encontrado:",
    "origem não encontrado",
    "file does not exist",
    "yt-dlp / youtube-dl não encontrado",
    "getaddrinfo",
    "name resolution",
    "network is unreachable",
    "failed to resolve",
    "unable to resolve host",
    "failed to connect",
    "connection refused",
    "address already in use",
    "os error 10048",
    "timed out",
    "http error 404",
    "unable to reach github",
    "update check is disabled",
    "verifique a conexão",
    "failed to fetch",
    "networkerror",
    "aborterror",
    "notallowederror",
    "resizeobserver",
    "play() request",
    "download_cancelled",
    "download cancelled",
    "download cancelado",
    "descarga cancelada",
    "drm-protected",
    "proteção drm",
    "protección drm",
    "widevine",
    "playready",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReportTarget {
    Desktop,
    Web,
    Android,
}

impl ReportTarget {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Web => "web",
            Self::Android => "android",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorReport {
    pub target: ReportTarget,
    /// Feature that failed (`download`, `edit`, `split`, `upload`, `playback`, `panic`, ...).
    pub area: String,
    pub message: String,
    #[serde(default)]
    pub context: BTreeMap<String, String>,
    pub app_version: String,
    pub os: String,
}

/// What happened to a report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportOutcome {
    Created(String),
    Commented(String),
    /// Expected user error, duplicate within a day, or daily limit reached.
    Skipped,
    /// No credentials: open this URL to file the issue by hand.
    Manual(String),
    Failed(String),
}

impl ErrorReport {
    #[must_use]
    pub fn new(target: ReportTarget, area: &str, message: &str) -> Self {
        Self {
            target,
            area: area.to_string(),
            message: message.to_string(),
            context: BTreeMap::new(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        }
    }

    #[must_use]
    pub fn with(mut self, key: &str, value: impl Into<String>) -> Self {
        self.context.insert(key.to_string(), value.into());
        self
    }

    /// Removes a title, file name or other private value the caller knows is in the text.
    #[must_use]
    pub fn redacting(mut self, private: &str) -> Self {
        let private = private.trim();
        if private.len() >= 4 {
            self.message = replace_matches(&self.message, private, "<redacted>", |_, _| true);
            for value in self.context.values_mut() {
                *value = replace_matches(value, private, "<redacted>", |_, _| true);
            }
        }
        self
    }

    /// Adds the yt-dlp and FFmpeg versions. Runs both tools, so call it off the UI thread.
    #[must_use]
    pub fn with_tools(self, tools: &MediaTools) -> Self {
        let yt_dlp = tool_version(tools.yt_dlp.as_deref(), "--version");
        let ffmpeg = tool_version(tools.ffmpeg.as_deref(), "-version");
        self.with("yt-dlp", yt_dlp).with("ffmpeg", ffmpeg)
    }

    #[must_use]
    pub fn is_reportable(&self) -> bool {
        let lower = self.message.to_lowercase();
        // Persistent 403s and missing/broken FFmpeg must always be reportable so users can file an issue.
        if [
            "http 403",
            "http error 403",
            "403 forbidden",
            "ffmpeg not found",
            "ffmpeg não encontrado",
            "ffmpeg is required",
            "ffmpeg failed to start",
        ]
        .iter()
        .any(|needle| lower.contains(needle))
        {
            return true;
        }
        !lower.trim().is_empty() && !EXPECTED_ERRORS.iter().any(|known| lower.contains(known))
    }

    /// Stable id of "the same bug": target, area, error line and top stack frame, numbers masked.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        let clean = sanitize(&self.message);
        let seed = format!(
            "{}|{}|{}|{}",
            self.target.as_str(),
            self.area,
            mask_variables(key_line(&clean)),
            mask_variables(first_frame(&clean)),
        );
        ring::digest::digest(&ring::digest::SHA256, seed.as_bytes())
            .as_ref()
            .iter()
            .take(8)
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    #[must_use]
    pub fn title(&self) -> String {
        let clean = sanitize(&self.message);
        let summary: String = key_line(&clean).chars().take(90).collect();
        format!("[auto][{}][{}] {summary}", self.target.as_str(), self.area)
    }

    #[must_use]
    pub fn body(&self, occurred_at: &str) -> String {
        self.body_with(occurred_at, MAX_MESSAGE_CHARS)
    }

    fn body_with(&self, occurred_at: &str, message_chars: usize) -> String {
        let fingerprint = self.fingerprint();
        // A fence inside the message would end the code block and let `@names` notify people.
        let message: String = sanitize(&self.message)
            .replace("```", "'''")
            .chars()
            .take(message_chars)
            .collect();
        let mut rows = format!(
            "| App version | `{}` |\n| Target | `{}` |\n| OS | `{}` |\n| Area | `{}` |\n| First seen | {occurred_at} |\n",
            table_cell(&self.app_version),
            self.target.as_str(),
            table_cell(&self.os),
            table_cell(&self.area)
        );
        for (key, value) in &self.context {
            rows.push_str(&format!(
                "| {} | `{}` |\n",
                table_cell(key),
                table_cell(value)
            ));
        }
        format!(
            "<!-- doclip-fp:{fingerprint} -->\n## Error\n\n```text\n{message}\n```\n\n## Environment\n\n| Field | Value |\n| :--- | :--- |\n{rows}\n## Where to look\n\n{}\n\n## Task for the agent fixing this\n\n1. Reproduce using the area and context above.\n2. Fix the root cause in `shared/` when the logic is shared, keeping desktop, web and Android in parity.\n3. Add a regression test and reference this issue in the commit.\n\n_Fingerprint `{fingerprint}`. Filed automatically by DoClip; paths, URLs, file names and credentials are redacted._\n",
            source_hints(&self.area, self.target)
        )
    }

    /// Pre-filled `issues/new` page for users without credentials.
    #[must_use]
    pub fn manual_issue_url(&self, occurred_at: &str) -> String {
        let url = |message_chars| {
            format!(
                "https://github.com/{GITHUB_REPO}/issues/new?labels={ISSUE_LABEL}&title={}&body={}",
                percent_encode(&self.title()),
                percent_encode(&self.body_with(occurred_at, message_chars))
            )
        };
        [2_000, 600]
            .into_iter()
            .map(&url)
            .find(|candidate| candidate.len() <= MAX_URL_CHARS)
            .unwrap_or_else(|| url(0))
    }

    fn issue_payload(&self, occurred_at: &str) -> Value {
        json!({
            "title": self.title(),
            "body": self.body(occurred_at),
            "labels": [ISSUE_LABEL, "bug", format!("target:{}", self.target.as_str())],
        })
    }
}

fn table_cell(value: &str) -> String {
    sanitize(value)
        .replace('\n', " ")
        .replace('`', "'")
        .chars()
        .take(MAX_CONTEXT_CHARS)
        .collect::<String>()
        .replace('|', "\\|")
}

fn source_hints(area: &str, target: ReportTarget) -> String {
    let shared = match area {
        "download" | "probe" | "edit" | "split" | "upload" | "compress" | "mp3" => {
            "`shared/media.rs`"
        }
        "playback" => "`desktop/src/services/audio_player.rs`, `video_player.rs`",
        "database" => "`shared/store.rs`",
        _ => "`shared/`",
    };
    let local = match target {
        ReportTarget::Desktop => "`desktop/src/services/backend.rs`, `desktop/src/ui/`",
        ReportTarget::Web => "`web/src/http/handlers/api.rs`, `web/resources/js/`",
        ReportTarget::Android => {
            "`mobile/src/mobile.rs`, `mobile/android/java/com/alexgalhardo/doclip/`"
        }
    };
    format!("- {shared}\n- {local}")
}

fn is_stack_frame(line: &str) -> bool {
    line.trim_start().starts_with("at ")
}

/// The line that names the failure: the last one mentioning an error, else the first.
fn key_line(message: &str) -> &str {
    let headline = |line: &&str| !is_stack_frame(line) && !line.trim().is_empty();
    message
        .lines()
        .rev()
        .filter(headline)
        .find(|line| {
            let lower = line.to_ascii_lowercase();
            lower.contains("error") || lower.contains("panic") || lower.contains("exception")
        })
        .or_else(|| message.lines().find(headline))
        .unwrap_or("unknown error")
        .trim()
}

fn first_frame(message: &str) -> &str {
    message
        .lines()
        .find(|line| is_stack_frame(line))
        .map_or("", str::trim)
}

/// Masks numbers and addresses, so "fragment 7" and "fragment 12" are the same bug.
fn mask_variables(line: &str) -> String {
    let lower = line.to_lowercase();
    let mut out = String::with_capacity(lower.len());
    for piece in lower.split_inclusive(|c: char| !c.is_ascii_alphanumeric()) {
        let word = piece.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
        let hex = word.strip_prefix("0x").unwrap_or(word);
        let address = hex.len() >= 6
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
            && hex.bytes().any(|b| b.is_ascii_digit());
        if address {
            out.push('#');
        } else {
            for c in word.chars() {
                if !c.is_ascii_digit() {
                    out.push(c);
                } else if !out.ends_with('#') {
                    out.push('#');
                }
            }
        }
        out.push_str(&piece[word.len()..]);
    }
    out
}

/// Removes credentials, user and machine names, file paths, URLs beyond the host, video ids,
/// e-mails, IP addresses and media file names.
#[must_use]
pub fn sanitize(text: &str) -> String {
    let names: Vec<String> = ["USERNAME", "USER", "COMPUTERNAME"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .filter(|name| name.len() >= 3)
        .collect();
    text.lines()
        .map(|line| {
            // Netscape cookie jar rows are tab separated and carry session values.
            if line.matches('\t').count() >= 5 {
                return "<cookie line>".to_string();
            }
            let line = redact_headers(line);
            let line = redact_paths(&line);
            let line = redact_home_dirs(&line);
            let line = redact_media_names(&line);
            let line = redact_video_ids(&line);
            let line = redact_words(&line);
            names.iter().fold(line, |line, name| {
                replace_matches(&line, name, "<user>", is_whole_word)
            })
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// ASCII case-insensitive replacement of the matches `accept` approves.
fn replace_matches(
    text: &str,
    needle: &str,
    with: &str,
    accept: impl Fn(&str, std::ops::Range<usize>) -> bool,
) -> String {
    if needle.is_empty() {
        return text.to_string();
    }
    let lower = text.to_ascii_lowercase();
    let needle = needle.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (at, found) in lower.match_indices(&needle) {
        let end = at + found.len();
        if at >= copied && accept(text, at..end) {
            out.push_str(&text[copied..at]);
            out.push_str(with);
            copied = end;
        }
    }
    out.push_str(&text[copied..]);
    out
}

fn is_whole_word(text: &str, range: std::ops::Range<usize>) -> bool {
    let word = |c: char| c.is_alphanumeric();
    !text[..range.start].chars().next_back().is_some_and(word)
        && !text[range.end..].chars().next().is_some_and(word)
}

fn redact_headers(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    SECRET_HEADERS
        .iter()
        .filter_map(|header| lower.find(header).map(|at| at + header.len()))
        .min()
        .map_or_else(
            || line.to_string(),
            |end| format!("{} <redacted>", &line[..end]),
        )
}

fn starts_path(lower: &str, at: usize) -> bool {
    let bytes = lower.as_bytes();
    let before = at.checked_sub(1).map(|i| bytes[i]);
    let opens_token =
        before.is_none_or(|b| matches!(b, b' ' | b'\t' | b'"' | b'\'' | b'`' | b'(' | b'=' | b'['));
    let rest = &lower[at..];
    let drive = bytes[at].is_ascii_alphabetic()
        && bytes.get(at + 1) == Some(&b':')
        && matches!(bytes.get(at + 2), Some(b'\\' | b'/'))
        && !before.is_some_and(|b| b.is_ascii_alphanumeric());
    let unc = rest.starts_with("\\\\")
        && opens_token
        && bytes.get(at + 2).is_some_and(u8::is_ascii_alphanumeric);
    let unix = bytes[at] == b'/'
        && (opens_token || before == Some(b':'))
        && UNIX_ROOTS.iter().any(|root| rest[1..].starts_with(root));
    let relative = opens_token && RELATIVE_ROOTS.iter().any(|root| rest.starts_with(root));
    drive || unc || unix || relative
}

/// Where the path starting at `at` can end at the latest.
fn path_limit(lower: &str, at: usize) -> usize {
    let quote = lower[..at]
        .chars()
        .next_back()
        .filter(|c| matches!(c, '"' | '\'' | '`'));
    if let Some(quote) = quote {
        // A quote followed by a letter is an apostrophe inside the name, not the closing one.
        return lower[at..]
            .match_indices(quote)
            .map(|(i, _)| at + i)
            .find(|&end| {
                !lower[end + 1..]
                    .chars()
                    .next()
                    .is_some_and(char::is_alphanumeric)
            })
            .unwrap_or(lower.len());
    }
    ["\"", "|", "*", "?", ": ", " -> "]
        .iter()
        .filter_map(|stop| lower[at..].find(stop))
        .min()
        .map_or(lower.len(), |len| at + len)
}

/// End and value of the last known file extension inside `segment`.
fn extension_end(segment: &str) -> Option<(usize, &'static str)> {
    NAME_EXTENSIONS
        .iter()
        .chain(&DATA_EXTENSIONS)
        .chain(&SOURCE_EXTENSIONS)
        .chain(&BINARY_EXTENSIONS)
        .filter_map(|&ext| {
            segment
                .match_indices(ext)
                .map(|(at, _)| at + ext.len())
                .filter(|&end| ends_word(segment, end))
                .last()
                .map(|end| (end, ext))
        })
        .max_by_key(|&(end, ext)| (end, ext.len()))
}

fn ends_word(text: &str, at: usize) -> bool {
    !text[at..]
        .chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '_')
}

/// Folder and file names are personal, so whole paths go; only the extension is kept.
fn redact_paths(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let mut out = String::with_capacity(line.len());
    let mut copied = 0;
    let mut at = 0;
    while at < line.len() {
        if !line.is_char_boundary(at) || !starts_path(&lower, at) {
            at += 1;
            continue;
        }
        let segment = &lower[at..path_limit(&lower, at)];
        let (end, replacement) = match extension_end(segment) {
            Some((len, ext))
                if SOURCE_EXTENSIONS.contains(&ext) && !segment[..len].contains(' ') =>
            {
                (at + len, line[at..at + len].to_string())
            }
            // A space means prose may separate a personal path from the program file, as in
            // `D:\Family\clip.mp4 (media.rs)`, so only the last word is known to be safe.
            Some((len, ext))
                if SOURCE_EXTENSIONS.contains(&ext) || BINARY_EXTENSIONS.contains(&ext) =>
            {
                let name = line[at..at + len].rsplit(['\\', '/', ' ', '(']).next();
                (at + len, format!("<path>/{}", name.unwrap_or_default()))
            }
            Some((len, ext)) => (at + len, format!("<path>{ext}")),
            None => {
                let trimmed = segment.trim_end_matches([' ', ')', '.', ',', ':']);
                (at + trimmed.len(), "<path>".to_string())
            }
        };
        out.push_str(&line[copied..at]);
        out.push_str(&replacement);
        copied = end;
        at = end.max(at + 1);
    }
    out.push_str(&line[copied..]);
    out
}

fn redact_home_dirs(line: &str) -> String {
    // Python and Java print Windows paths with doubled backslashes.
    let mut out = line.replace("\\\\", "\\");
    for marker in ["\\users\\", "/users/", "/home/"] {
        let mut from = 0;
        while let Some(found) = out.to_ascii_lowercase()[from..].find(marker) {
            let start = from + found + marker.len();
            let end = out[start..]
                .find(['\\', '/', '"', '\''])
                .map_or(out.len(), |len| start + len);
            out.replace_range(start..end, "<user>");
            from = start + "<user>".len();
        }
    }
    out
}

fn redact_media_names(line: &str) -> String {
    let mut out = line.to_string();
    for ext in NAME_EXTENSIONS {
        let mut from = 0;
        while let Some(found) = out.to_ascii_lowercase()[from..].find(ext) {
            let dot = from + found;
            from = dot + ext.len();
            let head = &out[..dot];
            if head.ends_with('>') || !ends_word(&out, from) {
                continue;
            }
            // Inside quotes or a path the name may contain spaces; in prose it is one word.
            let start = head
                .rfind(['\\', '/', '"', '\''])
                .or_else(|| head.rfind(' '))
                .map_or(0, |at| at + 1);
            out.replace_range(start..dot, "<file>");
            from = start + "<file>".len() + ext.len();
        }
    }
    out
}

/// A yt-dlp video id identifies the content as precisely as its URL.
fn redact_video_ids(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let id = EXTRACTOR_TAGS
        .iter()
        .filter_map(|tag| lower.find(tag))
        .min()
        .and_then(|open| lower[open..].find("] ").map(|close| open + close + 2))
        .and_then(|start| {
            let len = line[start..].find(": ")?;
            let id = &line[start..start + len];
            (!id.is_empty() && !id.contains(' ')).then_some(start..start + len)
        });
    let mut out = line.to_string();
    if let Some(range) = id {
        out.replace_range(range, "<id>");
    }
    out
}

fn redact_words(line: &str) -> String {
    let mut after_bearer = false;
    line.split(' ')
        .map(|word| {
            let secret = after_bearer && !word.is_empty();
            after_bearer = word.eq_ignore_ascii_case("bearer");
            if secret {
                "<token>".to_string()
            } else {
                redact_word(word)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn redact_word(word: &str) -> String {
    let jwt = word.len() > 20 && word.starts_with("eyJ");
    if jwt || TOKEN_PREFIXES.iter().any(|prefix| word.contains(prefix)) {
        return "<token>".into();
    }
    if let Some(scheme_end) = word.find("://") {
        let rest = &word[scheme_end + 3..];
        let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let host = rest[..host_end].rsplit('@').next().unwrap_or_default();
        let tail = if host_end < rest.len() { "/…" } else { "" };
        return format!("{}{}{tail}", &word[..scheme_end + 3], redact_ips(host));
    }
    if let Some((head, _)) = word.split_once('/')
        && is_host_name(head)
    {
        return format!("{}/…", redact_ips(head));
    }
    let lower = word.to_ascii_lowercase();
    if let Some(end) = SECRET_KEYS
        .iter()
        .filter_map(|key| lower.find(key).map(|at| at + key.len()))
        .min()
    {
        return format!("{}<redacted>", &word[..end]);
    }
    match word.split_once('@') {
        Some((name, domain)) if !name.is_empty() && domain.contains('.') => "<email>".into(),
        _ => redact_ips(word),
    }
}

/// `www.youtube.com` or `youtu.be`, as written without a scheme.
fn is_host_name(text: &str) -> bool {
    let host = text.trim_start_matches(['(', '"', '\'', '[']);
    let host = host.split(':').next().unwrap_or_default();
    let labels: Vec<&str> = host.split('.').collect();
    labels.len() >= 2
        && labels.iter().all(|label| {
            !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
        && labels
            .last()
            .is_some_and(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()))
}

fn redact_ips(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut rest = word;
    while let Some(start) = rest.find(|c: char| c.is_ascii_digit()) {
        let end = rest[start..]
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .map_or(rest.len(), |len| start + len);
        let run = &rest[start..end];
        let address = run.trim_end_matches('.');
        out.push_str(&rest[..start]);
        if address.split('.').count() == 4 && address.split('.').all(|p| p.parse::<u8>().is_ok()) {
            out.push_str("<ip>");
            out.push_str(&run[address.len()..]);
        } else {
            out.push_str(run);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// How one entry of the "latest errors" list left the machine, if it did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecentStatus {
    Created,
    Commented,
    Manual,
    Failed,
}

impl RecentStatus {
    #[must_use]
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Created => "report.status_created",
            Self::Commented => "report.status_commented",
            Self::Manual => "report.status_manual",
            Self::Failed => "report.status_failed",
        }
    }

    /// `true` when the user still has to file it through [`RecentError::url`].
    #[must_use]
    pub const fn needs_user(self) -> bool {
        matches!(self, Self::Manual | Self::Failed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentError {
    pub fingerprint: String,
    pub area: String,
    pub summary: String,
    /// Local time of the last occurrence, ready to show.
    pub at: String,
    seen_at: u64,
    pub count: u32,
    pub status: RecentStatus,
    /// The filed issue, or the pre-filled page when [`RecentStatus::needs_user`].
    pub url: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct State {
    #[serde(default)]
    sent: BTreeMap<String, u64>,
    #[serde(default)]
    recent: Vec<RecentError>,
}

impl State {
    fn load(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join(STATE_FILE))
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    /// `false` when this bug was sent in the last day or the daily budget is spent.
    fn allows(&self, fingerprint: &str, now: u64) -> bool {
        let recent = |at: &u64| now.saturating_sub(*at) < DAY_SECS;
        !self.sent.get(fingerprint).is_some_and(recent)
            && self.sent.values().filter(|at| recent(at)).count() < MAX_SENDS_PER_DAY
    }

    fn record_sent(&mut self, fingerprint: &str, now: u64) {
        self.sent.retain(|_, at| now.saturating_sub(*at) < DAY_SECS);
        self.sent.insert(fingerprint.to_string(), now);
    }

    fn save(&self, dir: &Path) {
        if let Ok(raw) = serde_json::to_string(self) {
            // Losing the log only means a possible duplicate comment tomorrow.
            let _ = std::fs::write(dir.join(STATE_FILE), raw);
        }
    }

    /// Moves the bug to the top of the list and returns the entry when the user should be asked
    /// to report it, at most once a day per bug.
    fn remember(
        &mut self,
        report: &ErrorReport,
        fingerprint: &str,
        outcome: &ReportOutcome,
        manual_url: String,
        now: u64,
    ) -> Option<RecentError> {
        let previous = self
            .recent
            .iter()
            .position(|entry| entry.fingerprint == fingerprint)
            .map(|at| self.recent.remove(at));
        let asked_today = previous.as_ref().is_some_and(|entry| {
            entry.status.needs_user() && now.saturating_sub(entry.seen_at) < DAY_SECS
        });
        let (status, url) = match (outcome, &previous) {
            (ReportOutcome::Created(url), _) => (RecentStatus::Created, url.clone()),
            (ReportOutcome::Commented(url), _) => (RecentStatus::Commented, url.clone()),
            (ReportOutcome::Failed(_), _) => (RecentStatus::Failed, manual_url),
            (ReportOutcome::Manual(url), _) => (RecentStatus::Manual, url.clone()),
            (ReportOutcome::Skipped, Some(entry)) => (entry.status, entry.url.clone()),
            (ReportOutcome::Skipped, None) => (RecentStatus::Manual, manual_url),
        };
        let clean = sanitize(&report.message);
        let entry = RecentError {
            fingerprint: fingerprint.to_string(),
            area: report.area.clone(),
            summary: key_line(&clean).chars().take(90).collect(),
            at: chrono::Local::now().format("%d/%m/%Y %H:%M").to_string(),
            seen_at: now,
            count: previous.map_or(1, |entry| entry.count.saturating_add(1)),
            status,
            url,
        };
        self.recent.insert(0, entry.clone());
        self.recent.truncate(MAX_RECENT);
        let ask = status.needs_user() && !asked_today && *outcome != ReportOutcome::Skipped;
        ask.then_some(entry)
    }
}

/// How a request authenticates. Deliberately not `Debug`: it holds the token.
#[derive(Clone, Copy)]
pub enum Credential<'a> {
    Token(&'a str),
    /// A `gh` CLI signed in as the repository owner.
    OwnerCli,
}

/// Access to the GitHub REST API; each platform brings its own HTTP stack.
pub trait GitHubTransport: Send + Sync {
    /// Calls `path`, relative to `https://api.github.com/`, and returns the response body.
    ///
    /// # Errors
    /// Fails when the request cannot be made or GitHub answers with a non-2xx status.
    fn call(
        &self,
        credential: Credential<'_>,
        method: &str,
        path: &str,
        body: Option<&str>,
    ) -> Result<String, String>;

    /// Whether [`Credential::OwnerCli`] can stand in when no token is saved.
    fn owner_cli_available(&self) -> bool {
        false
    }
}

/// Desktop and web transport: the system `curl`, or `gh`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessTransport;

impl GitHubTransport for ProcessTransport {
    fn call(
        &self,
        credential: Credential<'_>,
        method: &str,
        path: &str,
        body: Option<&str>,
    ) -> Result<String, String> {
        let (mut cmd, stdin) = match credential {
            Credential::Token(token) => {
                let mut cmd = hidden_command(system_tool("curl.exe", "curl"));
                cmd.args(["-sS", "--fail-with-body", "--max-time", "30", "-X", method])
                    .args(["-H", "@-"])
                    .args(["-H", "Accept: application/vnd.github+json"])
                    .args(["-H", "User-Agent: DoClip-Telemetry"]);
                if let Some(body) = body {
                    cmd.args(["-H", "Content-Type: application/json"])
                        .args(["--data-binary", &escape_non_ascii(body)]);
                }
                cmd.arg(format!("https://api.github.com/{path}"));
                // The token travels through stdin, never the command line.
                (cmd, format!("Authorization: Bearer {token}\n"))
            }
            Credential::OwnerCli => {
                let mut cmd = hidden_command(find_on_path("gh").ok_or("gh is not installed")?);
                cmd.args(["api", "--method", method, path]);
                if body.is_some() {
                    cmd.args(["--input", "-"]);
                }
                (cmd, body.unwrap_or_default().to_string())
            }
        };
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err| err.to_string())?;
        if let Some(mut pipe) = child.stdin.take() {
            pipe.write_all(stdin.as_bytes())
                .map_err(|err| err.to_string())?;
        }
        let out = child.wait_with_output().map_err(|err| err.to_string())?;
        if !out.status.success() {
            return Err(format!(
                "{} {}",
                String::from_utf8_lossy(&out.stderr).trim(),
                String::from_utf8_lossy(&out.stdout).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Other people's `gh` accounts must not file issues without an explicit token. Debug builds
    /// never use it either: half-written code failing on the owner's machine is not a bug report.
    fn owner_cli_available(&self) -> bool {
        if cfg!(debug_assertions) {
            return false;
        }
        let owner = GITHUB_REPO.split('/').next().unwrap_or_default();
        self.call(Credential::OwnerCli, "GET", "user", None)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .is_some_and(|user| user["login"].as_str() == Some(owner))
    }
}

/// Windows `curl.exe` reads its arguments in the ANSI code page, so the JSON must be ASCII.
fn escape_non_ascii(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        if c.is_ascii() {
            out.push(c);
            continue;
        }
        for unit in c.encode_utf16(&mut [0; 2]) {
            out.push_str(&format!("\\u{unit:04x}"));
        }
    }
    out
}

fn hidden_command(program: impl AsRef<OsStr>) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut cmd = Command::new(program);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    }
    #[cfg(not(windows))]
    {
        Command::new(program)
    }
}

fn tool_version(program: Option<&Path>, flag: &str) -> String {
    let Some(program) = program else {
        return "not found".into();
    };
    match hidden_command(program)
        .arg(flag)
        .stdin(Stdio::null())
        .output()
    {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .and_then(|line| {
                line.split_whitespace()
                    .find(|word| word.chars().any(|c| c.is_ascii_digit()))
                    .map(|word| word.chars().take(60).collect::<String>())
            })
            .unwrap_or_else(|| "unknown".into()),
        Ok(out) => {
            let reason = String::from_utf8_lossy(&out.stderr)
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .map(|l| sanitize(l).chars().take(80).collect::<String>())
                .unwrap_or_else(|| format!("exit {}", out.status));
            format!("broken ({reason})")
        }
        Err(err) => format!("unrunnable ({err})"),
    }
}

/// Why a token action failed. Never carries the token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenError {
    Missing,
    Malformed,
    Rejected,
    Storage,
}

impl TokenError {
    #[must_use]
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Missing => "report.token_missing",
            Self::Malformed => "report.token_malformed",
            Self::Rejected => "report.token_rejected",
            Self::Storage => "report.token_storage",
        }
    }
}

fn parse_token(raw: &str) -> Result<&str, TokenError> {
    let token = raw.trim();
    if token.is_empty() {
        return Err(TokenError::Missing);
    }
    // The token becomes an HTTP header line, so anything able to break one is refused.
    if token.len() > MAX_TOKEN_CHARS
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(TokenError::Malformed);
    }
    Ok(token)
}

/// Folder holding the token and report state: the one with the database.
#[must_use]
pub fn state_dir_for(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// Sends reports and keeps the token, which is stored apart from preferences and never leaves
/// this type.
pub struct Reporter {
    state_dir: PathBuf,
    target: ReportTarget,
    transport: Box<dyn GitHubTransport>,
    prompt: Mutex<Option<RecentError>>,
    /// Serializes submissions, so simultaneous failures do not open twin issues.
    submitting: Mutex<()>,
}

impl Reporter {
    #[must_use]
    pub fn new(
        state_dir: PathBuf,
        target: ReportTarget,
        transport: Box<dyn GitHubTransport>,
    ) -> Self {
        Self {
            state_dir,
            target,
            transport,
            prompt: Mutex::new(None),
            submitting: Mutex::new(()),
        }
    }

    fn token(&self) -> Option<String> {
        let raw = std::fs::read_to_string(self.state_dir.join(TOKEN_FILE)).ok()?;
        parse_token(&raw).ok().map(str::to_string)
    }

    #[must_use]
    pub fn has_token(&self) -> bool {
        self.token().is_some()
    }

    /// # Errors
    /// Fails when the text is not token shaped or the file cannot be written.
    pub fn save_token(&self, raw: &str) -> Result<(), TokenError> {
        let token = parse_token(raw)?;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            options.mode(0o600);
        }
        options
            .open(self.state_dir.join(TOKEN_FILE))
            .and_then(|mut file| file.write_all(token.as_bytes()))
            .map_err(|_| TokenError::Storage)
    }

    /// # Errors
    /// Fails when the saved token cannot be deleted.
    pub fn remove_token(&self) -> Result<(), TokenError> {
        match std::fs::remove_file(self.state_dir.join(TOKEN_FILE)) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(TokenError::Storage),
        }
    }

    /// Checks that `candidate`, or the saved token when it is empty, reads the repository issues.
    /// Blocking.
    ///
    /// # Errors
    /// Fails when there is no token or GitHub does not accept it.
    pub fn test_token(&self, candidate: &str) -> Result<(), TokenError> {
        let token = if candidate.trim().is_empty() {
            self.token().ok_or(TokenError::Missing)?
        } else {
            parse_token(candidate)?.to_string()
        };
        let path = format!("repos/{GITHUB_REPO}/issues?per_page=1");
        self.transport
            .call(Credential::Token(&token), "GET", &path, None)
            .map(|_| ())
            .map_err(|_| TokenError::Rejected)
    }

    #[must_use]
    pub fn recent(&self) -> Vec<RecentError> {
        State::load(&self.state_dir).recent
    }

    /// The bug the user should be offered to report by hand, returned once.
    #[must_use]
    pub fn take_prompt(&self) -> Option<RecentError> {
        self.prompt.lock().ok().and_then(|mut prompt| prompt.take())
    }

    /// Files the report, or comments on the open issue with the same fingerprint. Blocking: call
    /// it from a background thread.
    #[must_use]
    pub fn submit(&self, report: &ErrorReport) -> ReportOutcome {
        if !report.is_reportable() {
            return ReportOutcome::Skipped;
        }
        let Ok(_submitting) = self.submitting.lock() else {
            return ReportOutcome::Skipped;
        };
        let token = self.token();
        let report = match &token {
            Some(token) => report.clone().redacting(token),
            None => report.clone(),
        };
        let occurred_at = chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
        let manual_url = report.manual_issue_url(&occurred_at);
        let fingerprint = report.fingerprint();
        let now = now_secs();
        let mut state = State::load(&self.state_dir);
        let credential = match &token {
            Some(token) => Some(Credential::Token(token)),
            None => self
                .transport
                .owner_cli_available()
                .then_some(Credential::OwnerCli),
        };
        let outcome = match credential {
            None => ReportOutcome::Manual(manual_url.clone()),
            Some(_) if !state.allows(&fingerprint, now) => ReportOutcome::Skipped,
            Some(credential) => self
                .send(credential, &report, &fingerprint, &occurred_at)
                .inspect(|_| state.record_sent(&fingerprint, now))
                .unwrap_or_else(|err| ReportOutcome::Failed(sanitize(&err))),
        };
        let ask = state.remember(&report, &fingerprint, &outcome, manual_url, now);
        state.save(&self.state_dir);
        if let Some(entry) = ask
            && let Ok(mut prompt) = self.prompt.lock()
        {
            *prompt = Some(entry);
        }
        outcome
    }

    fn api(
        &self,
        credential: Credential<'_>,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, String> {
        let body = body.map(Value::to_string);
        let reply = self
            .transport
            .call(credential, method, path, body.as_deref())
            .map_err(|err| match credential {
                Credential::Token(token) => err.replace(token, "<token>"),
                Credential::OwnerCli => err,
            })?;
        serde_json::from_str(&reply).map_err(|err| err.to_string())
    }

    fn send(
        &self,
        credential: Credential<'_>,
        report: &ErrorReport,
        fingerprint: &str,
        occurred_at: &str,
    ) -> Result<ReportOutcome, String> {
        let path =
            format!("repos/{GITHUB_REPO}/issues?state=open&labels={ISSUE_LABEL}&per_page=100");
        let marker = format!("doclip-fp:{fingerprint}");
        // A failed lookup stops here: guessing "no issue yet" would duplicate it.
        let existing = self
            .api(credential, "GET", &path, None)?
            .as_array()
            .and_then(|issues| {
                issues.iter().find(|issue| {
                    issue["body"]
                        .as_str()
                        .is_some_and(|body| body.contains(&marker))
                })
            })
            .and_then(|issue| issue["number"].as_u64());
        let html_url = |reply: Value| reply["html_url"].as_str().unwrap_or_default().to_string();
        match existing {
            Some(number) => {
                let comment = json!({ "body": format!(
                    "Seen again on {occurred_at} (`{}` {}, {}).",
                    table_cell(&report.app_version), report.target.as_str(), table_cell(&report.os)
                )});
                let path = format!("repos/{GITHUB_REPO}/issues/{number}/comments");
                self.api(credential, "POST", &path, Some(&comment))
                    .map(|reply| ReportOutcome::Commented(html_url(reply)))
            }
            None => self
                .api(
                    credential,
                    "POST",
                    &format!("repos/{GITHUB_REPO}/issues"),
                    Some(&report.issue_payload(occurred_at)),
                )
                .map(|reply| ReportOutcome::Created(html_url(reply))),
        }
    }
}

static REPORTER: OnceLock<Reporter> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(true);

/// Makes `reporter` the one [`capture`] uses and saves panics for the next start. Only the
/// application entry points call it, so tests never report anything.
pub fn install(reporter: Reporter) -> &'static Reporter {
    REPORTER.get_or_init(|| {
        install_panic_hook();
        reporter
    })
}

#[must_use]
pub fn installed() -> Option<&'static Reporter> {
    REPORTER.get()
}

/// Mirrors the "error reports" preference; the store calls it on every load and save.
pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

fn spawn_submit(
    reporter: &'static Reporter,
    report: impl FnOnce() -> ErrorReport + Send + 'static,
) {
    // Without a thread there is no report, which is better than a new error.
    let _ = std::thread::Builder::new()
        .name(WORKER_THREAD.into())
        .spawn(move || {
            let _ = reporter.submit(&report());
        });
}

/// Reports an unexpected failure without blocking. `enrich` runs on the background thread.
pub fn capture(
    area: &str,
    message: &str,
    enrich: impl FnOnce(ErrorReport) -> ErrorReport + Send + 'static,
) {
    let Some(reporter) = installed() else {
        return;
    };
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let report = ErrorReport::new(reporter.target, area, message);
    if report.is_reportable() {
        spawn_submit(reporter, move || enrich(report));
    }
}

/// Reports the error in `result`, if any, and hands the result back unchanged.
///
/// # Errors
/// Returns the error it was given.
pub fn watch<T>(area: &str, result: Result<T, String>) -> Result<T, String> {
    if let Err(err) = &result {
        capture(area, err, |report| report);
    }
    result
}

/// [`watch`] for a media pipeline step, adding tool versions and hiding `private` names.
///
/// # Errors
/// Returns the error it was given.
pub fn watch_media<T>(
    area: &str,
    tools: &MediaTools,
    private: &[&str],
    context: &[(&str, &str)],
    result: Result<T, String>,
) -> Result<T, String> {
    if let Err(err) = &result
        && installed().is_some()
    {
        let tools = tools.clone();
        let private: Vec<String> = private.iter().map(ToString::to_string).collect();
        let context: Vec<(String, String)> = context
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect();
        capture(area, err, move |report| {
            let report = context
                .into_iter()
                .fold(report, |report, (key, value)| report.with(&key, value))
                .with_tools(&tools);
            private
                .iter()
                .fold(report, |report, value| report.redacting(value))
        });
    }
    result
}

fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // A panic while reporting must not queue another report.
        if let Some(reporter) = installed()
            && std::thread::current().name() != Some(WORKER_THREAD)
        {
            let payload = info.payload();
            let text = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("no message");
            let location = info.location().map_or_else(String::new, |at| {
                format!("{}:{}", at.file().replace('\\', "/"), at.line())
            });
            let report = ErrorReport::new(
                reporter.target,
                "panic",
                &format!("panicked at {location}: {text}"),
            );
            store_pending_crash(&reporter.state_dir, &report);
        }
        previous(info);
    }));
}

/// Saves a report that cannot be sent right now (the process is dying).
pub fn store_pending_crash(state_dir: &Path, report: &ErrorReport) {
    if let Ok(raw) = serde_json::to_string(report) {
        // Nothing useful can be done if this fails inside a panic.
        let _ = std::fs::write(state_dir.join(PENDING_CRASH_FILE), raw);
    }
}

/// Returns and deletes the report left by a previous crash.
#[must_use]
pub fn take_pending_crash(state_dir: &Path) -> Option<ErrorReport> {
    let path: PathBuf = state_dir.join(PENDING_CRASH_FILE);
    let raw = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(path);
    serde_json::from_str(&raw).ok()
}

/// Sends what the last crash left behind. Call once, after preferences were loaded.
pub fn send_pending_crash() {
    if let Some(reporter) = installed()
        && let Some(report) = take_pending_crash(&reporter.state_dir)
        && ENABLED.load(Ordering::Relaxed)
    {
        spawn_submit(reporter, move || report);
    }
}

/// Builds a pre-filled, sanitized GitHub "new issue" URL for a toast or UI alert.
///
/// Pure in-memory (never spawns child processes), so it is safe to call on the UI thread.
#[must_use]
pub fn manual_issue_url_now(
    target: ReportTarget,
    area: &str,
    severity: &str,
    message: &str,
) -> String {
    let occurred_at = chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
    ErrorReport::new(target, area, message)
        .with("severity", severity)
        .manual_issue_url(&occurred_at)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    const TOKEN: &str = "github_pat_11ABCDEF_secretvalue";

    #[test]
    fn mistakes_with_the_chosen_file_or_range_are_not_reported() {
        for message in [
            "Selecione um vídeo: arquivos de áudio não podem ser cortados aqui.",
            "O fim do corte passa da duração do vídeo.",
            "ffprobe falhou ao ler o arquivo: [mov @ 0x1] moov atom not found",
        ] {
            let report = ErrorReport::new(ReportTarget::Desktop, "edit", message);
            assert!(!report.is_reportable(), "{message}");
        }
    }

    #[derive(Default)]
    struct FakeGitHub {
        calls: Arc<Mutex<Vec<String>>>,
        open_issues: String,
        offline: bool,
    }

    impl GitHubTransport for FakeGitHub {
        fn call(
            &self,
            credential: Credential<'_>,
            method: &str,
            path: &str,
            body: Option<&str>,
        ) -> Result<String, String> {
            let Credential::Token(token) = credential else {
                return Err("unexpected CLI".into());
            };
            self.calls
                .lock()
                .expect("calls")
                .push(format!("{method} {path} {}", body.unwrap_or_default()));
            if self.offline {
                return Err(format!("could not connect with {token}"));
            }
            Ok(match (method, path.contains("/comments")) {
                ("GET", _) if self.open_issues.is_empty() => "[]".into(),
                ("GET", _) => self.open_issues.clone(),
                (_, true) => r#"{"html_url":"https://github.com/c/1"}"#.into(),
                _ => r#"{"html_url":"https://github.com/i/1"}"#.into(),
            })
        }
    }

    fn reporter(dir: &Path, fake: FakeGitHub) -> Reporter {
        Reporter::new(dir.to_path_buf(), ReportTarget::Desktop, Box::new(fake))
    }

    fn crash(message: &str) -> ErrorReport {
        ErrorReport::new(ReportTarget::Desktop, "download", message)
    }

    #[test]
    fn sanitizes_paths_urls_tokens_emails_and_file_names() {
        let raw = "ERROR: C:\\Users\\Maria Silva\\Videos\\minha festa.mp4 failed\n\
                   url https://user:pw@www.youtube.com/watch?v=abc token ghp_abcdef123 mail a@b.com\n\
                   Cookie: SID=secret";
        let clean = sanitize(raw);
        for leaked in [
            "Maria",
            "festa",
            "watch?v",
            "pw@",
            "ghp_",
            "a@b.com",
            "SID=secret",
        ] {
            assert!(!clean.contains(leaked), "{leaked} leaked in {clean}");
        }
        assert!(clean.contains("ERROR: <path>.mp4 failed"), "{clean}");
        assert!(clean.contains("https://www.youtube.com/…"));
    }

    #[test]
    fn redacts_folder_names_in_every_path_style() {
        for raw in [
            "open /home/joana/segredo failed",
            "open /storage/emulated/0/Fotos da Joana/x.jpg: denied",
            "Permission denied: 'D:\\Joana's party\\clip.mkv'",
            "Errno 2: 'C:\\\\Users\\\\Joana\\\\clip.part'",
            "cannot write exports/joana_familia/video/festa.mp4",
            "share \\\\JOANA-PC\\videos\\a.mov",
        ] {
            let clean = sanitize(raw).to_lowercase();
            assert!(!clean.contains("joana"), "{raw} -> {clean}");
            assert!(clean.contains("<path>"), "{raw} -> {clean}");
        }
    }

    #[test]
    fn a_program_file_after_a_personal_path_does_not_expose_it() {
        for raw in [
            "cannot open D:\\Joana Silva\\clip.mp4 (src/media.rs:12)",
            "cannot open D:\\Joana Silva with ffmpeg.exe",
            "{\"token\": \"joana-secret\"}",
        ] {
            let clean = sanitize(raw).to_lowercase();
            assert!(!clean.contains("joana"), "{raw} -> {clean}");
            assert!(!clean.contains("silva"), "{raw} -> {clean}");
        }
    }

    #[test]
    fn keeps_source_locations_without_the_user_folder() {
        let clean = sanitize("panicked at C:/Users/joana/.cargo/registry/src/gpui/src/a.rs:12: x");
        assert_eq!(
            clean,
            "panicked at C:/Users/<user>/.cargo/registry/src/gpui/src/a.rs:12: x"
        );
        assert_eq!(
            sanitize("at src/ui/mod.rs:12 and /Users/joana/lib"),
            "at src/ui/mod.rs:12 and <path>"
        );
    }

    #[test]
    fn redacts_links_ids_secrets_and_addresses_written_without_a_scheme() {
        let raw = "ERROR: [youtube] dQw4w9WgXcQ: Requested format is not available\n\
                   see www.youtube.com/watch?v=abc123 or youtu.be/abc123\n\
                   Bearer abc.def token=hunter2 peer 192.168.0.14:8080\n\
                   {\"Cookie\": \"SID=topsecret\"}\n\
                   .youtube.com\tTRUE\t/\tTRUE\t0\tSID\ttopsecret";
        let clean = sanitize(raw);
        for leaked in [
            "dQw4w9WgXcQ",
            "abc123",
            "abc.def",
            "hunter2",
            "192.168",
            "topsecret",
        ] {
            assert!(!clean.contains(leaked), "{leaked} leaked in {clean}");
        }
        assert!(clean.contains("[youtube] <id>: Requested format"));
    }

    #[test]
    fn caller_supplied_names_are_removed() {
        let report = crash("could not rename Aniversario da Vovo").redacting("aniversario da vovo");
        assert_eq!(report.message, "could not rename <redacted>");
    }

    #[test]
    fn same_bug_has_the_same_fingerprint_across_numbers_and_files() {
        let a = crash("ERROR: fragment 12 of a.mp4 at 0x7ffa1b2c");
        let b = crash("ERROR: fragment 7 of b.mp4 at 0x55d09e11");
        let other = ErrorReport::new(ReportTarget::Web, "download", &b.message);
        assert_eq!(a.fingerprint(), b.fingerprint());
        assert_ne!(a.fingerprint(), other.fingerprint());
    }

    #[test]
    fn java_stacks_are_told_apart_by_their_top_frame() {
        let stack = |frame: &str| {
            crash(&format!(
                "java.lang.NullPointerException: boom\n\tat com.a.{frame}"
            ))
        };
        assert_eq!(
            stack("A.run(A.java:1)").title(),
            "[auto][desktop][download] java.lang.NullPointerException: boom"
        );
        assert_ne!(
            stack("A.run(A.java:1)").fingerprint(),
            stack("B.run(B.java:1)").fingerprint()
        );
    }

    #[test]
    fn expected_user_errors_are_not_reported_but_a_persistent_403_is() {
        assert!(!crash("ERROR: [youtube] x: Private video").is_reportable());
        assert!(!crash("Um arquivo com esse nome já existe").is_reportable());
        assert!(
            !crash("Could not replace 'a.mp4', the file is in use (os error 32)").is_reportable()
        );
        for scheduled in [
            "ERROR: [youtube] x: This live event will begin in 7 hours.",
            "ERROR: [youtube] x: Premieres in 2 days",
            "ERROR: [twitter:broadcast] x: This live broadcast has not yet started",
            "ERROR: [twitter:spaces] x: Twitter Space not started yet",
            "ERROR: [tiktok:live] x: The channel is not currently live",
        ] {
            assert!(!crash(scheduled).is_reportable(), "{scheduled}");
        }
        assert!(!crash("fragment 1403 timed out").is_reportable());
        assert!(crash("HTTP 403 Forbidden em 5 tentativas; use um cookies.txt").is_reportable());
        assert!(crash("ffmpeg exited with status 1").is_reportable());
        assert!(
            crash("Could not read this video: ERROR: Postprocessing: ffmpeg not found. Please install or provide the path using --ffmpeg-location")
                .is_reportable()
        );
        assert!(
            crash("FFmpeg não encontrado no PC. Configure o caminho do ffmpeg.").is_reportable()
        );
        assert!(crash("FFmpeg is required for this conversion.").is_reportable());
    }

    #[test]
    fn body_carries_the_marker_and_context_and_cannot_break_out_of_the_fence() {
        let report = ErrorReport::new(ReportTarget::Android, "split", "boom ``` @someone")
            .with("yt-dlp", "2026.12.01");
        let body = report.body("2026-12-21 20:00");
        assert!(body.contains(&format!("doclip-fp:{}", report.fingerprint())));
        assert!(body.contains("| yt-dlp | `2026.12.01` |"));
        assert!(body.contains("mobile/src/mobile.rs"));
        assert_eq!(body.matches("```").count(), 2);
        assert!(report.title().starts_with("[auto][android][split]"));
    }

    #[test]
    fn limits_repeats_and_daily_volume() {
        let mut state = State::default();
        state.record_sent("a", 1_000);
        assert!(!state.allows("a", 2_000));
        assert!(state.allows("a", 1_000 + DAY_SECS));
        for id in ["b", "c", "d", "e"] {
            state.record_sent(id, 1_000);
        }
        assert!(!state.allows("f", 2_000));
    }

    #[test]
    fn manual_url_is_percent_encoded_and_short_enough_to_open() {
        let url = crash("boom & bang").manual_issue_url("now");
        assert!(url.starts_with("https://github.com/AlexGalhardo/doclip/issues/new?"));
        assert!(url.contains("boom%20%26%20bang"));
        assert!(!url.contains(' '));
        let long = crash(&"erro não tratado ".repeat(500)).manual_issue_url("now");
        assert!(long.len() <= MAX_URL_CHARS, "{}", long.len());
    }

    #[test]
    fn curl_payload_stays_valid_json_in_ascii() {
        let original = json!({ "body": "não 🚀 …" });
        let escaped = escape_non_ascii(&original.to_string());
        assert!(escaped.is_ascii());
        assert_eq!(
            serde_json::from_str::<Value>(&escaped).expect("json"),
            original
        );
    }

    #[test]
    fn token_is_validated_saved_apart_and_removed() {
        let dir = tempfile::tempdir().expect("temp dir");
        let reporter = reporter(dir.path(), FakeGitHub::default());
        assert_eq!(reporter.save_token("  "), Err(TokenError::Missing));
        assert_eq!(
            reporter.save_token("abc\r\nX-Evil: 1"),
            Err(TokenError::Malformed)
        );
        assert!(!reporter.has_token());
        reporter.save_token(&format!(" {TOKEN}\n")).expect("save");
        assert!(reporter.has_token());
        assert_eq!(reporter.test_token(""), Ok(()));
        reporter.remove_token().expect("remove");
        reporter.remove_token().expect("removing twice is fine");
        assert_eq!(reporter.test_token(""), Err(TokenError::Missing));
    }

    #[test]
    fn without_credentials_the_user_is_asked_once_and_nothing_is_sent() {
        let dir = tempfile::tempdir().expect("temp dir");
        let calls = Arc::new(Mutex::new(Vec::new()));
        let reporter = reporter(
            dir.path(),
            FakeGitHub {
                calls: Arc::clone(&calls),
                ..FakeGitHub::default()
            },
        );
        let report = crash("ffmpeg exited with status 1");
        assert!(matches!(reporter.submit(&report), ReportOutcome::Manual(_)));
        let prompt = reporter.take_prompt().expect("first time asks");
        assert!(prompt.url.contains("issues/new"));
        assert!(matches!(reporter.submit(&report), ReportOutcome::Manual(_)));
        assert_eq!(reporter.take_prompt(), None);
        assert_eq!(reporter.recent()[0].count, 2);
        assert!(calls.lock().expect("calls").is_empty());
    }

    #[test]
    fn with_a_token_it_opens_one_issue_and_never_leaks_the_token() {
        let dir = tempfile::tempdir().expect("temp dir");
        let calls = Arc::new(Mutex::new(Vec::new()));
        let reporter = reporter(
            dir.path(),
            FakeGitHub {
                calls: Arc::clone(&calls),
                ..FakeGitHub::default()
            },
        );
        reporter.save_token(TOKEN).expect("save");
        let report = crash(&format!("boom while using {TOKEN}")).with("note", TOKEN);
        assert_eq!(
            reporter.submit(&report),
            ReportOutcome::Created("https://github.com/i/1".into())
        );
        assert_eq!(reporter.submit(&report), ReportOutcome::Skipped);
        assert_eq!(reporter.recent()[0].status, RecentStatus::Created);
        assert_eq!(reporter.take_prompt(), None);
        let calls = calls.lock().expect("calls");
        assert_eq!(calls.len(), 2, "{calls:?}");
        assert!(calls[1].starts_with("POST repos/AlexGalhardo/doclip/issues "));
        assert!(!calls.join("\n").contains("secretvalue"));
        let state = std::fs::read_to_string(dir.path().join(STATE_FILE)).expect("state");
        assert!(!state.contains("secretvalue"), "{state}");
    }

    #[test]
    fn an_open_issue_with_the_same_fingerprint_gets_a_comment() {
        let dir = tempfile::tempdir().expect("temp dir");
        let report = crash("boom");
        let open = json!([{ "number": 7, "body": format!("<!-- doclip-fp:{} -->", report.fingerprint()) }]);
        let calls = Arc::new(Mutex::new(Vec::new()));
        let reporter = reporter(
            dir.path(),
            FakeGitHub {
                calls: Arc::clone(&calls),
                open_issues: open.to_string(),
                ..FakeGitHub::default()
            },
        );
        reporter.save_token(TOKEN).expect("save");
        assert!(matches!(
            reporter.submit(&report),
            ReportOutcome::Commented(_)
        ));
        assert!(calls.lock().expect("calls")[1].contains("issues/7/comments"));
    }

    #[test]
    fn a_failed_lookup_creates_nothing_and_offers_the_manual_page() {
        let dir = tempfile::tempdir().expect("temp dir");
        let calls = Arc::new(Mutex::new(Vec::new()));
        let reporter = reporter(
            dir.path(),
            FakeGitHub {
                calls: Arc::clone(&calls),
                offline: true,
                ..FakeGitHub::default()
            },
        );
        reporter.save_token(TOKEN).expect("save");
        let ReportOutcome::Failed(err) = reporter.submit(&crash("boom")) else {
            panic!("an offline submission must fail");
        };
        assert!(!err.contains("secretvalue"), "{err}");
        assert_eq!(calls.lock().expect("calls").len(), 1);
        let prompt = reporter.take_prompt().expect("manual fallback");
        assert!(prompt.url.contains("issues/new"));
    }

    #[test]
    fn reads_the_crash_file_written_by_java() {
        let dir = tempfile::tempdir().expect("temp dir");
        let raw = r#"{"target":"android","area":"panic","message":"java.lang.Error: x",
                      "context":{"thread":"main"},"app_version":"0.14.0","os":"android 13"}"#;
        std::fs::write(dir.path().join(PENDING_CRASH_FILE), raw).expect("write");
        let report = take_pending_crash(dir.path()).expect("pending report");
        assert_eq!(report.target, ReportTarget::Android);
        assert_eq!(take_pending_crash(dir.path()), None);
    }

    #[test]
    fn toast_issue_url_is_sanitized_and_includes_severity() {
        let url = manual_issue_url_now(
            ReportTarget::Desktop,
            "download",
            "warning",
            "Could not read /Users/alice/clip.mp4 with github_pat_11ABCDEF_secretvalue",
        );
        assert!(url.starts_with(&format!(
            "https://github.com/{GITHUB_REPO}/issues/new?labels={ISSUE_LABEL}&title="
        )));
        assert!(url.contains("warning"), "{url}");
        assert!(url.contains("download"), "{url}");
        assert!(!url.contains("alice"), "{url}");
        assert!(!url.contains("secretvalue"), "{url}");
        assert!(url.len() <= MAX_URL_CHARS);
    }
}
