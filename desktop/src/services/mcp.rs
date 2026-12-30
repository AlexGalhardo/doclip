use std::io::{BufRead, BufReader, Read as _, Write as _};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use crate::domain::{
    AccentColor, CropRect, DownloadFormat, MAX_DURATION_SECS, MediaPlatform, SubtitleFormat,
    TrimRange, estimate_audio_size_bytes, format_bytes, format_duration,
    normalize_auto_logout_mins, normalize_zoom_pct,
};
use crate::media::{self, Collection, CollectionItems};
use crate::services::backend::{DesktopBackend, DownloadOptions, DownloadOutcome};
use crate::services::display::detect_primary_monitor;
use crate::services::playlist_jobs::{self, JobRequest, THROTTLE_PAUSE};
use crate::store::VaultDeleteMode;

pub const DEFAULT_MCP_HTTP_PORT: u16 = 7337;
pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

/// Metadata describing an exposed MCP tool (shown both in `tools/list` and in the Desktop MCP UI).
#[derive(Debug, Clone)]
pub struct McpToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: Value,
}

/// Metadata describing an exposed live MCP resource.
#[derive(Debug, Clone, Copy)]
pub struct McpResourceSpec {
    pub uri: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// Canonical list of all live DoClip MCP resources.
pub const MCP_RESOURCES: &[McpResourceSpec] = &[
    McpResourceSpec {
        uri: "doclip://snapshot",
        name: "DoClip Snapshot",
        description: "Current Library playlists/folders, covers, categories, assets, and disk usage totals.",
    },
    McpResourceSpec {
        uri: "doclip://history",
        name: "DoClip Activity History",
        description: "Recent activity audit log of all user and agent operations.",
    },
    McpResourceSpec {
        uri: "doclip://settings",
        name: "DoClip Settings & Display Profile",
        description: "User preferences (language, theme, zoom, auto-logout, auto-upgrade), auto-detected monitor profile, and installed media tools.",
    },
    McpResourceSpec {
        uri: "doclip://stats",
        name: "DoClip Library Stats",
        description: "Summary counts for playlists, categories, MP4 videos, MP3 audios, compression coverage, duration, and total disk size.",
    },
];

/// Returns the canonical list of all autonomous DoClip MCP tools (29 tools).
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn tool_specs() -> Vec<McpToolSpec> {
    vec![
        McpToolSpec {
            name: "list_vaults",
            description: "List all DoClip playlists/folders (exports/ root folders and level-2 subfolders) with asset counts, covers, and disk sizes.",
            schema: json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        },
        McpToolSpec {
            name: "create_vault",
            description: "Create a new snake_case playlist/folder inside exports/ (optionally inside a level-1 parent folder, max 2 levels).",
            schema: json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Folder name (normalized to snake_case lowercase)" },
                    "parent_vault_id": { "type": "integer", "description": "Optional parent Vault ID (level-1 folder only)" },
                    "description": { "type": "string", "description": "Optional playlist description" }
                },
                "required": ["name"]
            }),
        },
        McpToolSpec {
            name: "rename_vault",
            description: "Rename a playlist/folder inside exports/ (preserving level-2 parent prefix and cover image) and/or update its description.",
            schema: json!({
                "type": "object",
                "properties": {
                    "vault_id": { "type": "integer", "description": "Playlist/Vault ID to rename" },
                    "new_name": { "type": "string", "description": "New snake_case folder name" },
                    "description": { "type": "string", "description": "Optional updated description" }
                },
                "required": ["vault_id", "new_name"]
            }),
        },
        McpToolSpec {
            name: "move_all_assets_between_vaults",
            description: "Bulk-move all .mp4 and .mp3 assets from one playlist/folder into another playlist/folder.",
            schema: json!({
                "type": "object",
                "properties": {
                    "source_vault_id": { "type": "integer", "description": "Source playlist/Vault ID" },
                    "target_vault_id": { "type": "integer", "description": "Destination playlist/Vault ID" }
                },
                "required": ["source_vault_id", "target_vault_id"]
            }),
        },
        McpToolSpec {
            name: "delete_vault",
            description: "Delete a playlist/folder, optionally transferring all items to another playlist first. A folder that still has subfolders is refused: delete them first.",
            schema: json!({
                "type": "object",
                "properties": {
                    "vault_id": { "type": "integer", "description": "Playlist/Vault ID to delete" },
                    "transfer_to_vault_id": { "type": "integer", "description": "Optional destination Vault ID to move items into before deleting" },
                    "remove_disk_files": { "type": "boolean", "default": false, "description": "Also delete the folder from disk with every file in it (defaults to false for safety, requires confirm: true)" },
                    "confirm": { "type": "boolean", "description": "Must be true to confirm permanent deletion when remove_disk_files is true" }
                },
                "required": ["vault_id"]
            }),
        },
        McpToolSpec {
            name: "set_playlist_cover",
            description: "Set a custom square cover image (PNG/JPEG/WebP, 256-4096px, <=5 MB, ratio <=1.5:1) for a playlist from a local image path.",
            schema: json!({
                "type": "object",
                "properties": {
                    "vault_id": { "type": "integer", "description": "Playlist/Vault ID" },
                    "image_path": { "type": "string", "description": "Absolute local path to PNG, JPEG, or WebP cover image" }
                },
                "required": ["vault_id", "image_path"]
            }),
        },
        McpToolSpec {
            name: "clear_playlist_cover",
            description: "Remove a playlist's custom cover image and revert to its default monogram tile.",
            schema: json!({
                "type": "object",
                "properties": {
                    "vault_id": { "type": "integer", "description": "Playlist/Vault ID" }
                },
                "required": ["vault_id"]
            }),
        },
        McpToolSpec {
            name: "list_categories",
            description: "List all UPPERCASE user-created categories (up to 100 maximum).",
            schema: json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        },
        McpToolSpec {
            name: "create_category",
            description: "Create a new UPPERCASE alphanumeric category (letters, numbers, spaces only; max 100 total).",
            schema: json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Category name (stored UPPERCASE)" }
                },
                "required": ["name"]
            }),
        },
        McpToolSpec {
            name: "rename_category",
            description: "Rename an existing UPPERCASE category (letters, numbers, spaces only; blocks duplicates).",
            schema: json!({
                "type": "object",
                "properties": {
                    "category_id": { "type": "integer", "description": "Category ID to rename" },
                    "new_name": { "type": "string", "description": "New UPPERCASE category name" }
                },
                "required": ["category_id", "new_name"]
            }),
        },
        McpToolSpec {
            name: "move_all_assets_between_categories",
            description: "Bulk-reassign all assets from one category to another category (or uncategorize when target_category_id is omitted).",
            schema: json!({
                "type": "object",
                "properties": {
                    "source_category_id": { "type": "integer", "description": "Source Category ID" },
                    "target_category_id": { "type": "integer", "description": "Optional destination Category ID (omit to clear category)" }
                },
                "required": ["source_category_id"]
            }),
        },
        McpToolSpec {
            name: "delete_category",
            description: "Delete a category, optionally transferring all assets to another category before removal.",
            schema: json!({
                "type": "object",
                "properties": {
                    "category_id": { "type": "integer", "description": "Category ID to delete" },
                    "transfer_to_category_id": { "type": "integer", "description": "Optional destination Category ID for existing items" }
                },
                "required": ["category_id"]
            }),
        },
        McpToolSpec {
            name: "list_assets",
            description: "Search and filter saved video (mp4, mkv, webm, mov) and audio (mp3, m4a, aac, flac, wav, ogg, opus) assets across DoClip, including any companion subtitle files.",
            schema: json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Filter by asset title, file name, or category name" },
                    "vault_id": { "type": "integer", "description": "Filter by playlist/Vault ID" },
                    "category_id": { "type": "integer", "description": "Filter by Category ID" },
                    "format": {
                        "type": "string",
                        "enum": ["mp4", "mkv", "webm", "mov", "mp3", "m4a", "aac", "flac", "wav", "ogg", "opus"],
                        "description": "Filter by media format"
                    },
                    "compressed": { "type": "boolean", "description": "Optional filter for FFmpeg-compressed assets (true/false)" }
                }
            }),
        },
        McpToolSpec {
            name: "upload_local_media",
            description: "Import and auto-compress a local video (.mp4/.mov/.mkv/.webm/.avi/.m4v/.flv/.wmv) or audio (.mp3/.wav/.m4a/.ogg/.flac/.aac/.opus) into a playlist (or lazily into exports/outros/ when vault_id is omitted), enforcing <= 3 h.",
            schema: json!({
                "type": "object",
                "properties": {
                    "file_path": { "type": "string", "description": "Absolute path to the local video or audio file" },
                    "custom_name": { "type": "string", "description": "Optional asset title/file stem (4-128 chars)" },
                    "vault_id": { "type": "integer", "description": "Optional destination playlist/Vault ID (omit to save in exports/outros/)" },
                    "category_id": { "type": "integer", "description": "Optional Category ID" }
                },
                "required": ["file_path"]
            }),
        },
        McpToolSpec {
            name: "compress_media",
            description: "Batch-compress uncompressed lossy video and audio assets via FFmpeg in one playlist (or the entire library when vault_id is omitted), skipping already-compressed and lossless (flac, wav) items.",
            schema: json!({
                "type": "object",
                "properties": {
                    "vault_id": { "type": "integer", "description": "Optional playlist/Vault ID (omit to compress entire library)" }
                }
            }),
        },
        McpToolSpec {
            name: "probe_media_url",
            description: "Inspect any supported video, audio, social, HLS/DASH stream, or public video webpage URL (31+ named sites + any video page; checks title, duration, resolution, available video qualities with estimated sizes, audio format size estimates, subtitles, and 3-hour ceiling) before downloading.",
            schema: json!({
                "type": "object",
                "properties": {
                    "platform": {
                        "type": "string",
                        "description": "Optional platform slug (e.g. youtube, vimeo, twitch, soundcloud, stream, web). Auto-detected from url when omitted."
                    },
                    "url": { "type": "string", "description": "Public video, audio, HLS/DASH manifest, or video webpage URL to inspect" }
                },
                "required": ["url"]
            }),
        },
        McpToolSpec {
            name: "download_media",
            description: "Download a video (mp4, mkv, webm, mov), audio (mp3, m4a, aac, flac, wav, ogg, opus), or companion subtitles from any of 31+ supported sites, HLS/DASH streams, or any public video webpage (max 3 h).",
            schema: json!({
                "type": "object",
                "properties": {
                    "platform": {
                        "type": "string",
                        "description": "Optional platform slug (auto-detected from url when omitted)"
                    },
                    "url": { "type": "string", "description": "Public video, audio, HLS/DASH manifest, or video webpage URL" },
                    "custom_name": { "type": "string", "description": "Unified asset name (4-128 chars, globally unique)" },
                    "format": {
                        "type": "string",
                        "enum": ["mp4", "mkv", "webm", "mov", "mp3", "m4a", "aac", "flac", "wav", "ogg", "opus"],
                        "default": "mp4"
                    },
                    "vault_id": { "type": "integer", "description": "Destination playlist/Vault ID" },
                    "category_id": { "type": "integer", "description": "Optional Category ID" },
                    "max_height": { "type": "integer", "description": "Optional maximum video height in pixels (e.g. 360, 480, 720, 1080, 1440, 2160)" },
                    "subtitle_lang": { "type": "string", "description": "Optional subtitle language code to save alongside the clip (e.g. 'en', 'pt')" },
                    "subtitle_format": {
                        "type": "string",
                        "enum": ["srt", "vtt", "ass", "ssa"],
                        "default": "srt",
                        "description": "Output subtitle format when subtitle_lang is provided"
                    },
                    "subtitle_auto": { "type": "boolean", "default": false, "description": "Whether to fetch auto-generated subtitles for subtitle_lang" },
                    "subtitles_only": { "type": "boolean", "default": false, "description": "When true, save only the requested subtitle track without video/audio" }
                },
                "required": ["url", "custom_name", "vault_id"]
            }),
        },
        McpToolSpec {
            name: "list_playlist",
            description: "Look at a YouTube playlist, the /playlists page of a channel, or a channel before downloading: title, owner, kind ('playlist' holds videos, 'playlists' holds playlists), the real count and up to 200 items. Downloads nothing.",
            schema: json!({
                "type": "object",
                "properties": {
                    "url": { "type": "string", "description": "YouTube playlist or channel URL" }
                },
                "required": ["url"]
            }),
        },
        McpToolSpec {
            name: "download_playlist",
            description: "Download every video of a YouTube playlist, or every playlist of a channel, into exports/<channel>/<playlist>/, in parallel and already compressed. Returns a job id at once and keeps working: then call get_download_job with wait_secs 45 again and again until state is 'finished' (or 'cancelled' or 'failed'), and report the failures to the user. Repeating the same request downloads only what is missing. One job at a time.",
            schema: json!({
                "type": "object",
                "properties": {
                    "url": { "type": "string", "description": "YouTube playlist, channel /playlists page or channel URL" },
                    "format": {
                        "type": "string",
                        "enum": ["mp4", "mkv", "webm", "mov", "mp3", "m4a", "aac", "flac", "wav", "ogg", "opus"],
                        "default": "mp3"
                    },
                    "parent_name": { "type": "string", "description": "Folder that holds the playlists (default: the channel name)" },
                    "category_id": { "type": "integer", "description": "Optional Category ID for every clip (no category is auto-created when omitted)" },
                    "parallel": { "type": "integer", "description": "Downloads at once, from 1 to the number of cores (default: all cores for audio, a quarter for video)" }
                },
                "required": ["url"]
            }),
        },
        McpToolSpec {
            name: "get_download_job",
            description: "Progress of a download_playlist job: state (listing, running, cancelling, finished, cancelled, failed), playlists and videos (total, done, skipped, copied, failed, unavailable), current names, each failure with title, URL and reason (first 50), bytes and seconds elapsed. With wait_secs it answers as soon as the job ends, or after that many seconds. While state is not finished, cancelled or failed, call it again.",
            schema: json!({
                "type": "object",
                "properties": {
                    "job_id": { "type": "integer", "description": "Job ID (default: the latest job)" },
                    "wait_secs": { "type": "integer", "minimum": 0, "maximum": 50, "default": 0 }
                }
            }),
        },
        McpToolSpec {
            name: "cancel_download_job",
            description: "Stop a download_playlist job from taking new videos. The downloads in progress finish first; what is missing comes with the same request later.",
            schema: json!({
                "type": "object",
                "properties": {
                    "job_id": { "type": "integer", "description": "Job ID (default: the latest job)" }
                }
            }),
        },
        McpToolSpec {
            name: "extract_audio_mp3",
            description: "Extract .mp3 audio from an existing video asset into <vault>/audio/ (blocks duplicate extraction).",
            schema: json!({
                "type": "object",
                "properties": {
                    "asset_id": { "type": "integer", "description": "Source video asset ID" }
                },
                "required": ["asset_id"]
            }),
        },
        McpToolSpec {
            name: "edit_video",
            description: "Trim and/or crop an existing video asset using FFmpeg and save the edited clip into a destination playlist.",
            schema: json!({
                "type": "object",
                "properties": {
                    "asset_id": { "type": "integer" },
                    "output_name": { "type": "string", "description": "Unique output name (4-128 chars)" },
                    "vault_id": { "type": "integer" },
                    "category_id": { "type": "integer" },
                    "start_secs": { "type": "number", "description": "Trim start in seconds (defaults to the beginning when only end_secs is given)" },
                    "end_secs": { "type": "number", "description": "Trim end in seconds (defaults to the end of the video when only start_secs is given)" },
                    "crop_x": { "type": "integer", "description": "Crop rectangle in pixels: pass crop_x, crop_y, crop_w and crop_h together" },
                    "crop_y": { "type": "integer" },
                    "crop_w": { "type": "integer" },
                    "crop_h": { "type": "integer" }
                },
                "required": ["asset_id", "output_name", "vault_id"]
            }),
        },
        McpToolSpec {
            name: "split_video_60s",
            description: "Automatically split a >1 min (<=3 h) video asset into numbered 60-second Reels clips.",
            schema: json!({
                "type": "object",
                "properties": {
                    "asset_id": { "type": "integer" },
                    "base_name": { "type": "string" },
                    "vault_id": { "type": "integer" },
                    "category_id": { "type": "integer" }
                },
                "required": ["asset_id", "base_name", "vault_id"]
            }),
        },
        McpToolSpec {
            name: "rename_or_move_asset",
            description: "Rename an asset (title == disk file name, 4-128 chars) and/or move it to another playlist or category.",
            schema: json!({
                "type": "object",
                "properties": {
                    "asset_id": { "type": "integer" },
                    "new_name": { "type": "string" },
                    "vault_id": { "type": "integer", "description": "Destination playlist/Vault ID (omit to keep the current one)" },
                    "category_id": { "type": ["integer", "null"], "description": "New Category ID (omit to keep the current category, null to clear it)" }
                },
                "required": ["asset_id", "new_name"]
            }),
        },
        McpToolSpec {
            name: "delete_asset",
            description: "Permanently delete a saved media asset from SQLite and disk (requires explicit confirm: true).",
            schema: json!({
                "type": "object",
                "properties": {
                    "asset_id": { "type": "integer", "description": "Asset ID to delete" },
                    "confirm": { "type": "boolean", "description": "Must be true to confirm permanent deletion" }
                },
                "required": ["asset_id", "confirm"]
            }),
        },
        McpToolSpec {
            name: "get_history",
            description: "Read the DoClip activity history log (creations, downloads, uploads, edits, splits, audio extractions, compressions, deletions).",
            schema: json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "default": 50 },
                    "action": { "type": "string", "description": "Optional action filter (e.g. download_completed, vault_created)" }
                }
            }),
        },
        McpToolSpec {
            name: "get_settings",
            description: "Read current DoClip preferences (language, theme, zoom, auto-upgrade, auto-logout), auto-detected monitor display profile, and installed media tool paths.",
            schema: json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        },
        McpToolSpec {
            name: "update_settings",
            description: "Update DoClip preferences (lang: en/pt/es, theme: dark/light, zoom_pct: 80..150, auto_upgrade, auto_logout_mins: 0/5/15/30/60, accent: green/blue/red/orange/mono/purple, error_reports).",
            schema: json!({
                "type": "object",
                "properties": {
                    "lang": { "type": "string", "enum": ["en", "pt", "es"] },
                    "theme": { "type": "string", "enum": ["dark", "light"] },
                    "zoom_pct": { "type": "integer", "minimum": 80, "maximum": 150 },
                    "auto_upgrade": { "type": "boolean" },
                    "auto_logout_mins": { "type": "integer", "enum": [0, 5, 15, 30, 60] },
                    "accent": { "type": "string", "enum": ["green", "blue", "red", "orange", "mono", "purple"] },
                    "error_reports": { "type": "boolean", "description": "Automatic error reports to GitHub issues" }
                }
            }),
        },
    ]
}

