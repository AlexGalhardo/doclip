# DoClip — Project Status

Last updated: **2026-12-29 21:38 BRT (`America/Sao_Paulo`)**
Current release: **`v0.19.0`** (PR [#23](https://github.com/AlexGalhardo/doclip/pull/23), branch `release/v0.19.0` -> `main`)

---

## Shipped in `v0.19.0`

- **31+ sites & any public video webpage:** expanded `yt-dlp` support with 26 additional official sites plus generic public webpage fallback, updated UI placeholders, CLI, MCP, and docs.
- **Advanced media pipeline:** section downloads, SponsorBlock segment removal, rate-limit & proxy controls, playlist item selection, URL deduplication, and GIF export.
- **3-hour ceiling (`10800s`) & explicit download size previews:** raised maximum video/media duration from 2 hours to 3 hours (up to 180×60s split parts) and added explicit estimated file-size previews per video quality (`1080p`, `720p`, etc.) and per audio format (`MP3`, `M4A`, `AAC`, `FLAC`, `WAV`, `OGG`, `OPUS`) across Desktop, Web, Mobile, CLI, and MCP.
- **Manual-only categories capped at 100:** playlists and batch downloads no longer auto-create categories; users manage up to `100` manual UPPERCASE alphanumeric categories.
- **Exports & CLI:** history export in 5 formats (JSON, CSV, Markdown, HTML, PDF), playlist/artist ZIP/RAR export, complete `doclip` CLI, and fixed `doclip audio <asset_id>` to honor `--name`, `--playlist`, and `--category`.
- **Windows Inno Setup 7.1.1 installer & CI:** switched Inno Setup download to official GitHub release URL (`jrsoftware/issrc`), bundled `doclip.exe` CLI, and verified isolated localhost installer audit (`packaging/windows/test-installer.ps1`).
- **Android Mobile fixes:** automatic YouTube bot-gate fallback (`YouTubeFallback.java` + unit test in CI) and fresh upstream `yt-dlp` bundling in `mobile/scripts/bundle-ytdlp-apk.ps1`.
- **Desktop UI polish & RPA QA Human improvements:** added UIA accessibility labels across mini-player, download status tag, studio, split60, and library; localized uncategorized clip label (`EN`/`PT`/`ES`); refreshed library/editor views on navigation; optimized `rpa/` pacing, added the 31-site + HLS/DASH + webpage matrix (`download-all-sites`), and created `rpa/CHECKLIST.md`.
- **Docs, site & FigCraft sync:** updated `README.md`, `site/`, `design/v2/`, `docs/`, `.agents/rules/`, and `.agents/skills/`.

---

## Verification Summary (`v0.19.0`)

- `web/` frontend: `bun run typecheck` PASS, `bun test` (60/60) PASS, `bun run build` PASS.
- `site/`: `bun run build` PASS.
- `web/`, `desktop/`, `mobile/`, `rpa/` Rust: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (0 warnings), and `cargo test` PASS.
- Android Java helpers: `ZipModesTest` PASS, `YouTubeFallbackTest` PASS.
- `python scripts/changelog.py check 0.19.0` PASS.

---

## Next Session (`v0.20.0`)

1. **Finish RPA QA Human (`rpa/`) to 100% deterministic pass rate:**
   - Stabilize intermittent Windows `#32770` file-dialog focus/timing in `mini-music` and `library` scenarios under `--background`.
   - Complete live-link verification across all 31 official sites in `rpa/CHECKLIST.md`.
2. **Android APK release upload (when on a machine with `DOCLIP_ANDROID_KEYSTORE`):**
   - Run `mobile/build-apk.bat` with the release signing env vars (`docs/release-workflow.md`) and attach `doclip-android-arm64.apk` via `gh release upload v0.19.0 mobile/doclip-mobile.apk#doclip-android-arm64.apk --clobber`.
