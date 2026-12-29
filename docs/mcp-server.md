# DoClip MCP Server (Model Context Protocol)

DoClip Desktop includes a built-in **JSON-RPC 2.0 MCP Server** (`protocolVersion: "2024-11-05"`) that lets AI agents (Claude Code, Claude Desktop, Cursor, Antigravity, Gemini CLI, Codex, VS Code) autonomously manage playlists, covers, categories, local uploads, FFmpeg compression, multi-platform downloads, whole YouTube playlists and channels, visual crop/trim, 60-second Reels splits, MP3 extraction, settings, and activity history.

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

## Available Tools (29)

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
| `list_assets` | Filter assets by `query` (title/file/category), `vault_id`, `category_id`, `format` (`mp4`/`mkv`/`webm`/`mov`/`mp3`/`m4a`/`aac`/`flac`/`wav`/`ogg`/`opus`), and `compressed` (`true`/`false`). Each item includes any companion `subtitles`. |
| `upload_local_media` | Import and auto-compress a local video or audio file into a playlist (or lazily into `exports/outros/`), enforcing `<= 2 h`. |
| `compress_media` | Batch-compress uncompressed lossy video/audio items in a playlist or the full library, skipping already-compressed (`✓`) and lossless (`flac`/`wav`) items. |
| `probe_media_url` | Inspect any of 31+ supported video/audio/social sites, HLS/DASH (`stream`), or public video webpage URLs (`platform` is optional and auto-detected from `url`) — returns detected platform, title, duration, resolution, `available_qualities`, `subtitles`, and 2-hour limit check before downloading. |
| `download_media` | Download video (`mp4`, `mkv`, `webm`, `mov`), audio (`mp3`, `m4a`, `aac`, `flac`, `wav`, `ogg`, `opus`), or companion subtitles from 31+ supported sites, HLS/DASH (`stream`), or any public video webpage (`<= 2 h`; `platform` is optional and auto-detected from `url`). Supports optional `max_height`, `subtitle_lang`, `subtitle_format` (`srt`/`vtt`/`ass`/`ssa`), `subtitle_auto`, and `subtitles_only`. |
| `extract_audio_mp3` | Extract standalone `.mp3` audio from a video asset into `<vault>/audio/` (duplicate-guarded). |
| `edit_video` | Trim (`start_secs`/`end_secs`; a missing one is the beginning or the end of the video) and/or crop (`crop_x`/`crop_y`/`crop_w`/`crop_h`, all four together) an existing video asset via FFmpeg. |
| `split_video_60s` | Automatically split a `> 1 min` (`<= 2 h`) video asset into numbered 60-second Reels clips. |
| `rename_or_move_asset` | Rename an asset (`title == disk file_stem`, 4–128 chars) and/or move it across playlists/categories. Without `category_id` the clip keeps its category; `category_id: null` clears it. |
| `delete_asset` | Permanently delete a saved media asset (requires explicit `confirm: true`). |

### YouTube Playlists & Channels

| Tool | Description |
| :--- | :--- |
| `list_playlist` | Look at a playlist, the `/playlists` page of a channel or a channel before downloading (`url`): title, owner, `kind` (`playlist` holds videos, `playlists` holds playlists; each tab of a channel counts as one), the real `count`, how many entries are `unavailable` and up to 200 `items`. |
| `download_playlist` | Download every video (`url`; `format` `mp3` by default or any of the 11 supported video/audio formats; `parent_name`, `category_id`, `parallel` optional). Returns `job_id`, `parent_folder` and `workers` as soon as the address is listed, and goes on in the background. |
| `get_download_job` | State and counters of a job (`job_id`, default the latest). `wait_secs` (0 to 50) holds the answer until the job ends or the time passes. |
| `cancel_download_job` | Stop taking new videos; the downloads in progress finish. |

#### Example conversation

> **You:** Download every playlist of https://www.youtube.com/@SomeChannel/playlists as MP3.

The assistant calls `download_playlist` with that `url` and gets `{ "job_id": 1, "parent_folder": "some_channel", "workers": 16 }`. It then calls `get_download_job` with `{ "job_id": 1, "wait_secs": 45 }` again and again until `state` is `finished`, `cancelled` or `failed`, and reports:

> 36 playlists, 640 videos: 598 downloaded, 39 copied (they are in more than one playlist), 2 unavailable, 1 failed: "..." (the site says the video was removed).

#### What a job does

- **Folders:** `exports/<channel>/<playlist>/audio/` (or `video/`), at most two levels. A single playlist goes in the same place. The playlist title is the folder description. A folder that already exists is used again.
- **Categories:** one for the whole channel, named after the parent folder, or the `category_id` you give. Playlists do not get their own, and a library that already has 20 categories gets none.
- **Parallel:** all cores for MP3 and a quarter of them for MP4, changed with `parallel`. MP3 files are encoded once, already compressed.
- **One copy per video:** a video that is in two playlists, or already in another folder of the library in that format, is downloaded once and copied.
- **Too many requests:** when the site asks to slow down, the job halves the downloads at once, waits 30, 60 and 120 seconds, and tries the video at most three more times. It never stops for one video.
- **Limits:** 5,000 videos per job; videos over 2 hours and live streams are reported as failures. One job at a time.

#### What continues and what does not

The same request again downloads only what is missing: videos that are already in their folder in that format are skipped, so it is how to retry failures or to go on after a cancellation, a closed assistant or a restart. The job itself is not saved: after DoClip restarts, `get_download_job` knows no earlier job (the last 20 are kept while it runs). With the stdio server, closing the assistant cancels the job and waits for the downloads in progress, so no half file stays behind. Videos added to a playlist since the last time are downloaded; videos removed from it stay in the library.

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