fn build_settings_payload(backend: &DesktopBackend) -> Result<Value, String> {
    let prefs = backend.load_prefs()?;
    let tools = backend.discover_tools();
    let monitor = detect_primary_monitor();
    let profile = monitor.to_display_profile();
    Ok(json!({
        "prefs": {
            "lang": prefs.lang,
            "theme": prefs.theme,
            "zoom_pct": prefs.zoom_pct,
            "fullscreen": prefs.fullscreen,
            "side_min": prefs.side_min,
            "auto_upgrade": prefs.auto_upgrade,
            "auto_logout_mins": prefs.auto_logout_mins,
            "accent": prefs.accent,
            "setup_completed": prefs.setup_completed,
            "error_reports": prefs.error_reports,
        },
        "display_profile": {
            "screen_width": monitor.screen_width,
            "screen_height": monitor.screen_height,
            "work_width": monitor.work_width,
            "work_height": monitor.work_height,
            "tier": profile.tier.label(),
            "ultrawide": profile.ultrawide,
            "base_font_px": profile.base_font_px,
            "sidebar_w": profile.sidebar_w,
            "library_rail_w": profile.library_rail_w,
            "library_preview_w": profile.library_preview_w,
        },
        "tools": {
            "yt_dlp": tools.yt_dlp.map(|p| p.display().to_string()),
            "ffmpeg": tools.ffmpeg.map(|p| p.display().to_string()),
            "ffprobe": tools.ffprobe.map(|p| p.display().to_string()),
            "cookies_configured": !prefs.yt_dlp_cookies_file.is_empty() || !prefs.yt_dlp_cookies_browser.is_empty(),
        },
        "paths": {
            "exports_dir": backend.default_vault_root().display().to_string(),
            "uploads_dir": backend.uploads_dir().display().to_string(),
            "db_path": backend.db_path().display().to_string(),
        }
    }))
}

