use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use crate::domain::{CropRect, DownloadFormat, MediaPlatform, TrimRange};
use crate::services::backend::DesktopBackend;

pub const DEFAULT_MCP_HTTP_PORT: u16 = 7337;
pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

/// Metadata describing an exposed MCP tool (shown both in `tools/list` and in the Desktop MCP UI).
#[derive(Debug, Clone)]
pub struct McpToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: Value,
}

/// Returns the canonical list of all autonomous MemeVault MCP tools.
#[must_use]
pub fn tool_specs() -> Vec<McpToolSpec> {
    vec![
        McpToolSpec {
            name: "list_vaults",
            description: "List all MemeVault folders (root exports/ folders and level-2 subfolders) with asset counts and disk sizes.",
            schema: json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        },
        McpToolSpec {
            name: "create_vault",
            description: "Create a new snake_case Vault folder inside exports/ (optionally inside a level-1 parent folder, max 2 levels).",
            schema: json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Folder name (normalized to snake_case lowercase)" },
                    "parent_vault_id": { "type": "integer", "description": "Optional parent Vault ID (level-1 folder only)" },
                    "description": { "type": "string", "description": "Optional folder description" }
                },
                "required": ["name"]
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
            name: "list_assets",
            description: "Search and filter saved video (.mp4) and audio (.mp3) assets across MemeVault.",
            schema: json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Filter by asset title/description" },
                    "vault_id": { "type": "integer", "description": "Filter by Vault ID" },
                    "category_id": { "type": "integer", "description": "Filter by Category ID" },
                    "format": { "type": "string", "enum": ["mp4", "mp3"], "description": "Filter by media format" }
                }
            }),
        },
        McpToolSpec {
            name: "download_media",
            description: "Download a short video (.mp4) or audio (.mp3) from YouTube, X.com, Reddit, Instagram, or TikTok (max 10 min).",
            schema: json!({
                "type": "object",
                "properties": {
                    "platform": { "type": "string", "enum": ["youtube", "x", "reddit", "instagram", "tiktok"] },
                    "url": { "type": "string", "description": "Public video URL" },
                    "custom_name": { "type": "string", "description": "Unified asset name (4-128 chars, globally unique)" },
                    "format": { "type": "string", "enum": ["mp4", "mp3"], "default": "mp4" },
                    "vault_id": { "type": "integer", "description": "Destination Vault ID" },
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
            description: "Trim and/or crop an existing video asset using FFmpeg and save the edited clip into a destination Vault.",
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
            description: "Automatically split a >1 min (<=10 min) video asset into 60-second Reels clips.",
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
            description: "Rename an asset (title == disk file name, 4-128 chars) and/or move it to another Vault or Category.",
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
            name: "get_history",
            description: "Read the MemeVault activity history log (creations, downloads, edits, splits, audio extractions, deletions).",
            schema: json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "default": 50 },
                    "action": { "type": "string", "description": "Optional action filter (e.g. download_completed, vault_created)" }
                }
            }),
        },
    ]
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
                    "name": "memevault-mcp",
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
        "resources/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "resources": [
                    {
                        "uri": "memevault://snapshot",
                        "name": "MemeVault Snapshot",
                        "description": "Current Vault folders, categories, assets, and disk usage totals",
                        "mimeType": "application/json"
                    },
                    {
                        "uri": "memevault://history",
                        "name": "MemeVault Activity History",
                        "description": "Recent activity log of all user and agent operations",
                        "mimeType": "application/json"
                    }
                ]
            }
        })),
        "resources/read" => {
            let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
            let text = match uri {
                "memevault://snapshot" => match backend.load_snapshot() {
                    Ok(snap) => serde_json::to_string_pretty(&snap).unwrap_or_default(),
                    Err(e) => format!("{{\"error\": \"{e}\"}}"),
                },
                "memevault://history" => match backend.list_history(100, None) {
                    Ok(items) => serde_json::to_string_pretty(&items).unwrap_or_default(),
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

fn execute_tool(backend: &DesktopBackend, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "list_vaults" => {
            let snap = backend.load_snapshot()?;
            Ok(json!({ "total_size_bytes": snap.total_size_bytes, "vaults": snap.vaults }))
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
        "list_categories" => {
            let snap = backend.load_snapshot()?;
            Ok(json!({ "categories": snap.categories }))
        }
        "create_category" => {
            let cname = args
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing required argument 'name'".to_string())?;
            let created = backend.create_category(cname)?;
            Ok(json!({ "category": created }))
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
                    q.is_empty() || a.title.to_lowercase().contains(&q)
                })
                .collect();
            Ok(json!({ "count": filtered.len(), "assets": filtered }))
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
                (Some(s), Some(e)) => Some(TrimRange::try_new(s, e, src.duration_secs.max(e))?),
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
        _ => Err(format!("Unknown MCP tool: '{name}'")),
    }
}

/// Runs the MCP server over standard input/output (`memevault-desktop.exe --mcp`).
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
            .name("memevault-mcp-http".into())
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
            "server": "memevault-mcp",
            "version": crate::VERSION,
            "protocolVersion": MCP_PROTOCOL_VERSION,
            "tools": tool_specs().len()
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
