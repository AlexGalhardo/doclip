---
description: Formatting, Git workflow, hooks, and release discipline for DoClip.
---

# Rule: Code Style, Git, and Releases

1. **Formatting:** Respect `.editorconfig` — 4-space indentation, UTF-8, LF for source/docs, CRLF for Windows `.bat` scripts.
2. **Git Hooks:** Keep `.githooks/` enabled via `git config core.hooksPath .githooks`. Never bypass hooks.
3. **Never commit artifacts or media:** `.exe`, `.apk`, `.sqlite*`, `.mp4`, `.mp3`, `.mkv`, `.webm`, `.env*`, and `.keystore` files are strictly ignored and blocked by pre-commit hooks. Keep `uploads/.gitkeep` and `exports/*/*/.gitkeep` tracked.
4. **Sequential Release-per-PR Workflow (Mandatory):** Every new Pull Request targeting `main` MUST be scoped as the next sequential SemVer release (`v0.9.0` -> `v0.10.0` -> `v0.11.0`, etc.), using branch naming `release/vX.Y.Z` (or a PR titled `chore(release): vX.Y.Z`), bumping `desktop/Cargo.toml`, `web/Cargo.toml`, `mobile/Cargo.toml`, `mobile/android/AndroidManifest.xml` (`versionCode` + `versionName`), `build-all-release.bat`, `site/src/pages/index.astro`, `CHANGELOG.md`, and `STATUS.md` (with `America/Sao_Paulo` timestamp) together in the PR before merge.
5. **Conventional Commits, micro-commits & SemVer:** Use Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`) on all commits and PR titles, one commit per change. Release PRs are merged with a merge commit, and the release notes list each commit with its link (`.agents/rules/changelog.md`).
6. **Local builds on Windows (8 GB RAM):** Always run Cargo commands sequentially (`web/` -> `desktop/` -> `mobile/`) with `-j 1`, `RUSTC_WRAPPER=sccache`, and `rust-lld.exe` on PATH.
7. **Mandatory post-release local `.exe` refresh:** Every time a GitHub Release (`vX.Y.Z`) is finalized, ALWAYS update the local ignored Windows executables (`desktop/doclip-desktop.exe`, `desktop/doclip-desktop-vX.Y.Z.exe`, and `web/doclip-web.exe` — removing obsolete older `desktop/doclip-desktop-v*.exe` files) via `gh release download vX.Y.Z` (or local `--release` build) and smoke-test `desktop/doclip-desktop.exe --version` so the user can immediately test the new release locally on Windows.