fn build_stats_payload(backend: &DesktopBackend) -> Result<Value, String> {
    let snap = backend.load_snapshot()?;
    let total_assets = snap.assets.len();
    let mp4_count = snap.assets.iter().filter(|a| a.is_video()).count();
    let mp3_count = snap.assets.iter().filter(|a| a.is_audio()).count();
    let compressed_count = snap.assets.iter().filter(|a| a.compressed).count();
    let uncompressed_count = total_assets.saturating_sub(compressed_count);
    let covers_count = snap
        .vaults
        .iter()
        .filter(|v| !v.cover_image_path.is_empty())
        .count();
    let total_duration_secs: f64 = snap.assets.iter().map(|a| a.duration_secs.max(0.0)).sum();
    Ok(json!({
        "playlists_count": snap.vaults.len(),
        "playlists_with_cover": covers_count,
        "categories_count": snap.categories.len(),
        "assets_total": total_assets,
        "videos_mp4": mp4_count,
        "audios_mp3": mp3_count,
        "compressed_count": compressed_count,
        "uncompressed_count": uncompressed_count,
        "total_duration_secs": total_duration_secs,
        "total_duration_formatted": format_duration(total_duration_secs),
        "total_size_bytes": snap.total_size_bytes,
        "total_size_formatted": format_bytes(snap.total_size_bytes),
    }))
}

