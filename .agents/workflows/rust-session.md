---
description: Standard Rust development, review, and verification workflow for DoClip.
---

# Workflow: Rust Session (`DoClip`)

1. **Activate skills:** Read `.agents/skills/rust-best-practices/SKILL.md` and `.agents/skills/rust-review/SKILL.md` at the beginning of the session.
2. **Implement in `shared/` first:** Put pure domain logic, validation, auth, i18n, SQLite persistence, and media commands in `shared/` before wiring UI in `desktop/`, `web/`, and `mobile/`.
3. **Incremental UI <-> FigCraft (`design/v2/`) sync (only when UI changed):** Only when a delivery adds or modifies visible UI elements not yet documented in `design/v2/` (skip `design/` for backend, CLI, docs, test, or dependency-only changes), update only the affected screen builders in `design/v2/` (`desktop.py`, `mobile.py`, `ds.py`, etc.) instead of redrawing untouched screens from scratch, run `python design/v2/build_screens.py check` and regenerate the affected outputs, inspect the updated PNGs, and note the change in `design/v2/README.md` (see `.agents/rules/figcraft-design.md` and `.agents/workflows/design-session.md`).
4. **Build Web assets first (when Web UI changed):**
   ```powershell
   cmd /c "set PATH=%USERPROFILE%\.bun\bin;%PATH% && cd /d C:\dev\vault\web && bun run build"
   ```
5. **Verify all 3 Rust targets SEQUENTIALLY with `-j 1` and 0 warnings:**
   - `web/`: `cargo fmt && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1`
   - `desktop/`: `cargo fmt && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1`
   - `mobile/`: `cargo fmt && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1`
6. **Run E2E suite before releases:**
   ```powershell
   cmd /c "C:\dev\vault\run-e2e-real.bat"
   ```
7. **Landing page copy & Desktop screenshots rule (`site/`, `README.md`):** When editing the commercial landing page in `site/`, follow `.agents/rules/landing-page-copy.md` — avoid technical/developer jargon (`FFmpeg`, `yt-dlp`, `SQLite`, `GPUI`, `Slint`, `snake_case`, etc.) in general user-facing copy (keeping technical details strictly inside the dedicated `#mcp` developer section) and wrap terminal snippets without horizontal scroll. Whenever refreshing product screenshots for `site/public/images/` and `README.md`, **always capture them from the current native Desktop app (`doclip-desktop.exe`)** running against an isolated AI-generated demo sandbox (never from the web app).
8. **Sequential Release-per-PR, UI/Docs/Site/Skills Sync, Dependency Freshness & Review:** Before closing any `release/vX.Y.Z` PR, ALWAYS check and bump dependencies to their latest compatible stable versions across `web/` (Rust + Bun), `desktop/` (Rust), `mobile/` (Rust, keeping `slint`/`slint-kit` aligned), `site/` (Bun), and Windows installer tooling (`Inno Setup`), confirm that all UI, feature, CLI/MCP, pipeline, and packaging changes are synchronized in `design/v2/` (FigCraft), `site/`, `README.md`, `docs/`, `.agents/skills/`, and `.agents/rules/` (`.agents/rules/docs-and-site-sync.md`), then re-verify `bun run typecheck/test/build` and sequential `cargo fmt/clippy/test -j 1` (plus `packaging/windows/test-installer.ps1` on Windows). Every new Pull Request targeting `main` MUST represent the next sequential release (`vX.Y.Z` -> `vX.(Y+1).0`, branch `release/vX.Y.Z`, PR title `chore(release): vX.Y.Z`) with synchronized version bumps (`desktop/`, `web/`, `mobile/`, `AndroidManifest.xml`, `build-all-release.bat`, `site/src/pages/index.astro`), updated `CHANGELOG.md` and `STATUS.md`, and `rust-review` diff audit. Verify `git status` contains zero binaries/media/databases, commit in Conventional micro-commits (`.agents/rules/changelog.md`), and publish via GitHub Releases, with the notes from `CHANGELOG.md`, after merging with a merge commit.
9. **Post-release local `.exe` sync (mandatory):** After every GitHub Release (`vX.Y.Z`) completes, refresh `desktop/doclip-desktop.exe`, `desktop/doclip-desktop-vX.Y.Z.exe` (cleaning obsolete older `doclip-desktop-v*.exe`), and `web/doclip-web.exe` from the published release (or local `--release` build) and verify `desktop/doclip-desktop.exe --version` for immediate local Windows testing.
