# STATUS — DoClip

**Updated at:** 29/12/2026 16:59 BRT (`America/Sao_Paulo`)
**Version:** `v0.19.0` — PR [#23](https://github.com/AlexGalhardo/doclip/pull/23) (`chore(release): v0.19.0`) open on branch `release/v0.19.0` targeting `main` (branched from `v0.18.1` / `f227ba4`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Everything Completed & Pushed to `origin/release/v0.19.0` (PR #23)

- **Core `v0.19.0` Features & Plans (`039`–`047` indexed in `plans/README.md`):**
  - `039` (`9cfa8d5`) — **31 named sites** (+26 new) + HLS/DASH + **any public `https://` video webpage** (`WebPage`, SSRF-safe) across `shared/`, `desktop/`, `web/`, `mobile/`, MCP, and CLI — **DONE**.
  - `040` (`3940fd4`) — Advanced media pipeline (`--section`, SponsorBlock remove/mark, `--rate`, `--proxy`, per-call cookies overrides, playlist `--items`, URL dedup, FFmpeg palette-optimized Video-to-GIF) — **DONE**.
  - `041` (`3d019eb`) — Complete `doclip` CLI binary (`desktop/src/bin/doclip.rs`, `desktop/src/cli/`, dispatch from `doclip-desktop`, E2E suite `desktop/tests/cli_test.rs`) — **DONE**.
  - `042` — Channel & playlist subscriptions — **TODO** (next release; requires SQLite migration + FigCraft mockups).
  - `043` — Browser bookmarklet & stream capture companion — **TODO**.
  - `044` (`c57885e`, `d261d38`) — **Inno Setup 7.1.1+** Windows installer (`packaging/windows/doclip.iss`, `packaging/windows/build-installer.bat`, `.github/workflows/release.yml`, `.github/workflows/ci.yml` smoke test) bundling `doclip-desktop.exe`, `doclip.exe` (with optional user `PATH` task), and `doclip-web.exe`, plus localhost audit script (`packaging/windows/test-installer.ps1`) — **DONE**.
  - `045` (`76e9ad0`) — **History Export** in `.txt`, `.csv` (UTF-8 BOM + formula guard), `.json`, `.xlsx` (pure-Rust OOXML), and `.pdf` (pure-Rust PDF 1.4 with clickable URI links) in `shared/history_export.rs` across Desktop, Web (`GET /api/v1/history/export`), Mobile, and CLI — **DONE**.
  - `046` (`76e9ad0`) — **Playlist & Artist Folder Archive Export** in `.zip` (pure-Rust streaming ZIP64 + `manifest.json`) and `.rar` (`rar`/WinRAR CLI) in `shared/archive_export.rs` across Desktop, Web (`GET /api/v1/vaults/{id}/export`), Mobile, and CLI — **DONE**.
  - `047` — Google Drive Cloud Backup feasibility study — **STANDBY** (awaits owner Google Cloud OAuth client + FigCraft UI mockups).
- **UI & i18n Polish (`1a10365`):**
  - Fixed outdated 5-site download link placeholder & error hints in `shared/i18n.rs` (Desktop + Mobile) and `web/resources/js/i18n.ts` (Web) in EN/PT/ES to reflect **31+ sites and any public video page**.
- **CI Fixes Pushed Just Now:**
  - `desktop/tests/cli_test.rs`: fixed `stats["playlists"]` assertion on a fresh isolated SQLite database (`0` playlists initially because `DEFAULT_VAULTS` is empty on fresh open-source installs; was mistakenly asserting `>= 12`).
  - `mobile/src/mobile.rs`: applied `cargo fmt` to the `on_export_vault_archive` callback so `cargo fmt --check` passes across all three crates (`desktop/`, `web/`, `mobile/`).
- **Design (`design/v2/`), Site (`site/`), `README.md`, `docs/`, Rules & Skills Synced (`14043e8`, `f9b526c`, `2f8dfe7`, `a1580e0`, `85de3a7`, `dbeff6b`, `af3eeca`):**
  - Permanent rules codified in `.agents/rules/docs-and-site-sync.md`, `.agents/rules/figcraft-design.md`, `.agents/rules/code-style-and-git.md`, `.agents/rules/tri-target-sync.md`, `.agents/rules/landing-page-copy.md`, `.agents/workflows/rust-session.md`, `.agents/workflows/design-session.md`, `.agents/workflows/orchestrated-session.md`, `.agents/skills/add-feature-tri-target/SKILL.md`, `.agents/skills/sync-release/SKILL.md`, `AGENTS.md`, and `GEMINI.md`.
  - Updated `README.md`, `site/` (`index.astro`, `ClipJourney.astro`, `OpenBox.astro`, `AgentSection.astro`), `docs/` (`media-tools.md`, `mcp-server.md`, `architecture.md`, `release-workflow.md`), and `.agents/skills/media-pipeline/SKILL.md`.
  - Updated `design/v2/` and regenerated all FigCraft renders (`build_screens.py check` 0 errors).
  - Captured fresh real **Desktop `v0.19.0`** screenshots (AI demo sandbox) and replaced all 6 desktop screenshots in `site/public/images/`.
- **Release `v0.19.0` Metadata & Dependencies:**
  - Frontend deps updated: `web/` (`vite 8.4.6`, `@vitejs/plugin-react 6.4.0`, `lucide-react 1.96.0`, `react 19.2`, `tailwindcss 4.2`, `typescript 5.9.3`, kept `@inertiajs/react 2.3.29` for `laravel-rust 0.4.0`), `site/` (`astro 7.5.4`, `vite 8.4.6`).
  - Version `0.18.1` → `0.19.0` bumped across `desktop/Cargo.toml` (+ `Cargo.lock`), `web/Cargo.toml` (+ `Cargo.lock`), `mobile/Cargo.toml` (+ `Cargo.lock`), `mobile/android/AndroidManifest.xml` (`versionCode="15"`, `versionName="0.19.0"`), `build-all-release.bat` (CRLF verified), `site/src/pages/index.astro`, and `CHANGELOG.md` (verified by `python scripts/changelog.py check 0.19.0`).

## Verification Matrix (PR #23 CI)

| Check / Target | Status | Notes |
| :--- | :--- | :--- |
| `Repo Hygiene (Migrations, Logo, Versions, CRLF)` | **PASS** | Validated in CI + local `changelog.py check 0.19.0` |
| `Validate Conventional Commit PR Title` | **PASS** | Validated in CI |
| `Secrets & Safety Checks` | **PASS** | Validated in CI |
| `Rust Advisories (web, desktop)` | **PASS** | Validated in CI |
| `JavaScript Advisories (web)` | **PASS** | Validated in CI |
| `Commercial Site (Astro 7.5 + Tailwind v4)` | **PASS** | Validated in CI |
| `Web Frontend (TypeScript + Vite + Tailwind v4)` | **PASS** | 60/60 tests + production bundle PASS in CI |
| `Web Backend (Rust fmt, clippy, unit & API tests)` | **PASS** | 174 tests, 0 warnings PASS in CI |
| `Desktop Linux / Windows / macOS (fmt, clippy, tests & FFmpeg E2E)` | **RE-RUNNING** | Previous run passed `fmt`, `clippy`, and all 206 lib tests; failed only at `cli_test.rs:53` (`playlists >= 12`) — **FIXED & PUSHED** |
| `Mobile Crate (Slint + Rust fmt, clippy & tests)` | **RE-RUNNING** | Previous run failed at `cargo fmt --check` (`mobile/src/mobile.rs`) — **FIXED & PUSHED**; verify `clippy` & `tests` on the new CI run |
| `rustfmt` check across `desktop/`, `web/`, `mobile/` | **PASS** | Verified locally (`cargo fmt --check` clean on all 3 crates) |

## Exact Steps to Resume on Another Computer

1. **Sync the branch locally:**
   ```bash
   git fetch origin
   git checkout release/v0.19.0
   git pull --ff-only origin release/v0.19.0
   git config core.hooksPath .githooks
   ```
2. **Check GitHub Actions CI on PR #23:**
   ```bash
   gh pr view 23
   gh pr checks 23
   ```
   - Confirm `Desktop Linux`, `Desktop Windows` (including Inno Setup 7.1.1 smoke test), `Desktop macOS`, and `Mobile Crate` (`fmt` + `clippy` + `tests`) are all **PASS**.
   - If `Mobile Crate` clippy/tests or the rest of `cli_test.rs` surfaces anything, fix it in a micro-commit (if a `fix:`/`feat:` commit is added, re-run `python scripts/changelog.py draft origin/main..HEAD`, update `CHANGELOG.md`, verify `python scripts/changelog.py check 0.19.0`, and update the PR body with `gh pr edit 23 --body-file ...`).
3. **Optional pre-merge checks on the new machine (recommended before tagging):**
   - Optional Rust `cargo update` pass (`web/` -> `desktop/` -> `mobile/`, keeping `laravel-rust 0.4.0` and `slint`/`slint-kit` pinned pair aligned) followed by sequential `-j 1` `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, and `cargo test --locked -j 1`.
   - Windows release binaries + auditable Inno Setup 7.1.1+ localhost installer test:
     ```powershell
     powershell -NoProfile -ExecutionPolicy Bypass -File .\packaging\windows\test-installer.ps1 -ReportPath .\dist\installer-audit-v0.19.0.json
     ```
   - Optional RPA QA run (`.\rpa\run.ps1 run --background`).
4. **Merge PR #23 & Publish `v0.19.0`:**
   - Merge PR #23 using a **merge commit** (NEVER squash or rebase — commit links in `CHANGELOG.md` depend on exact hashes):
     ```bash
     gh pr merge 23 --merge
     ```
   - Sync `main`, tag `v0.19.0` (triggers `.github/workflows/release.yml` for Windows Inno Setup 7.1.1 + portable `.exe` + `doclip.exe`, Linux `.deb`/AppImage, macOS `.dmg`) and/or run `build-all-release.bat --publish` for Android APK.
   - Refresh local Windows `.exe` files (`desktop/doclip-desktop.exe`, `desktop/doclip-desktop-v0.19.0.exe`, `web/doclip-web.exe`, removing obsolete `doclip-desktop-v*.exe`) and verify `desktop/doclip-desktop.exe --version`.