/// Handles a single JSON-RPC 2.0 MCP request against `DesktopBackend`.
/// Returns `None` for notifications that require no response.
#[must_use]
pub fn handle_jsonrpc_request(backend: &DesktopBackend, req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    if method.starts_with("notifications/") && id.is_none() {
        return None;
    }

    let id_val = id.unwrap_or(Value::Null);

    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false }
                },
                "serverInfo": {
                    "name": "doclip-mcp",
                    "version": crate::VERSION
                }
            }
        })),
        "ping" => Some(json!({ "jsonrpc": "2.0", "id": id_val, "result": {} })),
        "tools/list" => {
            let tools: Vec<Value> = tool_specs()
                .into_iter()
                .map(|t| {
                    json!({
                        "name": t.name,
                        "description": t.description,
                        "inputSchema": t.schema
                    })
                })
                .collect();
            Some(json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": { "tools": tools }
            }))
        }
        "resources/list" => {
            let resources: Vec<Value> = MCP_RESOURCES
                .iter()
                .map(|r| {
                    json!({
                        "uri": r.uri,
                        "name": r.name,
                        "description": r.description,
                        "mimeType": "application/json"
                    })
                })
                .collect();
            Some(json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": { "resources": resources }
            }))
        }
        "resources/read" => {
            let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
            let text = match uri {
                "doclip://snapshot" => match backend.load_snapshot() {
                    Ok(snap) => serde_json::to_string_pretty(&snap).unwrap_or_default(),
                    Err(e) => format!("{{\"error\": \"{e}\"}}"),
                },
                "doclip://history" => match backend.list_history(100, None) {
                    Ok(items) => serde_json::to_string_pretty(&items).unwrap_or_default(),
                    Err(e) => format!("{{\"error\": \"{e}\"}}"),
                },
                "doclip://settings" => match build_settings_payload(backend) {
                    Ok(val) => serde_json::to_string_pretty(&val).unwrap_or_default(),
                    Err(e) => format!("{{\"error\": \"{e}\"}}"),
                },
                "doclip://stats" => match build_stats_payload(backend) {
                    Ok(val) => serde_json::to_string_pretty(&val).unwrap_or_default(),
                    Err(e) => format!("{{\"error\": \"{e}\"}}"),
                },
                _ => {
                    return Some(json!({
                        "jsonrpc": "2.0",
                        "id": id_val,
                        "error": { "code": -32602, "message": format!("Unknown resource URI: {uri}") }
                    }));
                }
            };
            Some(json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": {
                    "contents": [{ "uri": uri, "mimeType": "application/json", "text": text }]
                }
            }))
        }
        "tools/call" => {
            let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match execute_tool(backend, tool_name, &args) {
                Ok(val) => {
                    let pretty =
                        serde_json::to_string_pretty(&val).unwrap_or_else(|_| val.to_string());
                    Some(json!({
                        "jsonrpc": "2.0",
                        "id": id_val,
                        "result": {
                            "content": [{ "type": "text", "text": pretty }],
                            "isError": false
                        }
                    }))
                }
                Err(err) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "content": [{ "type": "text", "text": err }],
                        "isError": true
                    }
                })),
            }
        }
        _ => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "error": { "code": -32601, "message": format!("Method not found: {method}") }
        })),
    }
}

/// Reads an optional tool argument. Absent and `null` mean "not given"; any other type is an error,
/// because treating it as "not given" makes a call wider than what was asked (a transfer is skipped,
/// a filter by playlist becomes the whole library).
fn opt_arg<'a, T>(
    args: &'a Value,
    key: &str,
    expected: &str,
    read: impl FnOnce(&'a Value) -> Option<T>,
) -> Result<Option<T>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => read(value)
            .map(Some)
            .ok_or_else(|| format!("Argument '{key}' must be {expected}.")),
    }
}

/// Some clients send every number as a float, so `5.0` is the integer 5.
fn integer(value: &Value) -> Option<i64> {
    /// Above this an `f64` can no longer hold every integer.
    const MAX_EXACT: f64 = 9_007_199_254_740_992.0;
    value.as_i64().or_else(|| {
        value
            .as_f64()
            .filter(|number| number.fract() == 0.0 && number.abs() <= MAX_EXACT)
            .map(|number| number as i64)
    })
}

fn opt_i64(args: &Value, key: &str) -> Result<Option<i64>, String> {
    opt_arg(args, key, "an integer", integer)
}

fn opt_u32(args: &Value, key: &str) -> Result<Option<u32>, String> {
    opt_arg(args, key, "a non-negative integer", |value| {
        integer(value).and_then(|number| u32::try_from(number).ok())
    })
}

fn opt_f64(args: &Value, key: &str) -> Result<Option<f64>, String> {
    opt_arg(args, key, "a number", Value::as_f64)
}

fn opt_bool(args: &Value, key: &str) -> Result<Option<bool>, String> {
    opt_arg(args, key, "true or false", Value::as_bool)
}

fn opt_str<'a>(args: &'a Value, key: &str) -> Result<Option<&'a str>, String> {
    opt_arg(args, key, "a string", Value::as_str)
}

/// An ignored argument is as bad as one of the wrong type: `vaultId` instead of `vault_id` would run
/// the tool on the whole library.
fn refuse_unknown_arguments(tool: &McpToolSpec, args: &Value) -> Result<(), String> {
    let (Some(given), Some(accepted)) = (args.as_object(), tool.schema["properties"].as_object())
    else {
        return Ok(());
    };
    let Some(unknown) = given.keys().find(|key| !accepted.contains_key(*key)) else {
        return Ok(());
    };
    let names = accepted
        .keys()
        .map(|key| format!("'{key}'"))
        .collect::<Vec<_>>()
        .join(", ");
    Err(if names.is_empty() {
        format!(
            "Unknown argument '{unknown}': '{}' takes no arguments.",
            tool.name
        )
    } else {
        format!(
            "Unknown argument '{unknown}'. '{}' accepts: {names}.",
            tool.name
        )
    })
}

fn missing(key: &str) -> String {
    format!("Missing required argument '{key}'.")
}

fn req_i64(args: &Value, key: &str) -> Result<i64, String> {
    opt_i64(args, key)?.ok_or_else(|| missing(key))
}

fn req_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    opt_str(args, key)?.ok_or_else(|| missing(key))
}

