# DoClip MCP Server (Model Context Protocol)

DoClip Desktop includes a built-in **JSON-RPC 2.0 MCP Server** (`protocolVersion: "2024-11-05"`) that lets AI agents (Claude Code, Claude Desktop, Cursor, Antigravity, Gemini CLI, Codex, VS Code) autonomously manage playlists, covers, categories, local uploads, FFmpeg compression, multi-platform downloads, visual crop/trim, 60-second Reels splits, MP3 extraction, settings, and activity history.

---

## Transports

### 1. stdio Transport (Recommended — works even when the Desktop UI is closed)

```json
{
  "mcpServers": {
    "doclip": {
      "command": "C:\\path\\to\\doclip\\desktop\\doclip-desktop.exe",
      "args": ["--mcp", "--db", "C:\\path\\to\\doclip\\shared\\doclip.sqlite"]
    }
  }
}
```

### 2. Local HTTP Transport (`127.0.0.1:7337/mcp`)

Open **DoClip Desktop -> MCP** in the sidebar and click **Start Local HTTP MCP Server**.

```json
{
  "mcpServers": {
    "doclip-http": {
      "url": "http://127.0.0.1:7337/mcp"
    }
  }
}
```

- Health check: `GET http://127.0.0.1:7337/health`
- JSON-RPC endpoint: `POST http://127.0.0.1:7337/mcp`

The server is off by default, listens on `127.0.0.1` only and is meant for programs on this computer, not for web pages:

| Request | Reply |
| :--- | :--- |
| Anything but `POST` on `/mcp` (there is no event stream) | `405` |
| A notification (`notifications/...`, without `id`) | `202` with no body |
| Has an `Origin` header (every browser sends it with a `POST`) | `403` |
| `Host` is not `127.0.0.1`, `localhost` or `[::1]` with the server's port | `403` |
| `POST` without `Content-Type: application/json` | `415` |
| More than 16 KiB or 100 lines of headers | `431` |

There are no CORS headers. Other programs on the same computer can still call the server while it is on.

---

## Available Tools (25)

An optional argument that is absent or `null` counts as not given. An argument of the wrong type (an id sent as `"5"`, for example) makes the call fail with an error that names it, and nothing is changed. The same happens with a name the tool does not have (`vaultId` instead of `vault_id`); the error lists the accepted ones. Whole numbers may be sent as `5` or `5.0`.

### Playlists & Vault Folders

| Tool | Description |
| :--- | :--- |
| `list_vaults` | List all Library playlists/folders (`exports/` and level-2 subfolders) with counts, covers, and byte sizes. |
| `create_vault` | Create a new `snake_case` playlist/folder or level-2 subfolder (`parent_vault_id`, max depth 2). |
| `rename_vault` | Rename a playlist/folder (preserving level-2 parent prefix and cover) and/or update its description. |
| `move_all_assets_between_vaults` | Bulk-move all `.mp4` and `.mp3` assets from one playlist/folder to another. |
| `delete_vault` | Delete a playlist/folder with optional `transfer_to_vault_id` and `remove_disk_files` (defaults to `false`). `remove_disk_files: true` requires explicit `confirm: true`. A folder that still has subfolders is refused. |
| `set_playlist_cover` | Import a square cover image (`PNG`/`JPEG`/`WebP`, `256–4096px`, `<= 5 MB`, ratio `<= 1.5:1`) for a playlist. |
| `clear_playlist_cover` | Remove a playlist's custom cover and revert to its default monogram tile. |

### Categories

| Tool | Description |
| :--- | :--- |
| `list_categories` | List all UPPERCASE categories (max 20). |
| `create_category` | Create a new UPPERCASE alphanumeric category. |
| `rename_category` | Rename an existing UPPERCASE category (rejecting duplicates/special chars). |
| `move_all_assets_between_categories` | Bulk-reassign all assets from one category to another (or clear category). |
| `delete_category` | Delete a category with optional `transfer_to_category_id`. |

### Media Library, Uploads, Compression & Editing

| Tool | Description |
| :--- | :--- |
| `list_assets` | Filter assets by `query` (title/file/category), `vault_id`, `category_id`, `format` (`mp4`/`mp3`), and `compressed` (`true`/`false`). |
| `upload_local_media` | Import and auto-compress a local video or audio file into a playlist (or lazily into `exports/outros/`), enforcing `<= 2 h`. |
| `compress_media` | Batch-compress uncompressed `.mp4`/`.mp3` items in a playlist or the full library, skipping already-compressed (`✓`) items. |
| `probe_media_url` | Inspect a public YouTube/X/Reddit/Instagram/TikTok URL (title, duration, resolution, 2-hour limit) before downloading. |
| `download_media` | Download and auto-compress `.mp4` or `.mp3` from YouTube, X.com, Reddit, Instagram, or TikTok (`<= 2 h`). |
| `extract_audio_mp3` | Extract standalone `.mp3` audio from a video asset into `<vault>/audio/` (duplicate-guarded). |
| `edit_video` | Trim (`start_secs`/`end_secs`; a missing one is the beginning or the end of the video) and/or crop (`crop_x`/`crop_y`/`crop_w`/`crop_h`, all four together) an existing video asset via FFmpeg. |
| `split_video_60s` | Automatically split a `> 1 min` (`<= 2 h`) video asset into numbered 60-second Reels clips. |
| `rename_or_move_asset` | Rename an asset (`title == disk file_stem`, 4–128 chars) and/or move it across playlists/categories. Without `category_id` the clip keeps its category; `category_id: null` clears it. |
| `delete_asset` | Permanently delete a saved media asset (requires explicit `confirm: true`). |

### Activity, Settings & System

| Tool | Description |
| :--- | :--- |
| `get_history` | Read the DoClip activity audit log with optional `action` filter and `limit`. |
| `get_settings` | Read user preferences (`lang`, `theme`, `zoom_pct`, `auto_upgrade`, `auto_logout_mins`, `accent`, `error_reports`), detected monitor `display_profile`, and tool paths. |
| `update_settings` | Update preferences (`lang`, `theme`, `zoom_pct`, `auto_upgrade`, `auto_logout_mins`, `accent`, `error_reports`). |

---

## Available Resources (4)

- `doclip://snapshot` — Complete live JSON snapshot of playlists, covers, categories, assets, and total bytes.
- `doclip://history` — Recent activity history audit log (`activity_history` table).
- `doclip://settings` — Preferences, auto-detected monitor `display_profile`, and installed media tools (`yt-dlp`, `ffmpeg`, `ffprobe`).
- `doclip://stats` — Library summary counters (playlists, covers, categories, MP4 videos, MP3 audios, compressed vs uncompressed, total duration, and disk size).
