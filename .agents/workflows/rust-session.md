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
7. **Review & deliver:** Audit diffs against `rust-review`, update `CHANGELOG.md` and `STATUS.md`, verify `git status` contains zero binaries/media/databases, commit with Conventional Commits, and publish via GitHub Releases.
8. **Post-release local `.exe` sync (mandatory):** After every GitHub Release (`vX.Y.Z`) completes, refresh `desktop/doclip-desktop.exe`, `desktop/doclip-desktop-vX.Y.Z.exe` (cleaning obsolete older `doclip-desktop-v*.exe`), and `web/doclip-web.exe` from the published release (or local `--release` build) and verify `desktop/doclip-desktop.exe --version` for immediate local Windows testing.