/// A missing `start_secs` is the beginning of the video and a missing `end_secs` is its end.
fn trim_from_args(args: &Value, source_duration_secs: f64) -> Result<Option<TrimRange>, String> {
    match (opt_f64(args, "start_secs")?, opt_f64(args, "end_secs")?) {
        (None, None) => Ok(None),
        (start, end) => TrimRange::try_new(
            start.unwrap_or(0.0),
            end.unwrap_or(source_duration_secs),
            source_duration_secs,
        )
        .map(Some),
    }
}

fn crop_from_args(
    args: &Value,
    source_width: u32,
    source_height: u32,
) -> Result<Option<CropRect>, String> {
    match (
        opt_u32(args, "crop_x")?,
        opt_u32(args, "crop_y")?,
        opt_u32(args, "crop_w")?,
        opt_u32(args, "crop_h")?,
    ) {
        (None, None, None, None) => Ok(None),
        (Some(x), Some(y), Some(width), Some(height)) => CropRect::try_new(
            x,
            y,
            width,
            height,
            (source_width > 0).then_some(source_width),
            (source_height > 0).then_some(source_height),
        )
        .map(Some),
        _ => Err("A crop needs all of 'crop_x', 'crop_y', 'crop_w' and 'crop_h'.".into()),
    }
}

/// Longest wait of `get_download_job`: clients give up on calls of about a minute.
const MAX_WAIT_SECS: u32 = 50;
/// Items `list_playlist` shows; the reply says how many there are.
const MAX_LISTED_ITEMS: usize = 200;

fn opt_job_id(args: &Value) -> Result<Option<u64>, String> {
    opt_arg(args, "job_id", "a positive integer", |value| {
        integer(value).and_then(|number| u64::try_from(number).ok())
    })
}

fn listing_payload(listing: &Collection) -> Value {
    let (kind, count, items): (_, _, Vec<Value>) = match &listing.items {
        CollectionItems::Videos(videos) => (
            "playlist",
            videos.len(),
            videos
                .iter()
                .take(MAX_LISTED_ITEMS)
                .map(|video| {
                    json!({
                        "id": video.id,
                        "url": video.url,
                        "title": video.title,
                        "duration_secs": video.duration_secs,
                        "live": video.is_live,
                    })
                })
                .collect(),
        ),
        CollectionItems::Playlists(playlists) => (
            "playlists",
            playlists.len(),
            playlists
                .iter()
                .take(MAX_LISTED_ITEMS)
                .map(|playlist| json!({ "title": playlist.title, "url": playlist.url }))
                .collect(),
        ),
    };
    json!({
        "title": listing.title,
        "owner": listing.owner,
        "kind": kind,
        "count": count,
        "unavailable": listing.unavailable,
        "items": items,
    })
}

