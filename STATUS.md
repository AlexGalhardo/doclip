# STATUS — DoClip

**Updated at:** 16/12/2026 12:38 BRT (`America/Sao_Paulo`)
**Version:** `v0.8.0` (PR `release/v0.8.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.8.0` — PR `release/v0.8.0`)

- **Mobile Monochrome Redesign & S20 FE Non-Fullscreen Safe-Area:** Redesigned all 10 Android Slint screens (`Login`, `Home / Vault`, `Navigation Drawer`, `Multi-Platform Downloader`, `Edit Video`, `60 Seconds Auto-Split`, `History`, `Settings`, `Modals & Safe Toast`) in pure monochrome with a 3-band safe-area shell (`safe-inset-top` + safe viewport + `safe-inset-bottom`) driven by live Android `WindowInsets` (`statusBars + displayCutout` and `navigationBars`), and converted the native Android `VideoView` player dialog out of fullscreen so headers, toasts, footers, and controls never collide with the punch-hole camera or native 3-button navigation bar.
- **Desktop Global `F11` Fullscreen Shortcut:** Added a global `F11` keystroke interceptor in `DesktopRoot` (active across Login and Workspace, supporting `Fn+F11` while ignoring `Ctrl/Alt/Shift+F11`) and documented the `F11` shortcut directly in the Settings screen across `en`, `pt`, and `es`.
- **Commercial Landing Page (`site/`):** Narrowed the navbar and page container widths by 20% (`960px`/`928px`), updated the hero headline and subtitle copy for YouTube, TikTok, Instagram Reels, X.com, and Reddit, and linked all 4 hero OS download buttons directly to the `v0.8.0` installer artifacts (`.exe`, `.dmg`, `.deb`, `.apk`).
- **Automated Multi-OS Release & Android APK:** Coordinated `v0.8.0` version bumps across Desktop, Web, Mobile (`Cargo.toml` + `AndroidManifest.xml`), and Site, publishing Windows Inno Setup `.exe`, macOS `.dmg`, Linux `.deb` + `.AppImage`, portable archives, and native Android `doclip-android-arm64.apk`.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` (Astro 7.5) | `bun run build` | OK |
| `web/` (frontend + Rust) | `bun run build` + `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings) |
| `desktop/` (Rust GPUI) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 18 tests) |
| `mobile/` (Rust Slint + Android) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` + `cargo apk2 build` | OK (0 warnings, 9 tests) |
