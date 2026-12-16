---
description: Formatting, Git workflow, hooks, and release discipline for DoClip.
---

# Rule: Code Style, Git, and Releases

1. **Formatting:** Respect `.editorconfig` — 4-space indentation, UTF-8, LF for source/docs, CRLF for Windows `.bat` scripts.
2. **Git Hooks:** Keep `.githooks/` enabled via `git config core.hooksPath .githooks`. Never bypass hooks.
3. **Never commit artifacts or media:** `.exe`, `.apk`, `.sqlite*`, `.mp4`, `.mp3`, `.mkv`, `.webm`, `.env*`, and `.keystore` files are strictly ignored and blocked by pre-commit hooks. Keep `uploads/.gitkeep` and `exports/*/*/.gitkeep` tracked.
4. **Conventional Commits & SemVer:** Use Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`). Update `CHANGELOG.md` and cleanly overwrite `STATUS.md` (with `America/Sao_Paulo` timestamp) for every release.
5. **Local builds on Windows (8 GB RAM):** Always run Cargo commands sequentially (`web/` -> `desktop/` -> `mobile/`) with `-j 1`, `RUSTC_WRAPPER=sccache`, and `rust-lld.exe` on PATH.
6. **Mandatory post-release local `.exe` refresh:** Every time a GitHub Release (`vX.Y.Z`) is finalized, ALWAYS update the local ignored Windows executables (`desktop/doclip-desktop.exe`, `desktop/doclip-desktop-vX.Y.Z.exe`, and `web/doclip-web.exe` — removing obsolete older `desktop/doclip-desktop-v*.exe` files) via `gh release download vX.Y.Z` (or local `--release` build) and smoke-test `desktop/doclip-desktop.exe --version` so the user can immediately test the new release locally on Windows.
