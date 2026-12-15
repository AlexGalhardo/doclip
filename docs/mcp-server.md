# MemeVault MCP Server (Model Context Protocol)

MemeVault Desktop includes a built-in **JSON-RPC 2.0 MCP Server** (`protocolVersion: "2024-11-05"`) that lets AI agents (Claude Desktop, Cursor, Antigravity, VS Code, etc.) autonomously manage your MemeVault folders, categories, downloads, edits, 60-second Reels splits, audio extractions, and activity history.

---

## Transports

### 1. stdio Transport (Recommended — works even when the Desktop UI is closed)

```json
{
  "mcpServers": {
    "memevault": {
      "command": "C:\\dev\\vault\\desktop\\memevault-desktop.exe",
      "args": ["--mcp", "--db", "C:\\dev\\vault\\shared\\memevault.sqlite"]
    }
  }
}
```

### 2. Local HTTP Transport (`127.0.0.1:7337/mcp`)

Open **MemeVault Desktop -> MCP** in the sidebar and click **Start Local HTTP MCP Server**.

```json
{
  "mcpServers": {
    "memevault-http": {
      "url": "http://127.0.0.1:7337/mcp"
    }
  }
}
```

- Health check: `GET http://127.0.0.1:7337/health`
- JSON-RPC endpoint: `POST http://127.0.0.1:7337/mcp`

---

## Available Tools (11)

| Tool | Description |
| :--- | :--- |
| `list_vaults` | List all Vault folders and Level-2 subfolders inside `exports/` with counts and byte sizes. |
| `create_vault` | Create a new `snake_case` Vault folder or Level-2 subfolder (`parent_vault_id`, max depth 2). |
| `list_categories` | List all UPPERCASE categories (max 20). |
| `create_category` | Create a new UPPERCASE alphanumeric category. |
| `list_assets` | List media assets with optional `vault_id`, `category_id`, `format` (`mp4`/`mp3`), and `search` (title only). |
| `download_media` | Download `.mp4` or `.mp3` from YouTube, X.com, Reddit, Instagram, or TikTok (max 10 min) into a Vault. |
| `extract_audio_mp3` | Extract `.mp3` audio from an existing video asset into `<vault>/audio/` (duplicate-guarded). |
| `edit_video` | Trim (`start_secs`/`end_secs`) and/or crop (`crop_x`/`crop_y`/`crop_w`/`crop_h`) an existing video asset. |
| `split_video_60s` | Automatically split a `> 1 min` and `<= 10 min` video asset into 60-second Reels clips. |
| `rename_or_move_asset` | Rename an asset (`title == disk file_stem`, 4–128 chars) and/or move it across Vaults/Categories. |
| `get_history` | Read the MemeVault activity history audit log with optional `action` filter and `limit`. |

---

## Available Resources (2)

- `memevault://snapshot` — Complete live JSON snapshot of vaults, categories, and assets.
- `memevault://history` — Recent activity history audit log (`activity_history` table).
