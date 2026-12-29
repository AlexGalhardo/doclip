# STATUS — DoClip

**Updated at:** 29/12/2026 16:08 BRT (`America/Sao_Paulo`)
**Version:** `v0.19.0` — PR [#23](https://github.com/AlexGalhardo/doclip/pull/23) opened from branch `release/v0.19.0` targeting `main` (branched from `v0.18.1` / `f227ba4`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Completed & Committed in `release/v0.19.0`

- **Plans `039`–`047` created & indexed in `plans/README.md`:**
  - `039` — 31 named sites (+26 new) + HLS/DASH + any public `https://` video webpage (`WebPage`, SSRF-safe) — **DONE**.
  - `040` — Advanced media pipeline (`--section`, SponsorBlock remove/mark, `--rate`, `--proxy`, per-call cookies overrides, playlist `--items` selection, URL dedup, FFmpeg palette-optimized Video-to-GIF) — **DONE**.
  - `041` — Complete `doclip` CLI binary (`desktop/src/bin/doclip.rs`, `desktop/src/cli/`, dispatch from `doclip-desktop`, E2E tests `desktop/tests/cli_test.rs`) — **DONE**.
  - `042` — Channel & playlist subscriptions with scheduled checks — **TODO** (requires synchronized SQLite migration + FigCraft mockups).
  - `043` — Browser bookmarklet & authenticated stream-capture companion — **TODO**.
  - `044` — **Inno Setup 7.1.1** Windows installer upgrade (`packaging/windows/doclip.iss`, `packaging/windows/build-installer.bat`, `.github/workflows/release.yml`, `.github/workflows/ci.yml` smoke test) + auditable localhost test script (`packaging/windows/test-installer.ps1`) — **DONE**.
  - `045` — **History Export** in `.txt`, `.csv` (UTF-8 BOM + formula guard), `.json`, `.xlsx` (pure-Rust OOXML), and `.pdf` (pure-Rust PDF 1.4 with WinAnsi accents + clickable URI links) in `shared/history_export.rs` across Desktop, Web (`GET /api/v1/history/export`), Mobile, and CLI — **DONE**.
  - `046` — **Playlist & Artist Folder Archive Export** in `.zip` (pure-Rust streaming ZIP with ZIP64 + `manifest.json`) and `.rar` (native `Rar.exe`/WinRAR CLI) in `shared/archive_export.rs` across Desktop, Web (`GET /api/v1/vaults/{id}/export`), Mobile, and CLI — **DONE**.
  - `047` — **Google Drive Cloud Backup & Folder Sync** feasibility study & architecture — **STANDBY** (awaits owner Google Cloud OAuth client + FigCraft UI mockups).
- **Dependency Freshness Rule codified** in `AGENTS.md`, `.agents/rules/code-style-and-git.md`, `.agents/workflows/rust-session.md`, and `.agents/skills/sync-release/SKILL.md`.
- **Frontend dependencies updated to latest compatible stable versions:**
  - `web/`: `vite 8.4.6`, `@vitejs/plugin-react 6.4.0`, `lucide-react 1.96.0`, `react 19.2`, `tailwindcss 4.2`, `typescript 5.9.3` (kept `@inertiajs/react 2.3.29` for `laravel-rust 0.4.0` protocol parity).
  - `site/`: `astro 7.5.4`, `vite 8.4.6`.
- **CI Windows smoke test fixed (`d261d38`):** updated `.github/workflows/ci.yml` to Inno Setup 7.1.1 and bundled `doclip.exe` (`/DCliExe`) to match `packaging/windows/doclip.iss`.
- **UI, Docs, Site, Skills & Rules Sync (`design/v2/`, `site/`, `README.md`, `docs/`, `.agents/`):**
  - Codified permanent mandatory sync rules in `.agents/rules/docs-and-site-sync.md`, `.agents/rules/code-style-and-git.md`, `.agents/rules/tri-target-sync.md`, `.agents/rules/landing-page-copy.md`, `.agents/workflows/rust-session.md`, `.agents/workflows/design-session.md`, `.agents/workflows/orchestrated-session.md`, `.agents/skills/add-feature-tri-target/SKILL.md`, `.agents/skills/sync-release/SKILL.md`, `AGENTS.md`, and `GEMINI.md`.
  - Updated `README.md`, `site/` (`index.astro`, `ClipJourney.astro`, `OpenBox.astro`, `AgentSection.astro` — `astro build` passed), `docs/` (`media-tools.md`, `mcp-server.md`, `architecture.md`, `release-workflow.md`), and `.agents/skills/media-pipeline/SKILL.md` for `v0.19.0` (31+ sites + any video page, GIF, 5-format history export, `.zip`/`.rar` playlist export, `doclip` CLI, Inno Setup 7.1.1).
  - Updated `design/v2/` FigCraft generator scripts (`desktop.py`, `mobile.py`, `ds.py` updated for `lucide-react 1.96` `.mjs` + alias re-exports, `design/v2/README.md`) and regenerated all `.figcraft`, PNG/JPG renders, 12 monitor packs, and contact sheets (`build_screens.py check`, `main`, `monitors`, `overview.py` — 0 errors; updated PNGs visually inspected).
- **Release `v0.19.0` metadata synchronized:** bumped `desktop/Cargo.toml`, `web/Cargo.toml`, `mobile/Cargo.toml` (+ matching `Cargo.lock` root versions), `mobile/android/AndroidManifest.xml` (`versionCode=15`, `versionName="0.19.0"`), `build-all-release.bat` (CRLF preserved), `site/src/pages/index.astro`, and `CHANGELOG.md` (verified by `python scripts/changelog.py check 0.19.0`).

## Verification & Rust Review Status

| Target / Suite | Result |
| :--- | :--- |
| `scripts/` (`unittest` + `changelog.py check 0.19.0` + `.bat` CRLF + parity) | **OK** |
| `site/` (`bun update && bun run build`) | **OK** (`astro 7.5.4`) |
| `web/` frontend (`bun run typecheck`, `bun run test`, `bun run build`) | **OK** (60/60 tests, 254 expects) |
| `web/` Rust (`cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1`) | **OK** (174 tests, 0 warnings) |
| `desktop/` Rust (`cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`) | **OK** (0 warnings) |
| Rust diff review (`shared/history_export.rs`, `shared/archive_export.rs`, `desktop/src/cli/`, `web/src/http/handlers/api.rs`, `desktop/src/services/mcp.rs`) | **OK** (all `/api/v1/*` export routes guarded by `RequireSession` + `PreventRequestForgery`; pure-Rust ZIP/XLSX/PDF safe with zero `unsafe`) |
| GitHub Actions CI (`web-rust`, `desktop-windows`, `desktop-linux`, `desktop-macos`, `mobile-rust`, `rust-advisories`, `repo-hygiene`) | Triggered on PR `chore(release): v0.19.0` |

## Pending Local QA / Post-PR Follow-up (Optional before Merge)

1. Monitor GitHub Actions CI checks on PR `chore(release): v0.19.0` and fix any platform-specific issue if reported.
2. Optionally run local `desktop/` + `mobile/` `cargo test --locked -j 1`, release binary build + Inno Setup 7.1.1 localhost audit (`packaging/windows/test-installer.ps1`), and RPA QA (`.\rpa\run.ps1 run --background`).
3. Merge PR with **merge commit** (`gh pr merge --merge`, never squash), tag/publish `v0.19.0`, and refresh local `desktop/doclip-desktop.exe`, `desktop/doclip-desktop-v0.19.0.exe`, and `web/doclip-web.exe`.