#[allow(clippy::too_many_lines)]
fn execute_tool(backend: &DesktopBackend, name: &str, args: &Value) -> Result<Value, String> {
    if !args.is_object() && !args.is_null() {
        return Err("Tool arguments must be a JSON object.".into());
    }
    if let Some(tool) = tool_specs().iter().find(|tool| tool.name == name) {
        refuse_unknown_arguments(tool, args)?;
    }
    match name {
        "list_vaults" => {
            let snap = backend.load_snapshot()?;
            Ok(json!({
                "count": snap.vaults.len(),
                "total_size_bytes": snap.total_size_bytes,
                "total_size_formatted": format_bytes(snap.total_size_bytes),
                "vaults": snap.vaults
            }))
        }
        "create_vault" => {
            let vname = req_str(args, "name")?;
            let parent_id = opt_i64(args, "parent_vault_id")?;
            let desc = opt_str(args, "description")?.unwrap_or("");
            let created = backend.create_vault_in_parent(vname, parent_id, desc)?;
            Ok(json!({ "vault": created }))
        }
        "rename_vault" => {
            let vault_id = req_i64(args, "vault_id")?;
            let new_name = req_str(args, "new_name")?;
            let snap = backend.load_snapshot()?;
            let existing = snap
                .vaults
                .into_iter()
                .find(|v| v.id == vault_id)
                .ok_or_else(|| format!("Playlist/Vault #{vault_id} not found."))?;
            let desc = opt_str(args, "description")?.unwrap_or(&existing.description);
            backend.update_vault(vault_id, new_name, None, desc)?;
            let updated = backend
                .load_snapshot()?
                .vaults
                .into_iter()
                .find(|v| v.id == vault_id);
            Ok(json!({ "ok": true, "vault": updated }))
        }
        "move_all_assets_between_vaults" => {
            let source_id = req_i64(args, "source_vault_id")?;
            let target_id = req_i64(args, "target_vault_id")?;
            let moved = backend.move_all_assets_between_vaults(source_id, target_id)?;
            Ok(json!({
                "ok": true,
                "moved_count": moved,
                "source_vault_id": source_id,
                "target_vault_id": target_id
            }))
        }
        "delete_vault" => {
            let vault_id = req_i64(args, "vault_id")?;
            let transfer_to = opt_i64(args, "transfer_to_vault_id")?;
            let remove_disk = opt_bool(args, "remove_disk_files")?.unwrap_or(false);
            if remove_disk && !opt_bool(args, "confirm")?.unwrap_or(false) {
                return Err(
                    "Deletion blocked: pass confirm: true to permanently delete the playlist folder from disk."
                        .into(),
                );
            }
            let mode = if remove_disk {
                VaultDeleteMode::AlsoRemoveDiskFiles
            } else {
                VaultDeleteMode::DatabaseOnly
            };
            let transferred = backend.delete_vault_with_transfer(vault_id, transfer_to, mode)?;
            Ok(json!({
                "ok": true,
                "deleted_vault_id": vault_id,
                "transferred_count": transferred,
                "removed_disk_files": remove_disk
            }))
        }
        "set_playlist_cover" => {
            let vault_id = req_i64(args, "vault_id")?;
            let image_path = req_str(args, "image_path")?;
            let saved = backend.set_vault_cover_from_file(vault_id, Path::new(image_path))?;
            Ok(json!({ "ok": true, "vault_id": vault_id, "cover_image_path": saved }))
        }
        "clear_playlist_cover" => {
            let vault_id = req_i64(args, "vault_id")?;
            backend.clear_vault_cover(vault_id)?;
            Ok(json!({ "ok": true, "vault_id": vault_id }))
        }
        "list_categories" => {
            let snap = backend.load_snapshot()?;
            Ok(json!({ "count": snap.categories.len(), "categories": snap.categories }))
        }
        "create_category" => {
            let cname = req_str(args, "name")?;
            let created = backend.create_category(cname)?;
            Ok(json!({ "category": created }))
        }
        "rename_category" => {
            let category_id = req_i64(args, "category_id")?;
            let new_name = req_str(args, "new_name")?;
            let updated = backend.update_category(category_id, new_name)?;
            Ok(json!({ "ok": true, "category": updated }))
        }
        "move_all_assets_between_categories" => {
            let source_id = req_i64(args, "source_category_id")?;
            let target_id = opt_i64(args, "target_category_id")?;
            let moved = backend.move_all_assets_between_categories(source_id, target_id)?;
            Ok(json!({
                "ok": true,
                "moved_count": moved,
                "source_category_id": source_id,
                "target_category_id": target_id
            }))
        }
        "delete_category" => {
            let category_id = req_i64(args, "category_id")?;
            let transfer_to = opt_i64(args, "transfer_to_category_id")?;
            let reassigned = backend.delete_category(category_id, transfer_to)?;
            Ok(json!({
                "ok": true,
                "deleted_category_id": category_id,
                "reassigned_count": reassigned
            }))
        }
        "list_assets" => {
            let snap = backend.load_snapshot()?;
            let q = opt_str(args, "query")?.unwrap_or("").trim().to_lowercase();
            let vid = opt_i64(args, "vault_id")?;
            let cid = opt_i64(args, "category_id")?;
            let fmt = opt_str(args, "format")?;
            let compressed = opt_bool(args, "compressed")?;

            let filtered: Vec<Value> = snap
                .assets
                .into_iter()
                .filter(|a| {
                    if let Some(v) = vid
                        && a.vault_id != v
                    {
                        return false;
                    }
                    if let Some(c) = cid
                        && a.category_id != Some(c)
                    {
                        return false;
                    }
                    if let Some(f) = fmt
                        && !a.format.eq_ignore_ascii_case(f)
                    {
                        return false;
                    }
                    if let Some(comp) = compressed
                        && a.compressed != comp
                    {
                        return false;
                    }
                    q.is_empty()
                        || a.title.to_lowercase().contains(&q)
                        || a.file_name.to_lowercase().contains(&q)
                        || a.category_name.to_lowercase().contains(&q)
                })
                .map(|a| {
                    let subtitles = media::list_clip_subtitles(Path::new(&a.file_path));
                    let mut obj = serde_json::to_value(&a).unwrap_or_else(|_| json!({}));
                    if let Some(map) = obj.as_object_mut() {
                        map.insert("subtitles".into(), json!(subtitles));
                    }
                    obj
                })
                .collect();
            Ok(json!({ "count": filtered.len(), "assets": filtered }))
        }
        "upload_local_media" => {
            let file_path = req_str(args, "file_path")?;
            let custom_name = opt_str(args, "custom_name")?;
            let vault_id = opt_i64(args, "vault_id")?;
            let category_id = opt_i64(args, "category_id")?;
            let asset = backend.import_local_media(
                Path::new(file_path),
                custom_name,
                vault_id,
                category_id,
            )?;
            Ok(json!({ "asset": asset }))
        }
        "compress_media" => {
            let vault_id = opt_i64(args, "vault_id")?;
            let summary = backend.compress_uncompressed_assets(vault_id)?;
            Ok(json!({
                "compressed_count": summary.compressed_count,
                "skipped_already_compressed": summary.skipped_already_compressed,
                "failed_count": summary.failed_count,
                "saved_bytes": summary.saved_bytes,
                "saved_formatted": format_bytes(summary.saved_bytes),
            }))
        }
        "probe_media_url" => {
            let url = req_str(args, "url")?;
            let platform = match opt_str(args, "platform")? {
                Some(raw) => raw.parse::<MediaPlatform>()?,
                None => MediaPlatform::detect_from_url(url)
                    .ok_or_else(|| "URL is not a supported public media link.".to_string())?,
            };
            let info = backend.probe_remote_url(platform, url)?;
            let audio_sizes: serde_json::Map<String, Value> = DownloadFormat::ALL_AUDIO
                .into_iter()
                .filter_map(|fmt| {
                    let bytes = estimate_audio_size_bytes(info.duration_secs, fmt)?;
                    Some((
                        fmt.extension().to_string(),
                        json!({
                            "estimated_bytes": bytes,
                            "estimated_formatted": format_bytes(bytes),
                        }),
                    ))
                })
                .collect();
            Ok(json!({
                "platform": platform.as_str(),
                "platform_name": platform.display_name(),
                "title": info.title,
                "uploader": info.uploader,
                "duration_secs": info.duration_secs,
                "duration_formatted": format_duration(info.duration_secs),
                "width": info.width,
                "height": info.height,
                "thumbnail_url": info.thumbnail_url,
                "local_thumbnail": info.local_thumbnail.map(|p| p.display().to_string()),
                "available_qualities": info.available_qualities,
                "estimated_audio_sizes": audio_sizes,
                "subtitles": info.subtitles,
                "within_duration_limit": info.duration_secs <= MAX_DURATION_SECS
            }))
        }
        "download_media" => {
            let url = req_str(args, "url")?;
            let platform = match opt_str(args, "platform")? {
                Some(raw) => raw.parse::<MediaPlatform>()?,
                None => MediaPlatform::detect_from_url(url)
                    .ok_or_else(|| "URL is not a supported public media link.".to_string())?,
            };
            let custom_name = req_str(args, "custom_name")?;
            let format: DownloadFormat = opt_str(args, "format")?.unwrap_or("mp4").parse()?;
            let vault_id = req_i64(args, "vault_id")?;
            let category_id = opt_i64(args, "category_id")?;
            let max_height = opt_u32(args, "max_height")?;
            if max_height == Some(0) {
                return Err("Argument 'max_height' must be a positive integer.".into());
            }
            let subtitle_lang = opt_str(args, "subtitle_lang")?.map(str::to_string);
            let subtitle_format = opt_str(args, "subtitle_format")?
                .map(str::parse::<SubtitleFormat>)
                .transpose()?;
            let subtitle_auto = opt_bool(args, "subtitle_auto")?.unwrap_or(false);
            let subtitles_only = opt_bool(args, "subtitles_only")?.unwrap_or(false);
            let options = DownloadOptions {
                max_height: if format.is_video() { max_height } else { None },
                subtitle_lang,
                subtitle_format,
                subtitle_auto,
                subtitles_only,
                cancel: None,
                ..DownloadOptions::default()
            };
            match backend.download_media_cancellable(
                platform,
                url,
                custom_name,
                format,
                vault_id,
                category_id,
                None,
                options,
                |_| {},
            )? {
                DownloadOutcome::Asset { asset, subtitles } => Ok(json!({
                    "asset": asset,
                    "subtitles": subtitles,
                })),
                DownloadOutcome::SubtitlesOnly { subtitles } => Ok(json!({
                    "subtitles_only": true,
                    "subtitles": subtitles,
                })),
            }
        }
        "list_playlist" => {
            let url = req_str(args, "url")?;
            let listing = media::list_collection(&backend.discover_tools(), url)?;
            Ok(listing_payload(&listing))
        }
        "download_playlist" => {
            let format: DownloadFormat = opt_str(args, "format")?.unwrap_or("mp3").parse()?;
            let request = JobRequest {
                url: req_str(args, "url")?.to_string(),
                format,
                parent_name: opt_str(args, "parent_name")?.map(str::to_string),
                category_id: opt_i64(args, "category_id")?,
                parallel: opt_u32(args, "parallel")?
                    .map(|n| usize::try_from(n).unwrap_or(usize::MAX)),
                items: None,
                throttle_pause: THROTTLE_PAUSE,
            };
            Ok(json!(playlist_jobs::start(backend, request)?))
        }
        "get_download_job" => {
            let wait = opt_u32(args, "wait_secs")?.unwrap_or(0).min(MAX_WAIT_SECS);
            let status = backend
                .playlist_jobs()
                .status(opt_job_id(args)?, Duration::from_secs(u64::from(wait)))?;
            Ok(json!(status))
        }
        "cancel_download_job" => {
            let status = backend.playlist_jobs().cancel(opt_job_id(args)?)?;
            Ok(json!({ "job_id": status.job_id, "state": status.state }))
        }
        "extract_audio_mp3" => {
            let asset_id = req_i64(args, "asset_id")?;
            let audio = backend.extract_asset_audio_mp3(asset_id)?;
            Ok(json!({ "asset": audio }))
        }
        "edit_video" => {
            let asset_id = req_i64(args, "asset_id")?;
            let output_name = req_str(args, "output_name")?;
            let vault_id = req_i64(args, "vault_id")?;
            let category_id = opt_i64(args, "category_id")?;

            let snap = backend.load_snapshot()?;
            let src = snap
                .assets
                .into_iter()
                .find(|a| a.id == asset_id)
                .ok_or_else(|| format!("Asset #{asset_id} not found."))?;
            let trim = trim_from_args(args, src.duration_secs)?;
            let crop = crop_from_args(args, src.width, src.height)?;
            let edited = backend.edit_video(
                PathBuf::from(src.file_path),
                output_name.to_string(),
                vault_id,
                category_id,
                trim,
                crop,
            )?;
            Ok(json!({ "asset": edited }))
        }
        "split_video_60s" => {
            let asset_id = req_i64(args, "asset_id")?;
            let base_name = req_str(args, "base_name")?;
            let vault_id = req_i64(args, "vault_id")?;
            let category_id = opt_i64(args, "category_id")?;
            let snap = backend.load_snapshot()?;
            let src = snap
                .assets
                .into_iter()
                .find(|a| a.id == asset_id)
                .ok_or_else(|| format!("Asset #{asset_id} not found."))?;
            let parts = backend.split_video_60s(
                PathBuf::from(src.file_path),
                base_name.to_string(),
                vault_id,
                category_id,
                None,
            )?;
            Ok(json!({ "count": parts.len(), "parts": parts }))
        }
        "rename_or_move_asset" => {
            let asset_id = req_i64(args, "asset_id")?;
            let new_name = req_str(args, "new_name")?;
            let vault_id = opt_i64(args, "vault_id")?;
            let category_id = match args.get("category_id") {
                Some(_) => opt_i64(args, "category_id")?,
                None => {
                    backend
                        .load_snapshot()?
                        .assets
                        .into_iter()
                        .find(|a| a.id == asset_id)
                        .ok_or_else(|| format!("Asset #{asset_id} not found."))?
                        .category_id
                }
            };
            backend.edit_asset_full(asset_id, new_name, Some(new_name), category_id, vault_id)?;
            Ok(json!({ "ok": true, "asset_id": asset_id, "new_name": new_name }))
        }
        "delete_asset" => {
            let asset_id = req_i64(args, "asset_id")?;
            let confirmed = opt_bool(args, "confirm")?.unwrap_or(false);
            if !confirmed {
                return Err(
                    "Deletion blocked: pass confirm: true to permanently delete an asset.".into(),
                );
            }
            backend.delete_asset(asset_id)?;
            Ok(json!({ "ok": true, "deleted_asset_id": asset_id }))
        }
        "get_history" => {
            let limit = opt_u32(args, "limit")?
                .map_or(50, |limit| usize::try_from(limit).unwrap_or(usize::MAX));
            let action = opt_str(args, "action")?;
            let entries = backend.list_history(limit, action)?;
            Ok(json!({ "count": entries.len(), "history": entries }))
        }
        "get_settings" => build_settings_payload(backend),
        "update_settings" => {
            let mut prefs = backend.load_prefs()?;
            if let Some(lang) = opt_str(args, "lang")? {
                match lang {
                    "en" | "pt" | "es" => prefs.lang = lang.to_string(),
                    other => {
                        return Err(format!(
                            "Unsupported language '{other}'. Use 'en', 'pt', or 'es'."
                        ));
                    }
                }
            }
            if let Some(theme) = opt_str(args, "theme")? {
                match theme {
                    "dark" | "light" => prefs.theme = theme.to_string(),
                    other => {
                        return Err(format!(
                            "Unsupported theme '{other}'. Use 'dark' or 'light'."
                        ));
                    }
                }
            }
            if let Some(zoom) = opt_u32(args, "zoom_pct")? {
                prefs.zoom_pct = normalize_zoom_pct(u16::try_from(zoom).unwrap_or(u16::MAX));
            }
            if let Some(auto_upgrade) = opt_bool(args, "auto_upgrade")? {
                prefs.auto_upgrade = auto_upgrade;
            }
            if let Some(mins) = opt_u32(args, "auto_logout_mins")? {
                prefs.auto_logout_mins = normalize_auto_logout_mins(mins);
            }
            if let Some(code) = opt_str(args, "accent")? {
                prefs.accent = AccentColor::parse(code).ok_or_else(|| {
                    format!(
                        "Unsupported accent '{code}'. Use 'green', 'blue', 'red', 'orange', 'mono', or 'purple'."
                    )
                })?;
            }
            if let Some(error_reports) = opt_bool(args, "error_reports")? {
                prefs.error_reports = error_reports;
            }
            backend.save_prefs(&prefs)?;
            build_settings_payload(backend)
        }
        _ => Err(format!("Unknown MCP tool: '{name}'")),
    }
}

