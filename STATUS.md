# STATUS — DoClip

**Updated at:** 21/12/2026 11:21 BRT (`America/Sao_Paulo`)
**Version:** `v0.12.0` (branch `release/v0.12.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.12.0`)

- **Spotify-Style Library (`Biblioteca`) with Live `.mp4` Video Preview — Tri-Target Parity:** Added the new **Library / Biblioteca** sidebar destination across Desktop (`desktop/src/ui/library.rs`), Web (`/biblioteca` in `web/resources/js/Pages/Library.tsx`), and Mobile (`active-tab == 10` in `mobile/ui/app.slint` & `mobile/src/mobile.rs`). Uses existing `exports/.../` folders directly as Spotify-style Playlists organizing `.mp4` videos and `.mp3` audios with cover tiles, playlist hero banner, format filter pills (`All`, `Videos .mp4`, `Audios .mp3`), category filter pills, tracklist table, a dedicated live **Video Preview (`.mp4`)** panel, `.mp3` playback controls, and sticky bottom Now Playing bar.
- **Custom Playlist Cover / Logo Artwork + Strict Validation:** Added synchronized SQLite migration `2026_12_21_000004_add_vault_cover_image.rs` (`vaults.cover_image_path`) across Desktop, Web, and Mobile, with shared zero-dependency validation (`PNG/JPEG/WebP` magic-byte verification, `256×256`–`4096×4096 px`, ideal `512×512`/`1024×1024` `1:1`, max `5 MB`, ratio `≤ 1.5:1`), import/remove controls in Library Hero & Manage Modal, and cover preservation on folder rename.
- **Local Video/Audio Uploads (With or Without Playlist) & Smart Compression (`Comprimir Vídeos`):** Added local upload support for `.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, `.flv`, `.wmv` and `.mp3`, `.wav`, `.m4a`, `.ogg`, `.flac`, `.aac`, `.opus` into any pre-created playlist OR without a playlist (automatically saving into `exports/outros/`). Added synchronized SQLite migration `2026_12_21_000005_add_asset_compressed.rs` (`assets.compressed`), automatic FFmpeg compression on downloads & uploads, a batch **Compress Videos / Comprimir Vídeos** button, and a green `✓` check badge on every `.mp4` and `.mp3` already compressed so it is skipped automatically.
- **Public GitHub Releases (`latest`) Auto-Upgrade Monitor + Orange Sidebar CTA:** Enabled open-source GitHub `/releases/latest` SemVer checks across Desktop, Web (`/api/v1/updates/check`), and Mobile (`DoClipActivity.java`), polling automatically at session start and every 1 hour when Auto-Upgrade is active, and surfacing an eye-catching orange sidebar alert with an **Update / Atualizar** CTA button.
- **Settings `Auto-logout` Inactivity Dropdown (Default 30 min):** Added an **Auto-logout** selector in Settings across Desktop, Web, and Mobile with options **Never / Nunca**, **5 minutes**, **15 minutes**, **30 minutes (default selected)**, and **1 hour**, persisted in SQLite `app_prefs` and actively signing out idle sessions across all 3 targets.
- **Open-Source First-Time Setup, Strong Account Creation & 5 Backup Recovery Codes:** Added synchronized SQLite migration `2026_12_21_000006_create_user_backup_codes.rs` (`user_backup_codes`) across Desktop, Web, and Mobile. Fresh installs open an **Initial Account Setup / Create Account** flow enforcing live lowercase usernames (`4–16` chars), a live 5-rule strong password checklist (`>= 8` chars, `1` uppercase, `1` lowercase, `1` digit, `1` special char), and issuing **5 cryptographically random one-time backup recovery codes** (`XXXX-XXXX`, PBKDF2-HMAC-SHA256 hashed at rest) with Copy All, backup-code password reset, and seamless **Create Account <-> Sign In** buttons.
- **Manage Playlists & Categories Modal & FigCraft Designs:** Unified modal across Desktop, Web, and Mobile for cover import, playlist/category rename, bulk-move, and session-delete-guarded transfer & delete; updated Light & Dark FigCraft designs (`design/library/`), `site/public/images/`, and `README.md`.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` (Astro 7.5) | `bun run build` | OK |
| `web/` (frontend + Rust) | `bunx tsc --noEmit` + `bun run build` + `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 13 tests) |
| `desktop/` (Rust GPUI) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` (incl. MCP, Library, FFmpeg upload/compression, Auto-logout & Backup codes) | OK (0 warnings, 26 tests) |
| `mobile/` (Rust Slint) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` (incl. Library, Covers, Auto-logout & Backup codes) | OK (0 warnings, 15 tests) |
| Hygiene | `.githooks/pre-commit` migration parity, `.bat` CRLF intact, zero binaries/media in Git | OK |
