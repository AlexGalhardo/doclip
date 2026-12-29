---
description: Standard Rust development, review, and verification workflow for DoClip.
---

# Workflow: Rust Session (`DoClip`)

1. **Activate skills:** Read `.agents/skills/rust-best-practices/SKILL.md` and `.agents/skills/rust-review/SKILL.md` at the beginning of the session.
2. **Implement in `shared/` first:** Put pure domain logic, validation, auth, i18n, SQLite persistence, and media commands in `shared/` before wiring UI in `desktop/`, `web/`, and `mobile/`.
3. **Build Web assets first (when Web UI changed):**
   ```powershell
   cmd /c "set PATH=%USERPROFILE%\.bun\bin;%PATH% && cd /d C:\dev\vault\web && bun run build"
   ```
4. **Verify all 3 Rust targets SEQUENTIALLY with `-j 1` and 0 warnings:**
   - `web/`: `cargo fmt && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1`
   - `desktop/`: `cargo fmt && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1`
   - `mobile/`: `cargo fmt && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1`
5. **Run E2E suite before releases:**
   ```powershell
   cmd /c "C:\dev\vault\run-e2e-real.bat"
   ```
6. **Landing page copy rule (`site/`):** When editing the commercial landing page in `site/`, follow `.agents/rules/landing-page-copy.md` — avoid technical/developer jargon (`FFmpeg`, `yt-dlp`, `SQLite`, `GPUI`, `Slint`, `snake_case`, etc.) in general user-facing copy (keeping technical details strictly inside the dedicated `#mcp` developer section) and wrap terminal snippets without horizontal scroll.
7. **Sequential Release-per-PR, Dependency Freshness & Review:** Before closing any `release/vX.Y.Z` PR, ALWAYS check and bump dependencies to their latest compatible stable versions across `web/` (Rust + Bun), `desktop/` (Rust), `mobile/` (Rust, keeping `slint`/`slint-kit` aligned), `site/` (Bun), and Windows installer tooling (`Inno Setup`), then re-verify `bun run typecheck/test/build` and sequential `cargo fmt/clippy/test -j 1` (plus `packaging/windows/test-installer.ps1` on Windows). Every new Pull Request targeting `main` MUST represent the next sequential release (`vX.Y.Z` -> `vX.(Y+1).0`, branch `release/vX.Y.Z`, PR title `chore(release): vX.Y.Z`) with synchronized version bumps (`desktop/`, `web/`, `mobile/`, `AndroidManifest.xml`, `build-all-release.bat`, `site/src/pages/index.astro`), updated `CHANGELOG.md` and `STATUS.md`, and `rust-review` diff audit. Verify `git status` contains zero binaries/media/databases, commit in Conventional micro-commits (`.agents/rules/changelog.md`), and publish via GitHub Releases, with the notes from `CHANGELOG.md`, after merging with a merge commit.
8. **Post-release local `.exe` sync (mandatory):** After every GitHub Release (`vX.Y.Z`) completes, refresh `desktop/doclip-desktop.exe`, `desktop/doclip-desktop-vX.Y.Z.exe` (cleaning obsolete older `doclip-desktop-v*.exe`), and `web/doclip-web.exe` from the published release (or local `--release` build) and verify `desktop/doclip-desktop.exe --version` for immediate local Windows testing.
