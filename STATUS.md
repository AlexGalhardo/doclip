# STATUS — DoClip

**Updated at:** 29/12/2026 15:35 BRT (`America/Sao_Paulo`)
**Version:** `v0.19.0` in progress on branch `release/v0.19.0` (branched cleanly from synced `main` at `v0.18.1` / `f227ba4`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Completed & Verified in `release/v0.19.0`

- **Repository synced to `main` (`v0.18.1`, commit `f227ba4`)** and new release branch `release/v0.19.0` created.
- **New Plans created & indexed in `plans/README.md` (`039`–`047`):**
  - `039` — 31 named sites (+26 new: Facebook, Threads, Bluesky, Tumblr, Pinterest, Imgur, Vimeo, Dailymotion, Twitch, Kick, Rumble, Odysee, PeerTube, VK, Bilibili, Douyin, Xiaohongshu, Weibo, Kuaishou, Loom, TED, Internet Archive, SoundCloud, Mixcloud, Bandcamp, Streamable) + HLS/DASH + any public `https://` video webpage (`WebPage`, SSRF-safe) — **IMPLEMENTED & COMMITTED**.
  - `040` — Advanced media pipeline (`--section`, SponsorBlock remove/mark, `--rate`, `--proxy`, per-call cookies overrides, playlist `--items` selection, URL deduplication, and FFmpeg palette-optimized Video-to-GIF) — **IMPLEMENTED & COMMITTED**.
  - `041` — Complete `doclip` CLI binary (`desktop/src/bin/doclip.rs`, `desktop/src/cli/`, dispatch from `doclip-desktop`, E2E test suite `desktop/tests/cli_test.rs`) covering downloads, info, formats, sites, batch playlists, edit/cut/trim/crop, split60, audio extraction, GIF, compress, import, list, asset, playlist (incl. `.zip`/`.rar` export), category, history (incl. 5-format export), settings, stats, tools, and MCP — **IMPLEMENTED & CLIPPY CLEAN (0 warnings)**.
  - `042` — Channel & playlist subscriptions with scheduled checks — **PLANNED (`TODO`, requires synchronized SQLite migration + FigCraft mockups)**.
  - `043` — Browser bookmarklet & authenticated stream-capture companion — **PLANNED (`TODO`)**.
  - `044` — **Inno Setup 7.1.1** Windows installer upgrade (`packaging/windows/doclip.iss`, `packaging/windows/build-installer.bat`, `.github/workflows/release.yml` bundling `doclip.exe` + PATH task) + auditable localhost installer test script (`packaging/windows/test-installer.ps1`) — **IMPLEMENTED (Inno Setup 7.1.1 confirmed installed locally at `%LOCALAPPDATA%\Programs\Inno Setup 7\ISCC.exe`)**.
  - `045` — **History Export** in `.txt`, `.csv` (UTF-8 BOM + formula guard), `.json`, `.xlsx` (pure-Rust OOXML), and `.pdf` (pure-Rust PDF 1.4 with WinAnsi accents + clickable URI links) in `shared/history_export.rs` across Desktop, Web (`GET /api/v1/history/export`), Mobile, and CLI — **IMPLEMENTED & VERIFIED ON WEB**.
  - `046` — **Playlist & Artist Folder Archive Export** in `.zip` (pure-Rust streaming ZIP with ZIP64 + `manifest.json`) and `.rar` (native `Rar.exe`/WinRAR CLI, confirmed installed locally at `C:\Program Files\WinRAR\Rar.exe`) in `shared/archive_export.rs` across Desktop, Web (`GET /api/v1/vaults/{id}/export`), Mobile, and CLI — **IMPLEMENTED & VERIFIED ON WEB**.
  - `047` — **Google Drive Cloud Backup & Folder Sync** feasibility study & tri-target architecture (`drive.file` non-restricted scope, OAuth 2.0 + PKCE per target, 8 MiB resumable uploads, encrypted refresh tokens) — **PLANNED (`STANDBY`, awaits owner Google Cloud OAuth client + FigCraft UI mockups)**.
- **Dependency Freshness Rule added permanently** to `AGENTS.md`, `.agents/rules/code-style-and-git.md`, `.agents/workflows/rust-session.md`, and `.agents/skills/sync-release/SKILL.md`.
- **Frontend dependencies updated to latest compatible stable versions:**
  - `web/`: `vite 8.4.6`, `@vitejs/plugin-react 6.4.0`, `lucide-react 1.96.0`, `react 19.2`, `tailwindcss 4.2`, `typescript 5.9.3` (kept `@inertiajs/react 2.3.29` for `laravel-rust` v2 protocol parity) — `bun run typecheck`, **60/60 Bun tests**, and `bun run build` passed.
  - `site/`: `astro 7.5.4`, `vite 8.4.6` — `bun run build` passed.

## Verification Completed So Far

| Target / Suite | Result |
| :--- | :--- |
| `site/` (`bun update && bun run build`) | **OK** (`astro 7.5.4`) |
| `web/` frontend (`bun run typecheck`, `bun run test`, `bun run build`) | **OK** (60/60 tests, 254 expects) |
| `web/` Rust (`cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1`) | **OK** (174 tests incl. GIF FFmpeg, `.zip`/`.rar`, all 5 history export formats; 0 warnings) |
| `desktop/` Rust (`cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`) | **OK** (0 warnings; `cargo test` paused due to quota handoff) |
| `mobile/` Rust | Pending in next session |
| Inno Setup 7.1.1 localhost audit (`packaging/windows/test-installer.ps1`) | Pending release binary build in next session |
| RPA Human QA Robot (`.\rpa\run.ps1`) + MCP live verification | Pending in next session |

## Exact Next Steps to Resume in the Next Session

Run these sequentially on branch `release/v0.19.0` (remember MSVC env: `call "%LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat"`, `RUSTC_WRAPPER=sccache`, `rust-lld.exe` on `PATH`, `-j 1`):

1. **Update Rust dependencies (`cargo update`) & check latest stable crate versions** across `web/`, `desktop/`, and `mobile/` (keeping `slint`/`slint-kit` pinned pair compatible) and commit `chore(deps): update Rust crates to latest compatible stable versions`.
2. **Run full sequential Rust verification (0 warnings):**
   - `web/`: `cargo fmt --check && cargo clippy --locked --all-targets -j 1 -- -D warnings && cargo test --locked -j 1`
   - `desktop/`: `cargo fmt --check && cargo clippy --locked --all-targets -j 1 -- -D warnings && cargo test --locked -j 1` (executes `cli_test`, `mcp_test`, `playlist_jobs_test`, etc.)
   - `mobile/`: `cargo fmt --check && cargo clippy --locked --all-targets -j 1 -- -D warnings && cargo test --locked -j 1`
3. **Build release binaries (`web/target/release/doclip-web.exe`, `desktop/target/release/doclip-desktop.exe`, `desktop/target/release/doclip.exe`) and run the auditable Inno Setup 7.1.1 localhost installer test:**
   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File .\packaging\windows\test-installer.ps1 -ReportPath .\dist\installer-audit-v0.19.0.json
   ```
   Confirm all checks pass (ISCC `7.1.1`, silent install, SHA-256 parity of all 3 `.exe`s, `doclip.exe sites --json`, `doclip.exe stats --json`, `doclip.exe history --export pdf`, silent uninstall with 0 leftovers) and clean up ignored `dist/` if untracked.
4. **Run RPA Human QA Robot & MCP end-to-end audit** against the freshly built `doclip-desktop.exe`:
   - `.\rpa\run.ps1 run --background` (and verify new UI elements: Download 31+ site detection, History Export `.txt`/`.csv`/`.json`/`.xlsx`/`.pdf` dropdown, Library playlist `.zip`/`.rar` export menu items, plus MCP `probe_media_url` / `download_media` with auto-detected platform).
5. **Finalize `v0.19.0` release commit & open PR:**
   - Bump version `0.18.1` -> `0.19.0` across `desktop/Cargo.toml`, `web/Cargo.toml`, `mobile/Cargo.toml`, `mobile/android/AndroidManifest.xml` (`versionCode` +1 -> `15`, `versionName="0.19.0"`), `build-all-release.bat` (keep CRLF), and `site/src/pages/index.astro`.
   - Generate & check release notes with `python scripts/changelog.py draft origin/main..HEAD`, paste into `CHANGELOG.md`, verify `python scripts/changelog.py check 0.19.0`.
   - Update `STATUS.md` with final verification results & Brasília timestamp, commit `chore(release): v0.19.0`.
   - Push `release/v0.19.0` (`git push -u origin release/v0.19.0`) and open PR `chore(release): v0.19.0` targeting `main` with `gh pr create` (body generated by `python scripts/changelog.py draft origin/main..HEAD`).