/// Runs the MCP server over standard input/output (`doclip-desktop.exe --mcp`).
pub fn run_stdio_server(backend: DesktopBackend) {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(trimmed) {
            Ok(req) => handle_jsonrpc_request(&backend, &req),
            Err(err) => Some(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("Parse error: {err}") }
            })),
        };
        if let Some(resp) = response
            && let Ok(serialized) = serde_json::to_string(&resp)
        {
            let _ = writeln!(stdout, "{serialized}");
            let _ = stdout.flush();
        }
    }
    // The assistant is gone. A download cut in half would stay behind as a broken file.
    backend.playlist_jobs().cancel_and_wait();
}

/// Local HTTP JSON-RPC 2.0 MCP server (`http://127.0.0.1:<port>/mcp`) controllable from the Desktop UI.
pub struct McpHttpServer {
    port: u16,
    stop_flag: Arc<AtomicBool>,
}

impl McpHttpServer {
    /// Starts listening on `127.0.0.1:<port>` on a background thread.
    ///
    /// # Errors
    /// Returns an error if the TCP port is already in use or cannot be bound.
    pub fn start(backend: DesktopBackend, port: u16) -> Result<Self, String> {
        let listener = TcpListener::bind(("127.0.0.1", port))
            .map_err(|err| format!("Failed to bind MCP HTTP server on 127.0.0.1:{port}: {err}"))?;
        let _ = listener.set_nonblocking(true);

        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop_flag);

        std::thread::Builder::new()
            .name("doclip-mcp-http".into())
            .spawn(move || {
                while !stop_bg.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let b = backend.clone();
                            std::thread::spawn(move || handle_http_connection(stream, &b));
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(50));
                        }
                        Err(_) => break,
                    }
                }
            })
            .map_err(|err| format!("Failed to spawn MCP server thread: {err}"))?;

        Ok(Self { port, stop_flag })
    }

    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }

    #[must_use]
    pub fn endpoint_url(&self) -> String {
        format!("http://127.0.0.1:{}/mcp", self.port)
    }

    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

