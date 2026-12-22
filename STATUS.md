# STATUS — DoClip

**Updated at:** 22/12/2026 09:05 BRT (`America/Sao_Paulo`)
**Version:** `v0.15.0` (branch `release/v0.15.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Current state

Release `v0.15.0` is implemented, verified across `web/`, `desktop/`, `mobile/`, and `site/`, visually inspected on a `1366×768` Windows monitor (`work_area: 1366×728`), and prepared for PR merge to `main`.

## Completed in `v0.15.0`

- **1366×768 UI harmony & screenshot audit:**
  - Captured and audited all screens before and after on `1366×768` (`1311×676` client area, `1327×715` outer window centered cleanly at `(20, 7)..(1347, 722)` with zero taskbar overlap).
  - Updated `DisplayProfile::initial_window_size` and compact-tier layout tokens in `shared/domain.rs` and `web/resources/js/display.ts`.
  - Kept 3-column side-by-side studio layouts above the fold on `1366×768` for **Edit Video** and **60 Seconds** (`desktop/src/ui/studio.rs`).
  - Eliminated Library rail `CATEGORIES` header clipping (`desktop/src/ui/library.rs`), preview metadata timestamp wrap (`desktop/src/ui/preview.rs`), Download folder dropdown centering (`desktop/src/ui/download.rs`), oversized MCP compact typography (`desktop/src/ui/mcp.rs`), and vertical Settings accent bloat (`desktop/src/ui/configuracoes.rs`).
  - Recorded guide mockups in `design/screens-v0.15-harmony/`.
- **Clean Login, Encrypted Remember Credentials & 100% Offline 2FA (Tri-target parity):**
  - Removed `"alex"` prefill from Login across `desktop/src/ui/login.rs`, `web/resources/js/Pages/Login.tsx`, and `mobile/ui/app.slint` / `mobile/src/mobile.rs` so fresh installs start with completely empty inputs.
  - Added opt-in **"Remember username & password"** backed by `AES-256-GCM` local encryption (`shared/auth.rs`, `shared/store.rs`, `.doclip_local.key` gitignored).
  - Added **100% offline RFC 6238 TOTP 2FA** (Google Authenticator / Aegis / Authy compatible) with synchronized migration `2026_12_22_000007_add_user_totp.rs`, offline QR code rendering (`qrcode` -> GPUI `RenderImage`, Web inline SVG, Slint `Image`), Base32 manual key copy, Settings enable/disable management, Login 2FA verification step, and single-use backup code fallback.
- **Updated README & Site Showcase Images:**
  - Replaced all 5 images in `site/public/images/` (`doclip-library.png`, `doclip-home.png`, `doclip-download.png`, `doclip-editor.png`, `doclip-reels-mobile.png`) with fresh borderless `v0.15.0` UI screenshots.
  - Refreshed local ignored `desktop/doclip-desktop.exe` and `desktop/doclip-desktop-v0.15.0.exe` (cleaning obsolete `doclip-desktop-v0.14.0.exe`).

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` | `bun run build` | OK (Astro static build) |
| `web/` | `bun test`, `bun run build`, `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, `cargo test -j 1` | OK (17 TS tests, 53 Rust tests, 0 warnings) |
| `desktop/` | `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, `cargo test -j 1`, `cargo build --release -j 1` | OK (77+ Rust tests + E2E + 2FA/remember/1366x768 tests, 0 warnings) |
| `mobile/` | `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, `cargo test -j 1` | OK (61 Rust tests incl. 6 JNI contract tests, 0 warnings) |
| Parity | All 7 SQLite migrations + `assets/logo.png` verified byte-for-byte identical across `desktop/`, `web/`, `mobile/` | OK |
