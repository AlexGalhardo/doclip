use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use crate::domain::{
    AccentColor, CropRect, DownloadFormat, MAX_DURATION_SECS, MediaPlatform, TrimRange,
    format_bytes, format_duration, normalize_auto_logout_mins, normalize_zoom_pct,
};
use crate::services::backend::DesktopBackend;
use crate::services::display::detect_primary_monitor;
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

/// Returns the canonical list of all autonomous DoClip MCP tools (25 tools).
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
            description: "Delete a playlist/folder, optionally transferring all items to another playlist first.",
            schema: json!({
                "type": "object",
                "properties": {
                    "vault_id": { "type": "integer", "description": "Playlist/Vault ID to delete" },
                    "transfer_to_vault_id": { "type": "integer", "description": "Optional destination Vault ID to move items into before deleting" },
                    "remove_disk_files": { "type": "boolean", "default": false, "description": "Also delete folder files on disk (defaults to false for safety)" }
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
            description: "List all UPPERCASE categories (up to 20 maximum) linked with Vault folders.",
            schema: json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        },
        McpToolSpec {
            name: "create_category",
            description: "Create a new UPPERCASE alphanumeric category (letters, numbers, spaces only; max 20 total).",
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
            description: "Search and filter saved video (.mp4) and audio (.mp3) assets across DoClip.",
            schema: json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Filter by asset title, file name, or category name" },
                    "vault_id": { "type": "integer", "description": "Filter by playlist/Vault ID" },
                    "category_id": { "type": "integer", "description": "Filter by Category ID" },
                    "format": { "type": "string", "enum": ["mp4", "mp3"], "description": "Filter by media format" },
                    "compressed": { "type": "boolean", "description": "Optional filter for FFmpeg-compressed assets (true/false)" }
                }
            }),
        },
        McpToolSpec {
            name: "upload_local_media",
            description: "Import and auto-compress a local video (.mp4/.mov/.mkv/.webm/.avi/.m4v/.flv/.wmv) or audio (.mp3/.wav/.m4a/.ogg/.flac/.aac/.opus) into a playlist (or lazily into exports/outros/ when vault_id is omitted), enforcing <= 2 h.",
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
            description: "Batch-compress all uncompressed .mp4 and .mp3 assets via FFmpeg in one playlist (or the entire library when vault_id is omitted), skipping already-compressed items.",
            schema: json!({
                "type": "object",
                "properties": {
                    "vault_id": { "type": "integer", "description": "Optional playlist/Vault ID (omit to compress entire library)" }
                }
            }),
        },
        McpToolSpec {
            name: "probe_media_url",
            description: "Inspect a public YouTube, X.com, Reddit, Instagram, or TikTok URL (title, duration, resolution, 2-hour ceiling check) before downloading.",
            schema: json!({
                "type": "object",
                "properties": {
                    "platform": { "type": "string", "enum": ["youtube", "x", "reddit", "instagram", "tiktok"] },
                    "url": { "type": "string", "description": "Public video URL to inspect" }
                },
                "required": ["platform", "url"]
            }),
        },
        McpToolSpec {
            name: "download_media",
            description: "Download and auto-compress a video (.mp4) or audio (.mp3) from YouTube, X.com, Reddit, Instagram, or TikTok (max 2 h).",
            schema: json!({
                "type": "object",
                "properties": {
                    "platform": { "type": "string", "enum": ["youtube", "x", "reddit", "instagram", "tiktok"] },
                    "url": { "type": "string", "description": "Public video URL" },
                    "custom_name": { "type": "string", "description": "Unified asset name (4-128 chars, globally unique)" },
                    "format": { "type": "string", "enum": ["mp4", "mp3"], "default": "mp4" },
                    "vault_id": { "type": "integer", "description": "Destination playlist/Vault ID" },
                    "category_id": { "type": "integer", "description": "Optional Category ID" }
                },
                "required": ["platform", "url", "custom_name", "vault_id"]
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
                    "start_secs": { "type": "number" },
                    "end_secs": { "type": "number" },
                    "crop_x": { "type": "integer" },
                    "crop_y": { "type": "integer" },
                    "crop_w": { "type": "integer" },
                    "crop_h": { "type": "integer" }
                },
                "required": ["asset_id", "output_name", "vault_id"]
            }),
        },
        McpToolSpec {
            name: "split_video_60s",
            description: "Automatically split a >1 min (<=2 h) video asset into numbered 60-second Reels clips.",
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
                    "vault_id": { "type": "integer" },
                    "category_id": { "type": "integer" }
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
    let mp4_count = snap
        .assets
        .iter()
        .filter(|a| !a.format.eq_ignore_ascii_case("mp3"))
        .count();
    let mp3_count = snap
        .assets
        .iter()
        .filter(|a| a.format.eq_ignore_ascii_case("mp3"))
        .count();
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

#[allow(clippy::too_many_lines)]
fn execute_tool(backend: &DesktopBackend, name: &str, args: &Value) -> Result<Value, String> {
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
            let vname = args
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing required argument 'name'".to_string())?;
            let parent_id = args.get("parent_vault_id").and_then(Value::as_i64);
            let desc = args
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("");
            let created = backend.create_vault_in_parent(vname, parent_id, desc)?;
            Ok(json!({ "vault": created }))
        }
        "rename_vault" => {
            let vault_id = args
                .get("vault_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'vault_id'".to_string())?;
            let new_name = args
                .get("new_name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing required argument 'new_name'".to_string())?;
            let snap = backend.load_snapshot()?;
            let existing = snap
                .vaults
                .into_iter()
                .find(|v| v.id == vault_id)
                .ok_or_else(|| format!("Playlist/Vault #{vault_id} not found."))?;
            let desc = args
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or(&existing.description);
            backend.update_vault(vault_id, new_name, None, desc)?;
            let updated = backend
                .load_snapshot()?
                .vaults
                .into_iter()
                .find(|v| v.id == vault_id);
            Ok(json!({ "ok": true, "vault": updated }))
        }
        "move_all_assets_between_vaults" => {
            let source_id = args
                .get("source_vault_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'source_vault_id'".to_string())?;
            let target_id = args
                .get("target_vault_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'target_vault_id'".to_string())?;
            let moved = backend.move_all_assets_between_vaults(source_id, target_id)?;
            Ok(json!({
                "ok": true,
                "moved_count": moved,
                "source_vault_id": source_id,
                "target_vault_id": target_id
            }))
        }
        "delete_vault" => {
            let vault_id = args
                .get("vault_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'vault_id'".to_string())?;
            let transfer_to = args.get("transfer_to_vault_id").and_then(Value::as_i64);
            let remove_disk = args
                .get("remove_disk_files")
                .and_then(Value::as_bool)
                .unwrap_or(false);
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
            let vault_id = args
                .get("vault_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'vault_id'".to_string())?;
            let image_path = args
                .get("image_path")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing required argument 'image_path'".to_string())?;
            let saved = backend.set_vault_cover_from_file(vault_id, Path::new(image_path))?;
            Ok(json!({ "ok": true, "vault_id": vault_id, "cover_image_path": saved }))
        }
        "clear_playlist_cover" => {
            let vault_id = args
                .get("vault_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'vault_id'".to_string())?;
            backend.clear_vault_cover(vault_id)?;
            Ok(json!({ "ok": true, "vault_id": vault_id }))
        }
        "list_categories" => {
            let snap = backend.load_snapshot()?;
            Ok(json!({ "count": snap.categories.len(), "categories": snap.categories }))
        }
        "create_category" => {
            let cname = args
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing required argument 'name'".to_string())?;
            let created = backend.create_category(cname)?;
            Ok(json!({ "category": created }))
        }
        "rename_category" => {
            let category_id = args
                .get("category_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'category_id'".to_string())?;
            let new_name = args
                .get("new_name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing required argument 'new_name'".to_string())?;
            let updated = backend.update_category(category_id, new_name)?;
            Ok(json!({ "ok": true, "category": updated }))
        }
        "move_all_assets_between_categories" => {
            let source_id = args
                .get("source_category_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'source_category_id'".to_string())?;
            let target_id = args.get("target_category_id").and_then(Value::as_i64);
            let moved = backend.move_all_assets_between_categories(source_id, target_id)?;
            Ok(json!({
                "ok": true,
                "moved_count": moved,
                "source_category_id": source_id,
                "target_category_id": target_id
            }))
        }
        "delete_category" => {
            let category_id = args
                .get("category_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'category_id'".to_string())?;
            let transfer_to = args.get("transfer_to_category_id").and_then(Value::as_i64);
            let reassigned = backend.delete_category(category_id, transfer_to)?;
            Ok(json!({
                "ok": true,
                "deleted_category_id": category_id,
                "reassigned_count": reassigned
            }))
        }
        "list_assets" => {
            let snap = backend.load_snapshot()?;
            let q = args
                .get("query")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let vid = args.get("vault_id").and_then(Value::as_i64);
            let cid = args.get("category_id").and_then(Value::as_i64);
            let fmt = args.get("format").and_then(Value::as_str);
            let compressed = args.get("compressed").and_then(Value::as_bool);

            let filtered: Vec<_> = snap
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
                .collect();
            Ok(json!({ "count": filtered.len(), "assets": filtered }))
        }
        "upload_local_media" => {
            let file_path = args
                .get("file_path")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing required argument 'file_path'".to_string())?;
            let custom_name = args.get("custom_name").and_then(Value::as_str);
            let vault_id = args.get("vault_id").and_then(Value::as_i64);
            let category_id = args.get("category_id").and_then(Value::as_i64);
            let asset = backend.import_local_media(
                Path::new(file_path),
                custom_name,
                vault_id,
                category_id,
            )?;
            Ok(json!({ "asset": asset }))
        }
        "compress_media" => {
            let vault_id = args.get("vault_id").and_then(Value::as_i64);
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
            let platform_str = args
                .get("platform")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing 'platform'".to_string())?;
            let platform: MediaPlatform = platform_str.parse()?;
            let url = args
                .get("url")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing 'url'".to_string())?;
            let info = backend.probe_remote_url(platform, url)?;
            Ok(json!({
                "title": info.title,
                "uploader": info.uploader,
                "duration_secs": info.duration_secs,
                "duration_formatted": format_duration(info.duration_secs),
                "width": info.width,
                "height": info.height,
                "thumbnail_url": info.thumbnail_url,
                "local_thumbnail": info.local_thumbnail.map(|p| p.display().to_string()),
                "within_duration_limit": info.duration_secs <= MAX_DURATION_SECS
            }))
        }
        "download_media" => {
            let platform_str = args
                .get("platform")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing 'platform'".to_string())?;
            let platform: MediaPlatform = platform_str.parse()?;
            let url = args
                .get("url")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing 'url'".to_string())?;
            let custom_name = args
                .get("custom_name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing 'custom_name'".to_string())?;
            let format: DownloadFormat = args
                .get("format")
                .and_then(Value::as_str)
                .unwrap_or("mp4")
                .parse()?;
            let vault_id = args
                .get("vault_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing 'vault_id'".to_string())?;
            let category_id = args.get("category_id").and_then(Value::as_i64);
            let asset = backend.download_media(
                platform,
                url,
                custom_name,
                format,
                vault_id,
                category_id,
            )?;
            Ok(json!({ "asset": asset }))
        }
        "extract_audio_mp3" => {
            let asset_id = args
                .get("asset_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing 'asset_id'".to_string())?;
            let audio = backend.extract_asset_audio_mp3(asset_id)?;
            Ok(json!({ "asset": audio }))
        }
        "edit_video" => {
            let asset_id = args
                .get("asset_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing 'asset_id'".to_string())?;
            let output_name = args
                .get("output_name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing 'output_name'".to_string())?;
            let vault_id = args
                .get("vault_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing 'vault_id'".to_string())?;
            let category_id = args.get("category_id").and_then(Value::as_i64);

            let snap = backend.load_snapshot()?;
            let src = snap
                .assets
                .into_iter()
                .find(|a| a.id == asset_id)
                .ok_or_else(|| format!("Asset #{asset_id} not found."))?;
            let trim = match (
                args.get("start_secs").and_then(Value::as_f64),
                args.get("end_secs").and_then(Value::as_f64),
            ) {
                (Some(s), Some(e)) => Some(TrimRange::try_new(s, e, src.duration_secs)?),
                _ => None,
            };
            let crop = match (
                args.get("crop_x").and_then(Value::as_u64),
                args.get("crop_y").and_then(Value::as_u64),
                args.get("crop_w").and_then(Value::as_u64),
                args.get("crop_h").and_then(Value::as_u64),
            ) {
                (Some(x), Some(y), Some(w), Some(h)) => Some(CropRect::try_new(
                    u32::try_from(x).unwrap_or(0),
                    u32::try_from(y).unwrap_or(0),
                    u32::try_from(w).unwrap_or(0),
                    u32::try_from(h).unwrap_or(0),
                    (src.width > 0).then_some(src.width),
                    (src.height > 0).then_some(src.height),
                )?),
                _ => None,
            };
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
            let asset_id = args
                .get("asset_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing 'asset_id'".to_string())?;
            let base_name = args
                .get("base_name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing 'base_name'".to_string())?;
            let vault_id = args
                .get("vault_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing 'vault_id'".to_string())?;
            let category_id = args.get("category_id").and_then(Value::as_i64);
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
            let asset_id = args
                .get("asset_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing 'asset_id'".to_string())?;
            let new_name = args
                .get("new_name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing 'new_name'".to_string())?;
            let vault_id = args.get("vault_id").and_then(Value::as_i64);
            let category_id = args.get("category_id").and_then(Value::as_i64);
            backend.edit_asset_full(asset_id, new_name, Some(new_name), category_id, vault_id)?;
            Ok(json!({ "ok": true, "asset_id": asset_id, "new_name": new_name }))
        }
        "delete_asset" => {
            let asset_id = args
                .get("asset_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| "Missing required argument 'asset_id'".to_string())?;
            let confirmed = args
                .get("confirm")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if !confirmed {
                return Err(
                    "Deletion blocked: pass confirm: true to permanently delete an asset.".into(),
                );
            }
            backend.delete_asset(asset_id)?;
            Ok(json!({ "ok": true, "deleted_asset_id": asset_id }))
        }
        "get_history" => {
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(50);
            let action = args.get("action").and_then(Value::as_str);
            let entries = backend.list_history(limit, action)?;
            Ok(json!({ "count": entries.len(), "history": entries }))
        }
        "get_settings" => build_settings_payload(backend),
        "update_settings" => {
            let mut prefs = backend.load_prefs()?;
            if let Some(lang) = args.get("lang").and_then(Value::as_str) {
                match lang {
                    "en" | "pt" | "es" => prefs.lang = lang.to_string(),
                    other => {
                        return Err(format!(
                            "Unsupported language '{other}'. Use 'en', 'pt', or 'es'."
                        ));
                    }
                }
            }
            if let Some(theme) = args.get("theme").and_then(Value::as_str) {
                match theme {
                    "dark" | "light" => prefs.theme = theme.to_string(),
                    other => {
                        return Err(format!(
                            "Unsupported theme '{other}'. Use 'dark' or 'light'."
                        ));
                    }
                }
            }
            if let Some(zoom) = args
                .get("zoom_pct")
                .and_then(Value::as_u64)
                .and_then(|v| u16::try_from(v).ok())
            {
                prefs.zoom_pct = normalize_zoom_pct(zoom);
            }
            if let Some(auto_upgrade) = args.get("auto_upgrade").and_then(Value::as_bool) {
                prefs.auto_upgrade = auto_upgrade;
            }
            if let Some(mins) = args
                .get("auto_logout_mins")
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
            {
                prefs.auto_logout_mins = normalize_auto_logout_mins(mins);
            }
            if let Some(code) = args.get("accent").and_then(Value::as_str) {
                prefs.accent = AccentColor::parse(code).ok_or_else(|| {
                    format!(
                        "Unsupported accent '{code}'. Use 'green', 'blue', 'red', 'orange', 'mono', or 'purple'."
                    )
                })?;
            }
            if let Some(error_reports) = args.get("error_reports").and_then(Value::as_bool) {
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

fn handle_http_connection(mut stream: TcpStream, backend: &DesktopBackend) {
    // On Windows an accepted socket inherits the listener's non-blocking mode, which cancels the
    // read timeout and fails every request whose body arrives after the headers.
    if stream.set_nonblocking(false).is_err() {
        return;
    }
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });

    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    let method = parts.first().copied().unwrap_or("");
    let path = parts.get(1).copied().unwrap_or("/");

    let mut content_length: usize = 0;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).is_err() || header.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = header.split_once(':')
            && k.trim().eq_ignore_ascii_case("content-length")
        {
            content_length = v.trim().parse().unwrap_or(0);
        }
    }

    if method == "GET" && path == "/health" {
        let body = json!({
            "status": "ok",
            "server": "doclip-mcp",
            "version": crate::VERSION,
            "protocolVersion": MCP_PROTOCOL_VERSION,
            "tools": tool_specs().len(),
            "resources": MCP_RESOURCES.len()
        })
        .to_string();
        write_http_json(&mut stream, "200 OK", &body);
        return;
    }

    if method == "OPTIONS" {
        let resp = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: POST, GET, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nContent-Length: 0\r\n\r\n";
        let _ = stream.write_all(resp.as_bytes());
        return;
    }

    if method != "POST" || (path != "/mcp" && path != "/") {
        write_http_json(
            &mut stream,
            "404 Not Found",
            r#"{"error":"Use POST /mcp for JSON-RPC 2.0 or GET /health"}"#,
        );
        return;
    }

    let mut body_buf = vec![0u8; content_length.min(4 * 1024 * 1024)];
    if content_length > 0 && reader.read_exact(&mut body_buf).is_err() {
        write_http_json(
            &mut stream,
            "400 Bad Request",
            r#"{"error":"Incomplete body"}"#,
        );
        return;
    }

    let body_str = String::from_utf8_lossy(&body_buf);
    let reply = match serde_json::from_str::<Value>(&body_str) {
        Ok(req) => handle_jsonrpc_request(backend, &req)
            .unwrap_or_else(|| json!({ "jsonrpc": "2.0", "result": "accepted" })),
        Err(err) => json!({
            "jsonrpc": "2.0",
            "id": Value::Null,
            "error": { "code": -32700, "message": format!("Invalid JSON: {err}") }
        }),
    };
    write_http_json(&mut stream, "200 OK", &reply.to_string());
}

fn write_http_json(stream: &mut TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}