impl Drop for McpHttpServer {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

/// Limits for the request line plus headers. Real MCP clients send well under 2 KiB.
const MAX_HEAD_BYTES: u64 = 16 * 1024;
const MAX_HEADERS: usize = 100;
/// How much of a refused request is read and thrown away before closing the connection.
const MAX_DISCARDED_BYTES: u64 = 1024 * 1024;

fn handle_http_connection(mut stream: TcpStream, backend: &DesktopBackend) {
    // On Windows an accepted socket inherits the listener's non-blocking mode, which cancels the
    // read timeout and fails every request whose body arrives after the headers.
    if stream.set_nonblocking(false).is_err() {
        return;
    }
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (Ok(address), Ok(read_half)) = (stream.local_addr(), stream.try_clone()) else {
        return;
    };
    let mut reader = BufReader::new(read_half);
    let (status, body) = respond(&mut reader, address.port(), backend);
    write_http_json(&mut stream, status, &body);
    // Closing with unread input resets the connection, and the client would lose the reply.
    let _ = stream.shutdown(Shutdown::Write);
    let _ = std::io::copy(&mut reader.take(MAX_DISCARDED_BYTES), &mut std::io::sink());
}

struct RequestHead {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
}

impl RequestHead {
    /// Reads the request line and headers, or returns the HTTP status that refuses them.
    fn read(reader: impl BufRead) -> Result<Self, &'static str> {
        const MALFORMED: &str = "400 Bad Request";
        const TOO_LARGE: &str = "431 Request Header Fields Too Large";

        let mut reader = reader.take(MAX_HEAD_BYTES);
        let mut next_line = || {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(_) if line.ends_with('\n') => Ok(line),
                Ok(_) if reader.limit() == 0 => Err(TOO_LARGE),
                _ => Err(MALFORMED),
            }
        };

        let request_line = next_line()?;
        let mut parts = request_line.split_whitespace();
        let (Some(method), Some(path)) = (parts.next(), parts.next()) else {
            return Err(MALFORMED);
        };
        let mut headers = Vec::new();
        loop {
            let line = next_line()?;
            if line.trim().is_empty() {
                break;
            }
            if headers.len() == MAX_HEADERS {
                return Err(TOO_LARGE);
            }
            let (name, value) = line.split_once(':').ok_or(MALFORMED)?;
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
        }
        Ok(Self {
            method: method.to_string(),
            path: path.to_string(),
            headers,
        })
    }

    /// `name` in lower case.
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Browsers send `Origin` with every cross-site POST. A page that points its own domain at
    /// 127.0.0.1 (DNS rebinding) is same-site for the browser, but still sends its domain as `Host`.
    fn is_from_local_program(&self, port: u16) -> bool {
        let is_local_host = self.header("host").is_some_and(|host| {
            ["127.0.0.1", "localhost", "[::1]"]
                .iter()
                .any(|name| host.eq_ignore_ascii_case(&format!("{name}:{port}")))
        });
        is_local_host && self.header("origin").is_none()
    }

    fn has_json_body(&self) -> bool {
        self.header("content-type")
            .and_then(|value| value.split(';').next())
            .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case("application/json"))
    }
}

fn error_body(message: &str) -> String {
    json!({ "error": message }).to_string()
}

/// Reads one HTTP request and returns the status line and JSON body of its reply.
fn respond(
    reader: &mut impl BufRead,
    port: u16,
    backend: &DesktopBackend,
) -> (&'static str, String) {
    let head = match RequestHead::read(&mut *reader) {
        Ok(head) => head,
        Err(status) => return (status, error_body("Invalid request headers")),
    };
    if !head.is_from_local_program(port) {
        return (
            "403 Forbidden",
            error_body("Only programs on this computer can use this server, not web pages"),
        );
    }

    if head.method == "GET" && head.path == "/health" {
        let body = json!({
            "status": "ok",
            "server": "doclip-mcp",
            "version": crate::VERSION,
            "protocolVersion": MCP_PROTOCOL_VERSION,
            "tools": tool_specs().len(),
            "resources": MCP_RESOURCES.len()
        });
        return ("200 OK", body.to_string());
    }

    let is_endpoint = head.path == "/mcp" || head.path == "/";
    if is_endpoint && head.method != "POST" {
        // What the MCP transport asks for from a server without an event stream: clients try GET.
        return (
            "405 Method Not Allowed",
            error_body("Use POST: this server has no event stream"),
        );
    }
    if !is_endpoint {
        return (
            "404 Not Found",
            error_body("Use POST /mcp for JSON-RPC 2.0 or GET /health"),
        );
    }
    if !head.has_json_body() {
        return (
            "415 Unsupported Media Type",
            error_body("Send the request with Content-Type: application/json"),
        );
    }

    let content_length: usize = head
        .header("content-length")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let mut body_buf = vec![0u8; content_length.min(4 * 1024 * 1024)];
    if reader.read_exact(&mut body_buf).is_err() {
        return ("400 Bad Request", error_body("Incomplete body"));
    }

    let reply = match serde_json::from_slice::<Value>(&body_buf) {
        Ok(req) => match handle_jsonrpc_request(backend, &req) {
            Some(reply) => reply,
            None => return ("202 Accepted", String::new()),
        },
        Err(err) => json!({
            "jsonrpc": "2.0",
            "id": Value::Null,
            "error": { "code": -32700, "message": format!("Invalid JSON: {err}") }
        }),
    };
    ("200 OK", reply.to_string())
}

fn write_http_json(stream: &mut TcpStream, status: &str, body: &str) {
    let allow = if status.starts_with("405") {
        "Allow: POST\r\n"
    } else {
        ""
    };
    let resp = format!(
        "HTTP/1.1 {status}\r\n{allow}Content-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trim_with_one_end_uses_the_limit_of_the_video_for_the_other() {
        let trim = |args: Value| {
            trim_from_args(&args, 30.0).map(|range| range.map(|r| (r.start_secs, r.end_secs)))
        };
        assert_eq!(trim(json!({ "start_secs": 5 })), Ok(Some((5.0, 30.0))));
        assert_eq!(trim(json!({ "end_secs": 10.5 })), Ok(Some((0.0, 10.5))));
        assert_eq!(trim(json!({})), Ok(None));
        assert!(trim(json!({ "start_secs": 40 })).is_err());
        assert!(trim(json!({ "start_secs": "5" })).is_err());
    }

    #[test]
    fn a_crop_needs_its_four_values() {
        let crop = |args: Value| crop_from_args(&args, 1280, 720);
        let full = json!({ "crop_x": 0, "crop_y": 0, "crop_w": 640, "crop_h": 360 });
        assert!(matches!(crop(full), Ok(Some(_))));
        assert_eq!(crop(json!({})), Ok(None));
        assert!(crop(json!({ "crop_x": 0, "crop_w": 640, "crop_h": 360 })).is_err());
        assert!(crop(json!({ "crop_x": -1, "crop_y": 0, "crop_w": 640, "crop_h": 360 })).is_err());
    }
}
