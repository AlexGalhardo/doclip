//! Auditable live site check across YouTube, X.com, Reddit, Instagram, and TikTok with zero cookies.
//!
//! Run manually with:
//! `cargo test --test live_sites_test -- --ignored --nocapture`
//!
//! Writes a machine-readable JSON report and a Markdown summary into `logs/site-check/<stamp>.{json,md}`
//! (ignored by Git). Never run by CI.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use app::domain::{DownloadFormat, MediaPlatform};
use app::i18n::Lang;
use app::media::{self, DownloadRequest, MediaTools};
use chrono::Local;
use serde::{Deserialize, Serialize};

const MANIFEST_JSON: &str = include_str!("live_sites.json");

#[derive(Debug, Deserialize)]
struct SiteCheckManifest {
    sites: Vec<SiteCase>,
}

#[derive(Debug, Deserialize)]
struct SiteCase {
    id: String,
    platform: String,
    kind: String,
    url: String,
    min_duration_secs: f64,
    #[serde(default)]
    require_audio: bool,
    #[serde(default)]
    also_mp3: bool,
    #[serde(default)]
    expect_no_video: bool,
    #[serde(default)]
    note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum CaseOutcome {
    Ok,
    ExpectedNoVideo,
    LinkDisappeared,
    Failed,
}

#[derive(Debug, Serialize)]
struct CaseReport {
    id: String,
    platform: String,
    kind: String,
    format: String,
    url: String,
    note: String,
    outcome: CaseOutcome,
    elapsed_ms: u128,
    error: Option<String>,
    size_bytes: u64,
    sha256: Option<String>,
    video_codec: Option<String>,
    audio_codec: Option<String>,
    width: u32,
    height: u32,
    duration_secs: f64,
}

#[derive(Debug, Serialize)]
struct FullSiteCheckReport {
    stamp: String,
    doclip_version: String,
    yt_dlp_version: String,
    ffmpeg_version: String,
    cookies_configured: bool,
    cases: Vec<CaseReport>,
}

#[derive(Deserialize)]
struct FfprobeDetail {
    #[serde(default)]
    streams: Vec<FfprobeDetailStream>,
    #[serde(default)]
    format: FfprobeDetailFormat,
}

#[derive(Deserialize)]
struct FfprobeDetailStream {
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
struct FfprobeDetailFormat {
    #[serde(default)]
    duration: Option<String>,
}

struct ProbedFileInfo {
    size_bytes: u64,
    sha256: String,
    video_codec: Option<String>,
    audio_codec: Option<String>,
    width: u32,
    height: u32,
    duration_secs: f64,
}

fn is_link_disappeared_error(msg: &str) -> bool {
    let lower = msg.to_lowercase();
    [
        "was removed, is private",
        "foi removido, é privado",
        "fue eliminada, es privada",
        "blocked in your country",
        "bloqueado no seu país",
        "bloqueado en tu país",
        "video unavailable",
        "http error 404",
        "does not exist",
        "has been deleted",
        "ip address is blocked",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn is_no_video_error(msg: &str) -> bool {
    let lower = msg.to_lowercase();
    lower.contains("does not contain a video")
        || lower.contains("não contém um vídeo")
        || lower.contains("no contiene un video")
}

fn sha256_file(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(
        ring::digest::digest(&ring::digest::SHA256, &bytes)
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}

fn inspect_file(ffprobe: &Path, path: &Path) -> Result<ProbedFileInfo, String> {
    let size_bytes = std::fs::metadata(path)
        .map_err(|err| format!("metadata error: {err}"))?
        .len();
    let sha256 = sha256_file(path).ok_or_else(|| "could not hash output file".to_string())?;
    let out = Command::new(ffprobe)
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
        .map_err(|err| format!("ffprobe failed: {err}"))?;
    if !out.status.success() {
        return Err(format!(
            "ffprobe error: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let parsed: FfprobeDetail =
        serde_json::from_slice(&out.stdout).map_err(|err| format!("ffprobe json: {err}"))?;
    let video = parsed.streams.iter().find(|s| s.codec_type == "video");
    let audio = parsed.streams.iter().find(|s| s.codec_type == "audio");
    let duration_secs = parsed
        .format
        .duration
        .as_deref()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);
    Ok(ProbedFileInfo {
        size_bytes,
        sha256,
        video_codec: video.and_then(|s| s.codec_name.clone()),
        audio_codec: audio.and_then(|s| s.codec_name.clone()),
        width: video.and_then(|s| s.width).unwrap_or(0),
        height: video.and_then(|s| s.height).unwrap_or(0),
        duration_secs,
    })
}

fn tool_first_line(bin: Option<&Path>, flag: &str) -> String {
    let Some(bin) = bin else {
        return "missing".to_string();
    };
    Command::new(bin)
        .arg(flag)
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .trim()
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn run_one(
    tools: &MediaTools,
    ffprobe: &Path,
    case: &SiteCase,
    format: DownloadFormat,
    out_dir: &Path,
    thumb_dir: &Path,
) -> CaseReport {
    let platform: MediaPlatform = case.platform.parse().expect("valid platform in manifest");
    let stem = format!("sitecheck_{}_{}", case.id, format.extension());
    let started = Instant::now();

    let probe_res = media::probe_remote_url_with_thumb(tools, &case.url, Some(thumb_dir));
    let elapsed_ms = || started.elapsed().as_millis();

    if case.expect_no_video {
        return match probe_res {
            Err(err) if is_no_video_error(&err) => CaseReport {
                id: case.id.clone(),
                platform: case.platform.clone(),
                kind: case.kind.clone(),
                format: format.extension().to_string(),
                url: case.url.clone(),
                note: case.note.clone(),
                outcome: CaseOutcome::ExpectedNoVideo,
                elapsed_ms: elapsed_ms(),
                error: Some(err),
                size_bytes: 0,
                sha256: None,
                video_codec: None,
                audio_codec: None,
                width: 0,
                height: 0,
                duration_secs: 0.0,
            },
            Err(err) => CaseReport {
                id: case.id.clone(),
                platform: case.platform.clone(),
                kind: case.kind.clone(),
                format: format.extension().to_string(),
                url: case.url.clone(),
                note: case.note.clone(),
                outcome: if is_link_disappeared_error(&err) {
                    CaseOutcome::LinkDisappeared
                } else {
                    CaseOutcome::Failed
                },
                elapsed_ms: elapsed_ms(),
                error: Some(format!("expected no-video error, got: {err}")),
                size_bytes: 0,
                sha256: None,
                video_codec: None,
                audio_codec: None,
                width: 0,
                height: 0,
                duration_secs: 0.0,
            },
            Ok(probe) => CaseReport {
                id: case.id.clone(),
                platform: case.platform.clone(),
                kind: case.kind.clone(),
                format: format.extension().to_string(),
                url: case.url.clone(),
                note: case.note.clone(),
                outcome: CaseOutcome::Failed,
                elapsed_ms: elapsed_ms(),
                error: Some(format!("expected no video, but probed '{}'", probe.title)),
                size_bytes: 0,
                sha256: None,
                video_codec: None,
                audio_codec: None,
                width: 0,
                height: 0,
                duration_secs: 0.0,
            },
        };
    }

    let probe = match probe_res {
        Ok(p) => p,
        Err(err) => {
            return CaseReport {
                id: case.id.clone(),
                platform: case.platform.clone(),
                kind: case.kind.clone(),
                format: format.extension().to_string(),
                url: case.url.clone(),
                note: case.note.clone(),
                outcome: if is_link_disappeared_error(&err) {
                    CaseOutcome::LinkDisappeared
                } else {
                    CaseOutcome::Failed
                },
                elapsed_ms: elapsed_ms(),
                error: Some(format!("probe: {err}")),
                size_bytes: 0,
                sha256: None,
                video_codec: None,
                audio_codec: None,
                width: 0,
                height: 0,
                duration_secs: 0.0,
            };
        }
    };

    let req = DownloadRequest {
        platform,
        url: case.url.clone(),
        custom_name: stem,
        format,
        output_dir: out_dir.to_path_buf(),
        thumb_dir: thumb_dir.to_path_buf(),
        max_height: None,
        subtitle_lang: None,
        subtitle_format: None,
        subtitle_auto: false,
        subtitles_only: false,
        extra: media::DownloadExtraOptions::default(),
    };
    let processed =
        match media::download_from_platform_with_progress(tools, &req, Some(probe), |_| {}) {
            Ok(p) => p,
            Err(err) => {
                return CaseReport {
                    id: case.id.clone(),
                    platform: case.platform.clone(),
                    kind: case.kind.clone(),
                    format: format.extension().to_string(),
                    url: case.url.clone(),
                    note: case.note.clone(),
                    outcome: if is_link_disappeared_error(&err) {
                        CaseOutcome::LinkDisappeared
                    } else {
                        CaseOutcome::Failed
                    },
                    elapsed_ms: elapsed_ms(),
                    error: Some(format!("download: {err}")),
                    size_bytes: 0,
                    sha256: None,
                    video_codec: None,
                    audio_codec: None,
                    width: 0,
                    height: 0,
                    duration_secs: 0.0,
                };
            }
        };

    match inspect_file(ffprobe, &processed.file_path) {
        Ok(info) => {
            let mut validation_err = None;
            if info.size_bytes < 1_024 {
                validation_err = Some(format!("output too small ({} bytes)", info.size_bytes));
            } else if info.duration_secs < case.min_duration_secs {
                validation_err = Some(format!(
                    "duration {:.2}s < expected min {:.2}s",
                    info.duration_secs, case.min_duration_secs
                ));
            } else if format == DownloadFormat::Mp4 && info.video_codec.is_none() {
                validation_err = Some("mp4 output has no video stream".into());
            } else if (format == DownloadFormat::Mp3 || case.require_audio)
                && info.audio_codec.is_none()
            {
                validation_err = Some("expected audio stream missing".into());
            }
            CaseReport {
                id: case.id.clone(),
                platform: case.platform.clone(),
                kind: case.kind.clone(),
                format: format.extension().to_string(),
                url: case.url.clone(),
                note: case.note.clone(),
                outcome: if validation_err.is_none() {
                    CaseOutcome::Ok
                } else {
                    CaseOutcome::Failed
                },
                elapsed_ms: elapsed_ms(),
                error: validation_err,
                size_bytes: info.size_bytes,
                sha256: Some(info.sha256),
                video_codec: info.video_codec,
                audio_codec: info.audio_codec,
                width: info.width,
                height: info.height,
                duration_secs: info.duration_secs,
            }
        }
        Err(err) => CaseReport {
            id: case.id.clone(),
            platform: case.platform.clone(),
            kind: case.kind.clone(),
            format: format.extension().to_string(),
            url: case.url.clone(),
            note: case.note.clone(),
            outcome: CaseOutcome::Failed,
            elapsed_ms: elapsed_ms(),
            error: Some(err),
            size_bytes: processed.size_bytes,
            sha256: None,
            video_codec: None,
            audio_codec: None,
            width: processed.width,
            height: processed.height,
            duration_secs: processed.duration_secs,
        },
    }
}

fn render_markdown(report: &FullSiteCheckReport) -> String {
    let mut md = String::new();
    md.push_str(&format!("# DoClip Live Site Check ({})\n\n", report.stamp));
    md.push_str(&format!(
        "- **DoClip version:** `{}`\n",
        report.doclip_version
    ));
    md.push_str(&format!(
        "- **yt-dlp version:** `{}`\n",
        report.yt_dlp_version
    ));
    md.push_str(&format!("- **FFmpeg:** `{}`\n", report.ffmpeg_version));
    md.push_str(&format!(
        "- **Cookies configured:** `{}`\n\n",
        report.cookies_configured
    ));

    md.push_str("## Per-Site Summary\n\n");
    md.push_str("| Site | MP4 Passed | MP3 Passed | Disappeared | Failed |\n");
    md.push_str("| :--- | ---: | ---: | ---: | ---: |\n");
    let mut by_site: BTreeMap<&str, (usize, usize, usize, usize, usize, usize)> = BTreeMap::new();
    for c in &report.cases {
        let entry = by_site.entry(c.platform.as_str()).or_default();
        if c.format == "mp3" {
            entry.3 += 1;
            if c.outcome == CaseOutcome::Ok {
                entry.2 += 1;
            }
        } else if !matches!(c.kind.as_str(), "reddit_no_video") {
            entry.1 += 1;
            if c.outcome == CaseOutcome::Ok {
                entry.0 += 1;
            }
        }
        match c.outcome {
            CaseOutcome::LinkDisappeared => entry.4 += 1,
            CaseOutcome::Failed => entry.5 += 1,
            CaseOutcome::Ok | CaseOutcome::ExpectedNoVideo => {}
        }
    }
    for (site, (mp4_ok, mp4_tot, mp3_ok, mp3_tot, gone, failed)) in by_site {
        md.push_str(&format!(
            "| {site} | {mp4_ok}/{mp4_tot} | {mp3_ok}/{mp3_tot} | {gone} | {failed} |\n"
        ));
    }

    md.push_str("\n## Detailed Cases\n\n");
    md.push_str("| ID | Site | Format | Outcome | Time (s) | Size (B) | Codec | Resolution | Duration (s) | SHA-256 (12) | Error |\n");
    md.push_str("| :--- | :--- | :--- | :--- | ---: | ---: | :--- | :--- | ---: | :--- | :--- |\n");
    for c in &report.cases {
        let codec = match (&c.video_codec, &c.audio_codec) {
            (Some(v), Some(a)) => format!("{v}/{a}"),
            (Some(v), None) => v.clone(),
            (None, Some(a)) => a.clone(),
            (None, None) => "-".to_string(),
        };
        let res = if c.width > 0 && c.height > 0 {
            format!("{}x{}", c.width, c.height)
        } else {
            "-".to_string()
        };
        let hash = c.sha256.as_deref().map_or("-", |h| &h[..h.len().min(12)]);
        let err = c
            .error
            .as_deref()
            .unwrap_or("-")
            .replace('|', "/")
            .replace('\n', " ");
        md.push_str(&format!(
            "| `{}` | {} | {} | `{:?}` | {:.1} | {} | {} | {} | {:.1} | `{}` | {} |\n",
            c.id,
            c.platform,
            c.format,
            c.outcome,
            c.elapsed_ms as f64 / 1000.0,
            c.size_bytes,
            codec,
            res,
            c.duration_secs,
            hash,
            err
        ));
    }
    md
}

#[test]
fn live_sites_manifest_covers_all_five_sites_and_reddit_forms() {
    let manifest: SiteCheckManifest =
        serde_json::from_str(MANIFEST_JSON).expect("valid live_sites.json");
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut mp3_sites: BTreeMap<String, usize> = BTreeMap::new();
    for case in &manifest.sites {
        let platform: MediaPlatform = case
            .platform
            .parse()
            .unwrap_or_else(|e| panic!("bad platform '{}': {e}", case.platform));
        platform
            .validate_url(&case.url)
            .unwrap_or_else(|e| panic!("bad url '{}': {e}", case.url));
        *counts.entry(case.platform.clone()).or_default() += 1;
        if case.also_mp3 {
            *mp3_sites.entry(case.platform.clone()).or_default() += 1;
        }
    }
    for site in ["youtube", "x", "reddit", "instagram", "tiktok"] {
        assert!(
            counts.get(site).copied().unwrap_or(0) >= 4,
            "site {site} must have at least 4 links"
        );
        assert!(
            mp3_sites.get(site).copied().unwrap_or(0) >= 1,
            "site {site} must have at least 1 MP3 check"
        );
    }
    for kind in [
        "reddit_post",
        "reddit_short",
        "reddit_vredd",
        "reddit_audio",
        "reddit_youtube",
        "reddit_no_video",
    ] {
        assert!(
            manifest.sites.iter().any(|c| c.kind == kind),
            "missing required Reddit form {kind}"
        );
    }
    assert!(is_link_disappeared_error(
        "This post or video was removed, is private, or is no longer available."
    ));
    assert!(!is_link_disappeared_error("yt-dlp extractor parse error"));
}

#[test]
#[ignore = "hits live sites (YouTube, X, Reddit, Instagram, TikTok); run manually"]
fn live_sites_audit_without_cookies() {
    let manifest: SiteCheckManifest =
        serde_json::from_str(MANIFEST_JSON).expect("valid live_sites.json");
    let mut tools = media::discover_tools("", "", "").with_lang(Lang::En);
    // Guarantee zero cookies are ever used in this audit.
    tools.cookies_browser = None;
    tools.cookies_file = None;

    assert!(tools.yt_dlp.is_some(), "yt-dlp is required");
    assert!(tools.ffmpeg.is_some(), "ffmpeg is required");
    let ffprobe = tools
        .ffprobe
        .clone()
        .expect("ffprobe is required for site check");

    let tmp = tempfile::tempdir().expect("temp dir");
    let out_dir = tmp.path().join("exports").join("sitecheck");
    let thumb_dir = tmp.path().join("thumbnails");
    std::fs::create_dir_all(&out_dir).expect("exports dir");
    std::fs::create_dir_all(&thumb_dir).expect("thumb dir");

    let mut cases = Vec::new();
    for case in &manifest.sites {
        println!(
            "[SITE CHECK] {} ({}) -> {}",
            case.id, case.platform, case.url
        );
        let mp4_report = run_one(
            &tools,
            &ffprobe,
            case,
            DownloadFormat::Mp4,
            &out_dir,
            &thumb_dir,
        );
        println!(
            "  MP4 => {:?} ({:.1}s, {} B, err={:?})",
            mp4_report.outcome,
            mp4_report.elapsed_ms as f64 / 1000.0,
            mp4_report.size_bytes,
            mp4_report.error
        );
        cases.push(mp4_report);

        if case.also_mp3 {
            let mp3_report = run_one(
                &tools,
                &ffprobe,
                case,
                DownloadFormat::Mp3,
                &out_dir,
                &thumb_dir,
            );
            println!(
                "  MP3 => {:?} ({:.1}s, {} B, err={:?})",
                mp3_report.outcome,
                mp3_report.elapsed_ms as f64 / 1000.0,
                mp3_report.size_bytes,
                mp3_report.error
            );
            cases.push(mp3_report);
        }
    }

    let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let report = FullSiteCheckReport {
        stamp: stamp.clone(),
        doclip_version: env!("CARGO_PKG_VERSION").to_string(),
        yt_dlp_version: tool_first_line(tools.yt_dlp.as_deref(), "--version"),
        ffmpeg_version: tool_first_line(tools.ffmpeg.as_deref(), "-version"),
        cookies_configured: false,
        cases,
    };

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf();
    let log_dir = repo_root.join("logs").join("site-check");
    std::fs::create_dir_all(&log_dir).expect("create logs/site-check");
    let json_path = log_dir.join(format!("{stamp}.json"));
    let md_path = log_dir.join(format!("{stamp}.md"));
    std::fs::write(
        &json_path,
        serde_json::to_string_pretty(&report).expect("serialize report"),
    )
    .expect("write json report");
    let markdown = render_markdown(&report);
    std::fs::write(&md_path, &markdown).expect("write md report");
    println!(
        "\nReports written to:\n  {}\n  {}\n\n{}",
        json_path.display(),
        md_path.display(),
        markdown
    );

    // Acceptance: >= 3 working MP4 links per site, all MP3 checks pass, all Reddit forms pass.
    for site in ["youtube", "x", "reddit", "instagram", "tiktok"] {
        let mp4_ok = report
            .cases
            .iter()
            .filter(|c| {
                c.platform == site
                    && c.format == "mp4"
                    && c.kind != "reddit_no_video"
                    && c.outcome == CaseOutcome::Ok
            })
            .count();
        assert!(
            mp4_ok >= 3,
            "site {site} had only {mp4_ok} working MP4 links (need >= 3)"
        );
        let mp3_ok = report
            .cases
            .iter()
            .filter(|c| c.platform == site && c.format == "mp3" && c.outcome == CaseOutcome::Ok)
            .count();
        assert!(mp3_ok >= 1, "site {site} MP3 download failed");
    }
    for kind in [
        "reddit_post",
        "reddit_short",
        "reddit_vredd",
        "reddit_audio",
        "reddit_youtube",
    ] {
        assert!(
            report
                .cases
                .iter()
                .any(|c| c.kind == kind && c.format == "mp4" && c.outcome == CaseOutcome::Ok),
            "Reddit form {kind} did not succeed"
        );
    }
    assert!(
        report
            .cases
            .iter()
            .any(|c| c.kind == "reddit_no_video" && c.outcome == CaseOutcome::ExpectedNoVideo),
        "Reddit post without video did not report ExpectedNoVideo"
    );
}
