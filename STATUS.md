# STATUS — DoClip

**Updated at:** 18/12/2026 13:35 BRT (`America/Sao_Paulo`)
**Version:** `v0.11.0` (branch `release/v0.11.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.11.0`)

- **Web-Style Vertical Dropdowns & Cleaner Home (`Vault`) — Tri-Target:** Upgraded the Home filter bar across Desktop (`gpui_kit::component::popover::Popover` + `dropdown_caret` + scrollable vertical rows with checkmarks in `desktop/src/ui/vault.rs`) and Mobile (clean vertical dropdown menus for Folder, Category, and Format in `mobile/ui/app.slint` and `mobile/src/mobile.rs`), and removed the redundant horizontal folder tabs pill strip (`All Folders (...)` / per-folder pills) across Desktop, Web (`web/resources/js/Pages/Vault.tsx`), and Mobile while keeping asset counts and disk usage inside the vertical Folder dropdown.
- **Android Standalone APK Bundler Fix (`mobile/scripts/bundle-ytdlp-apk.ps1`):** Fixed `$PSScriptRoot` default-parameter resolution under Windows PowerShell 5.1 so `mobile/build-apk.bat` embeds the standalone `yt-dlp` + CPython 3.12 + QuickJS + FFmpeg runtime automatically with zero extra flags.
- **Synchronized `v0.11.0` Metadata:** Bumped Desktop, Web, and Mobile crates (and `Cargo.lock` files) to `0.11.0`, Android `versionCode` to `5` (`versionName="0.11.0"`), `build-all-release.bat` to `v0.11.0`, and `site/src/pages/index.astro` direct installer links to `v0.11.0`.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` (Astro 7.5) | `bun run build` | OK |
| `web/` (frontend + Rust) | `bunx tsc --noEmit` + `bun run build` + `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 tests) |
| `desktop/` (Rust GPUI) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` (incl. MCP + FFmpeg E2E) | OK (0 warnings, 21 tests) |
| `mobile/` (Rust Slint) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 tests) |
| Hygiene | `rust-review` diff audit, `.bat` CRLF check, zero binaries/media in Git | OK |
