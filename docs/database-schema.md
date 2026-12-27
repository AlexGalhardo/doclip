# Database Schema

DoClip uses **SQLite** in WAL mode (`PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;`) managed through `laravel-rust` migrations.

## Default Location

Desktop and Web use the first of these that applies (`choose_db_path` in `shared/store.rs`):

1. The path given with `--db`.
2. `DATABASE_URL`, then `DOCLIP_DB_PATH`.
3. In a source checkout, `<workspace>/shared/doclip.sqlite` (shared across Desktop, Web, and local Mobile previews).
4. An existing database beside the executable: `shared/doclip.sqlite`, then `doclip.sqlite`.
5. An existing database in the user folder.
6. For a new library, on Windows: beside the executable when that folder is writable (portable copy) and not under
   Program Files.
7. For a new library otherwise: the user folder.

| System | User folder |
| :--- | :--- |
| Windows | `%LOCALAPPDATA%\DoClip` |
| macOS | `~/Library/Application Support/DoClip` |
| Linux | `$XDG_DATA_HOME/doclip`, or `~/.local/share/doclip` |

`exports/`, `uploads/` and `thumbnails/` are created beside the database (`exports/` and `uploads/` beside `shared/` when
it is in a folder with that name), whichever way the database was chosen. DoClip never moves an existing library. When the one beside the executable is in a
read-only folder, Desktop stops with a message that names it instead of starting an empty one.

### Moving a library

Close DoClip and move the whole folder: `doclip.sqlite` (with `-wal` and `-shm` when they exist), `exports/`, `uploads/` and
`thumbnails/` together. Rows hold full paths, and at startup `relink_moved_library` rewrites the ones whose file is missing
in the old place and present beside the database. It works each time the library changes folder or drive letter, never moves
or deletes a file, and leaves a clip that is in neither place as it is. A copy keeps using the original files while they
exist.

On macOS, versions up to 0.16.0 kept the library inside `DoClip.app`. It is still used, but replacing the app deletes it.
Before updating, move those files out of `DoClip.app/Contents/MacOS` to the user folder above.

## Migration Synchronization

Migrations in `desktop/database/migrations/`, `web/database/migrations/`, and `mobile/database/migrations/` **must remain byte-for-byte identical**. The `.githooks/pre-commit` hook blocks commits if any target diverges.

## Tables

### `users`
Stores local user accounts authenticated via PBKDF2-HMAC-SHA256 (`ring`, 600,000 iterations for new hashes; older hashes are upgraded on sign-in).
- No account is seeded. Every account created by the app is an administrator; databases from before 0.17 keep the `alex` account those versions created.

### `user_security`
Per-user security state (`user_id` primary key with `ON DELETE CASCADE` to `users(id)`). A missing row means all zeros.
- `session_version`: incremented when the password changes or is reset with a backup code, invalidating older sessions.
- `last_totp_step`: last accepted 30-second TOTP time step, preventing code replay.
- `failed_attempts` and `retry_after` (unix seconds): consecutive failed sign-in or 2FA/backup-code attempts and backoff window (5, 10, 20, 40, capped at 60 seconds).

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
