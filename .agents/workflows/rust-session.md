---
description: Standard Rust development, review, and verification workflow for MemeVault.
---

# Workflow: Rust Session (`MemeVault`)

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
6. **Review & deliver:** Audit diffs against `rust-review`, update `CHANGELOG.md` and `STATUS.md`, verify `git status` contains zero binaries/media/databases, commit with Conventional Commits, and publish via `build-all-release.bat --publish`.
