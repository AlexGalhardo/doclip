# DoClip — Project Status

Last updated: **2026-12-30 17:50 BRT (`America/Sao_Paulo`)**
Current release: **`v0.20.0`** (branch `release/v0.20.0` -> `main`, PR #25)

---

## Shipped in `v0.20.0`

- **Convert (Video, Audio, GIF, Compression):** shared FFmpeg conversion engine (`shared/convert.rs`) supporting MP4, WebM, MKV, MOV, GIF, MP3, WAV, FLAC, Ogg, AAC, M4A, AIFF, AMR, WMA, CRF quality presets, and audio bitrate controls across Web, Desktop GPUI, and Mobile Slint.
- **Transcribe (Local Whisper AI):** shared local Whisper transcription engine (`shared/transcribe.rs`) with on-demand model downloads (`tiny`, `base`, `small`, `medium`, `large-v3`), auto/PT/EN/ES language selection, and TXT/SRT/VTT/JSON exports across Web, Desktop, and Mobile.
- **Licenses (`Licenses`) & Standalone Report Bug (`Report Bug`):** dedicated OSS licenses screen (`shared/licenses.rs`) and standalone bug-report & error-logs screen with one-click copy-all-logs and GitHub Issues link (removed from inline Settings).
- **Unified Navigation & Ecosystem Links:** consistent Go Back (`ArrowLeft`) header button on every screen and `<hr/>` Ecosystem links (`Toolsusy`, `Stuarty`) across Web, Desktop, and Mobile, backed by updated FigCraft `design/v2/` specs.
- **Desktop `v0.20.0` Screenshots, Site & README:** added repeatable `doclip-rpa screenshots` capture against an isolated AI demo sandbox and refreshed all 8 native Desktop screenshots in `site/public/images/` (`library`, `home`, `download`, `editor`, `reels-mobile`, `convert`, `transcribe`, `learn`), updated `README.md`, `site/src/pages/index.astro`, and `site/src/components/OpenBox.astro` (`3:00:00` ceiling).
- **Release `v0.20.0` Packaging & Site:** bumped `Cargo.toml` / `Cargo.lock`, `AndroidManifest.xml`, Inno Setup `doclip.iss`, `build-all-release.bat`, and `site/` direct download URLs to `v0.20.0`.

---

## Verification Summary (`v0.20.0`)

- `rpa/` (Native Windows Desktop QA Robot): **24/24 scenarios PASS** (100% UI & workflow coverage across auth, 2FA, sidebar + Go Back, library, playlists, delete guard, send-file, edit video, 60s reels, **Convert** Audio `-16 LUFS` end-to-end, **Transcribe**, history + 5 export formats, Agents/MCP, **Licenses**, **Report Bug**, Settings, mini-player, responsive sizes, and 4 whole-task workflows).
- `web/`: `bun run typecheck`, `bun test` (60/60), `bun run build`, `cargo fmt --check`, `cargo clippy --all-targets -j 1 -- -D warnings`, `cargo test -j 1` PASS.
- `desktop/`: `cargo fmt --check`, `cargo clippy --all-targets -j 1 -- -D warnings`, `cargo test -j 1` (223 unit + all integration tests) PASS.
- `mobile/`: `cargo fmt --check`, `cargo clippy --all-targets -j 1 -- -D warnings`, Slint ASCII/icon hygiene PASS; full `cargo test --locked` validated on CI.
- `site/`: `bun run build` PASS (all 8 `v0.20.0` screenshots + direct `v0.20.0` installer links).
- Hygiene: tri-target migrations & `logo.png` parity, CRLF `.bat` check, and `python scripts/changelog.py check 0.20.0` PASS.
