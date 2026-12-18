# STATUS — DoClip

**Updated at:** 18/12/2026 09:20 BRT (`America/Sao_Paulo`)
**Version:** `v0.10.0` (PR #5 -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.10.0` — PR #5)

- **Download Workbench Layout & Web-Style Vertical Dropdowns (Tri-Target):** Reordered all 5 platform download screens (`YouTube`, `X.com`, `Reddit`, `Instagram`, `TikTok`) across Desktop, Web, and Mobile so file-saving metadata (clean `File Name` title with rules tooltip, format, vertical dropdown selectors for Destination Folder and Category, and resolved destination path) appears directly below the URL input, with the video preview placed last at the bottom.
- **History Download Link + Live Asset Actions (Tri-Target):** Added synchronized SQLite migration `2026_12_18_000003_add_history_source_and_asset.rs` across `desktop/`, `web/`, and `mobile/` to store `source_url`, `asset_id`, and `file_path` in `activity_history`. Download history entries now show the original link with a **Copy Link** button, and existing non-deleted assets display **Play** and **View in Folder** (plus OS Explorer reveal on Desktop) buttons that automatically disappear once an asset is deleted.
- **Desktop MCP Typography (+50% at 100% Zoom):** Scaled all headings, subheadings, body copy, JSON snippets, buttons, and MCP page header typography by +50% at normal zoom and stacked stdio/HTTP config panels vertically for clean readability.
- **Standalone On-Device Mobile `yt-dlp` Engine (Android ARM64):** Implemented `LocalYtDlpEngine.java`, `android:extractNativeLibs="true"`, and `mobile/scripts/bundle-ytdlp-apk.ps1` to embed CPython 3.12, QuickJS, FFmpeg/FFprobe, and `yt-dlp` inside the APK for zero-config standalone downloads without requiring a PC Server URL, plus one-tap OTA `yt-dlp` updates in Mobile Settings and complete English documentation in `docs/mobile-ytdlp-architecture.md`.
- **Interactive Trim Range Bar & Movable Visual Crop Box (Tri-Target):** Draggable Start/End handles, movable trim window, live red playhead, real-time `[start, end]` looping, and freely repositionable crop boxes across Desktop, Web, and Mobile.
- **Synchronized `v0.10.0` Metadata & CI Guards:** Bumped all 3 targets to `0.10.0` (`versionCode="4"`), updated `CHANGELOG.md`, `.githooks/pre-commit`, `.github/workflows/ci.yml`, `desktop/build-release.bat`, and `mobile/build-apk.bat`.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `web/` (frontend + Rust) | `bunx tsc --noEmit` + `bun run build` + `cargo fmt --check` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 tests) |
| `desktop/` (Rust GPUI) | `cargo fmt --check` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` (incl. MCP + FFmpeg E2E) | OK (0 warnings, 21 tests) |
| `mobile/` (Rust Slint + Android Java) | `cargo fmt --check` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` + `javac` (`android-35`) | OK (0 warnings, 9 tests) |
| Hygiene | Migration byte-parity (3 migrations), `.bat` CRLF check, zero binaries/media in Git | OK |
