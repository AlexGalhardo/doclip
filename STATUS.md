# STATUS — DoClip

**Updated at:** 21/12/2026 10:19 BRT (`America/Sao_Paulo`)
**Version:** `v0.12.0` (branch `release/v0.12.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.12.0`)

- **Spotify-Style Library (`Biblioteca`) — Tri-Target Parity:** Added the new **Library / Biblioteca** sidebar destination across Desktop (`desktop/src/ui/library.rs`), Web (`/biblioteca` in `web/resources/js/Pages/Library.tsx`), and Mobile (`active-tab == 10` in `mobile/ui/app.slint` & `mobile/src/mobile.rs`). Uses existing `exports/.../` folders directly as Spotify-style Playlists organizing `.mp4` videos and `.mp3` audios with cover tiles, playlist hero banner, format filter pills (`All`, `Videos .mp4`, `Audios .mp3`), category filter pills, tracklist table, inline player toggle, and sticky bottom Now Playing bar.
- **Manage Playlists & Categories Modal (Rename, Bulk Move, Transfer & Delete):** Added a unified management modal across Desktop (`ActiveModal::ManageLibrary`), Web (`ManageLibraryModal.tsx`), and Mobile (`modal-kind == "manage-library"`) to rename playlists (`exports/` folders), rename UPPERCASE categories, bulk-move all items between playlists or categories, and transfer all items to a destination playlist/category before deleting (strictly respecting the session delete guard).
- **Shared Core (`shared/store.rs`, `shared/i18n.rs`):** Implemented `update_category`, `move_all_assets_between_vaults`, `move_all_assets_between_categories`, `delete_vault_with_transfer`, and `delete_category`, preserved Level-2 subfolder prefixes in `update_vault`, and added EN/PT/ES translations.
- **FigCraft Designs & Site/README Refresh:** Reorganized all FigCraft designs into structured subfolders (`design/desktop/`, `design/mobile/`, and `design/library/`), created new Light & Dark Spotify-style Library + Manage Modal designs via `figcraft-cli`, tracked `design/` in Git, updated `site/public/images/` and `README.md` with the new `v0.12.0` screens, tightened the landing page workflow/features copy, and removed the redundant closing CTA block.
- **Synchronized `v0.12.0` Metadata:** Bumped Desktop, Web, and Mobile crates (and `Cargo.lock` files) to `0.12.0`, Android `versionCode` to `6` (`versionName="0.12.0"`), `build-all-release.bat` to `v0.12.0`, and `site/src/pages/index.astro` direct installer links to `v0.12.0`.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` (Astro 7.5) | `bun run build` | OK |
| `web/` (frontend + Rust) | `bunx tsc --noEmit` + `bun run build` + `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 tests) |
| `desktop/` (Rust GPUI) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` (incl. MCP, Library transfer-delete, & FFmpeg E2E) | OK (0 warnings, 22 tests) |
| `mobile/` (Rust Slint) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` (incl. Library transfer-delete) | OK (0 warnings, 10 tests) |
| Hygiene | `rust-review` audit, `.bat` CRLF check, `design/` organized & tracked, zero binaries/media in Git | OK |
