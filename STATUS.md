# STATUS — DoClip

**Updated at:** 17/12/2026 11:58 BRT (`America/Sao_Paulo`)
**Version:** `v0.9.0` (PR #4 `release/v0.9.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.9.0` — PR #4 `release/v0.9.0`)

- **Sidebar Video Preview Context Reset (Tri-Target):** Switching between sidebar/drawer sections now stops active FFmpeg video/audio streams, frees GPU frame textures, and clears all asset/local/remote preview state across Desktop (`DoClipApp::navigate_to`), Web (`Download.tsx` platform effect + clean initial previews), and Mobile (`UiController::reset_media_preview_context`).
- **Soft Light Theme Redesign (Tri-Target):** Replaced heavy pure-black Light Mode borders with soft, airy gray surfaces (`#f8f9fb`/`#ffffff`), subtle borders (`#e2e6ec`/`#d5dbe3`), and balanced slate typography (`#1e293b`/`#64748b`) across Desktop, Web, and Mobile.
- **Visible Build Version (`Build 0.9.0`) & Clean Login (Tri-Target):** Added `Build 0.9.0` below the theme toggle on Login and below the signed-in user card in the sidebar/drawer, removed password placeholder dots, and cleaned the Android Login screen to show only the official DoClip blue logo.
- **`laravel-rust 0.4.0` Upgrade (Tri-Target):** Upgraded `laravel-rust` from `0.3.0` to `0.4.0` across `web/`, `desktop/`, and `mobile/`, audited against the bundled `0.4.0` upgrade guide with 0 breaking regressions.
- **Android APK & Safe-Area Fixes (`mobile/`):** Fixed Samsung Galaxy S20 FE safe-area dimensions (`status_bar_height`/`navigation_bar_height` fallback + `WindowInsets`), replaced raw Unicode symbols in `DoClipActivity.java` with ASCII escapes for Windows `javac`, synced `android/res/drawable/doclip.png` in `mobile/build-apk.bat`, and bumped Android `versionCode` to `3` (`versionName="0.9.0"`).

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` (Astro 7.5) | `bun run build` | OK |
| `web/` (frontend + Rust) | `bun run build` + `cargo fmt --check` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 tests) |
| `desktop/` (Rust GPUI) | `cargo fmt --check` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 19 tests) |
| `mobile/` (Rust Slint + Android) | `cargo fmt --check` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` + `mobile/build-apk.bat` | OK (0 warnings, 9 tests, APK `v0.9.0` ready) |
