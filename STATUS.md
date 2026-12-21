# STATUS — DoClip

**Updated at:** 21/12/2026 15:41 BRT (`America/Sao_Paulo`)
**Version:** `v0.14.0` (branch `release/v0.14.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.14.0`)

- **MCP Server Full Feature Parity (25 Tools + 4 Live Resources):** Upgraded `desktop/src/services/mcp.rs` from 11 tools / 2 resources to **25 autonomous JSON-RPC 2.0 tools** and **4 live resources** (`stdio --mcp` + local HTTP `127.0.0.1:7337/mcp`) covering every `v0.12.0` and `v0.13.0` capability:
  - **Playlists & Covers:** `rename_vault`, `move_all_assets_between_vaults`, `delete_vault` (with optional `transfer_to_vault_id` and safe `remove_disk_files: false` default), `set_playlist_cover`, `clear_playlist_cover`.
  - **Categories:** `rename_category`, `move_all_assets_between_categories`, `delete_category` (with optional `transfer_to_category_id`).
  - **Uploads, Compression, Probing & Deletion Guard:** `upload_local_media` (auto-compressed into a chosen playlist or lazily into `exports/outros/`, `<= 10 min`), `compress_media` (batch FFmpeg compression skipping already-compressed `✓` assets), `probe_media_url` (pre-download inspection + 10-min limit check), `delete_asset` (requires explicit `confirm: true`), and enhanced `list_assets` with optional `compressed` filter.
  - **Settings & System:** `get_settings` and `update_settings` (`lang`, `theme`, `zoom_pct`, `auto_upgrade`, `auto_logout_mins`), exposing the auto-detected monitor `display_profile` and installed tool paths (`yt-dlp`, `ffmpeg`, `ffprobe`).
  - **New Live Resources:** `doclip://settings` and `doclip://stats` alongside `doclip://snapshot` and `doclip://history`.
- **MCP UI, Docs, Tests & Site Sync:** Updated `desktop/src/ui/mcp.rs`, `docs/mcp-server.md`, `site/src/pages/index.astro`, and expanded `desktop/tests/desktop_test.rs` to validate all 25 tools and 4 resources end-to-end.
- **Version Bump (`v0.14.0`):** Bumped `desktop/`, `web/`, `mobile/`, `AndroidManifest.xml` (`versionCode="8"`), `build-all-release.bat`, `site/src/pages/index.astro`, and `CHANGELOG.md`.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` (Astro 7.5) | `bun run build` | OK (1 page built) |
| `web/` (frontend + Rust) | `bunx tsc --noEmit` + `bun run build` + `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 14 tests) |
| `desktop/` (Rust GPUI) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` (incl. 25 MCP tools + 4 live resources) | OK (0 warnings, 29 tests, 1 ignored live E2E) |
| `mobile/` (Rust Slint) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 16 tests) |
| Hygiene | `.githooks/pre-commit` migration parity, `.bat` CRLF intact, zero binaries/media in Git | OK |
