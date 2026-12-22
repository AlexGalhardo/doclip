---
name: sync-release
description: Compiles and publishes synchronized DoClip releases (Desktop Windows, Web Laravel Rust, and Mobile Android APK) to GitHub Releases.
---

# Skill: Synchronized Tri-Target Release

1. **Pre-release Checklist:**
   - Confirm `bun run build` succeeds in `web/`.
   - Confirm `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, and `cargo test -j 1` pass sequentially with 0 warnings across `web/`, `desktop/`, and `mobile/`.
   - Run `run-e2e-real.bat` to verify both local FFmpeg pipeline and live multi-platform downloads.
2. **Version Bump & Metadata:**
   - Bump `version` in `desktop/Cargo.toml`, `web/Cargo.toml`, and `mobile/Cargo.toml`.
   - Update the default `DOCLIP_RELEASE_TAG` in `build-all-release.bat` (preserving **CRLF** line endings).
   - Write the `CHANGELOG.md` section with `python scripts/changelog.py draft origin/main..HEAD`, check it with `python scripts/changelog.py check X.Y.Z` (`.agents/rules/changelog.md`), and cleanly overwrite `STATUS.md` with an `America/Sao_Paulo` timestamp.
   - Commit, push the `release/vX.Y.Z` branch, open the PR and merge it with a merge commit (never squash or rebase).
3. **Build & Publish:**
   - Ensure `RUSTC_WRAPPER=sccache` and `rust-lld.exe` are on `PATH` for fast local compilation.
   - Run `build-all-release.bat --publish` (builds Web, Desktop, and Mobile APK with the same `DOCLIP_BUILD_STAMP`, titles the release `vX.Y.Z`, takes the notes from `CHANGELOG.md`, and uploads all 3 artifacts via `gh release create`).
4. **Post-release Verification & Local `.exe` Refresh (Mandatory):**
   - Refresh local Windows binaries for immediate local testing: update `desktop/doclip-desktop.exe`, `desktop/doclip-desktop-<tag>.exe` (removing obsolete older `desktop/doclip-desktop-v*.exe` files), and `web/doclip-web.exe` from the published GitHub Release (`gh release download <tag>`) or local `--release` build.
   - Smoke-test `desktop/doclip-desktop.exe --version` and `desktop/doclip-desktop-<tag>.exe --version`.
   - Verify all release assets via `gh release view <tag>`.
   - Commit and push updated `Cargo.lock` files if modified by the version bump.
