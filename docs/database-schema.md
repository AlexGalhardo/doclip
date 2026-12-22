# Database Schema

DoClip uses **SQLite** in WAL mode (`PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;`) managed through `laravel-rust` migrations.

## Default Location

- `<workspace>/shared/doclip.sqlite` (shared across Desktop, Web, and local Mobile previews).
- Standalone executables placed outside the repository resolve `doclip.sqlite` beside the executable.
- Can be overridden via `DATABASE_URL` or `DOCLIP_DB_PATH`.

## Migration Synchronization

Migrations in `desktop/database/migrations/`, `web/database/migrations/`, and `mobile/database/migrations/` **must remain byte-for-byte identical**. The `.githooks/pre-commit` hook blocks commits if any target diverges.

## Tables

### `users`
Stores local user accounts authenticated via PBKDF2-HMAC-SHA256 (`ring`).
- Seeded default admin: `alex` / `alex123`.

### `categories`
Stores asset classification categories.
- Strictly **UPPERCASE alphanumeric** (`A-Z`, `0-9`, single spaces; no special characters).
- Case-insensitive unique (`name` and `slug`).
- Maximum **20** categories enforced in `shared/store.rs`.
- Automatically linked 1:1 with every Vault folder name (`games` -> `GAMES`, `nao_acredito` -> `NAO ACREDITO`, etc.).

### `vaults`
Stores managed Vault folders located strictly under `exports/<snake_case>/`.
- 12 pre-seeded default vaults: `games`, `risadas`, `dancando`, `comemoracao`, `filmes`, `outros`, `nao_acredito`, `musicas`, `memes`, `tech`, `animais`, `engracado`.
- Each folder contains `video/` and `audio/` subfolders.

### `assets`
Stores every `.mp4` video and `.mp3` audio clip.
- `title` and disk filename stem (`file_name` without extension) are always identical (`4..=128` chars).
- Global uniqueness across all vaults and categories enforced before insert and rename.
- Tracks `vault_id`, `category_id`, `file_path`, `format`, `platform`, `source_url` (`extracted:<video_id>` for extracted MP3s), `duration_secs`, `width`, `height`, `size_bytes`, `thumbnail_path`, `created_at`, and `updated_at`.

### `app_prefs`
Key-value store for user preferences:
- `theme` (`dark` | `light`)
- `lang` (`en` | `pt` | `es`)
- `side_min` (`0` | `1`, collapsible sidebar state)
- `zoom_pct` (`80` | `100` | `120`)
- `fullscreen` (`0` | `1`)
- `auto_upgrade` (`0` | `1`)
- `volume_pct` (`0`..`100`, player volume, default `85`)
- `accent` (`green` default, `blue`, `red`, `orange`, `mono`, `purple`: color of the player controls, Library highlights and badges)
- `error_reports` (`1` default, `0`): automatic error reports; the GitHub token is not stored here (see [`error-reporting.md`](./error-reporting.md))
- `yt_dlp_path`, `ffmpeg_path`, `ffprobe_path`
- `yt_dlp_cookies_browser`, `yt_dlp_cookies_file`
- `default_vault_root`, `server_url`
