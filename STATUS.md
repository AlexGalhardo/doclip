# STATUS — DoClip

**Updated at:** 16/12/2026 09:07 BRT (`America/Sao_Paulo`)
**Version:** `v0.6.0` (PR `release/v0.6.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.6.0` — PR `release/v0.6.0`)

- **Official rebrand to DoClip:** Renamed project, UI, docs, crates (`doclip-desktop`, `doclip-web`, `doclip-android`), SQLite default (`shared/doclip.sqlite`), migrations, Android package (`com.alexgalhardo.doclip`), git history, and GitHub repository (`AlexGalhardo/doclip`).
- **Retroactive SemVer & Keep a Changelog (`vukem` standard):** Rebuilt `v0.1.0` through `v0.5.0` retroactive GitHub Releases and `CHANGELOG.md` using `Changed` / `Added` / `Removed` / `Fixed` with linked micro-commit SHAs, and opened PR `chore(release): v0.6.0` from branch `release/v0.6.0` with `main` locked against direct commits/pushes.
- **MP4 Live Audio + YouTube-style Overlay Player:** Synchronized live `.mp4` audio playback on Desktop (`winmm.dll` `waveOut` + FFmpeg PCM) and Web, with Play/Pause, seek, mute/volume, clickable timeline, `0.5x–2x` speed cycle, and MP3 extraction overlaid directly inside the video frame.
- **Split Inspector Home UI (`home-v3-split-inspector`):** Generated 3 monochrome Home design proposals via FigCraft MCP in local ignored `design/` and implemented the selected Option 3 (`Split Inspector`) on Desktop and Web.
- **Pure Black & White Monochrome Theme:** Enforced pure Black (`#000000` bg / `#ffffff` text) in Dark Mode and pure White (`#ffffff` bg / `#000000` text) in Light Mode across Desktop, Web, and Mobile.
- **Automated Multi-OS GitHub Actions:** Added `.github/workflows/release.yml` (Windows x64, Linux x64, macOS arm64) and `.github/workflows/ci.yml` on the public `AlexGalhardo/doclip` repository.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `web/` (frontend) | `bun run build` (React + Inertia + Tailwind v4) | OK (`app.css` 46.57 kB, `app.js` 584.21 kB, 4.69s) |
| `web/` (Rust) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 tests) |
| `desktop/` (Rust) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 16 tests + offline E2E) |
| `mobile/` (Rust + Slint) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 8 tests) |
