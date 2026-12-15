---
name: sync-release
description: Compiles and publishes synchronized MemeVault releases (Desktop Windows, Web Laravel Rust, and Mobile Android APK) to GitHub Releases.
---

# Skill: Synchronized Tri-Target Release

1. **Pre-release Checklist:**
   - Confirm `bun run build` succeeds in `web/`.
   - Confirm `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, and `cargo test -j 1` pass sequentially with 0 warnings across `web/`, `desktop/`, and `mobile/`.
   - Run `run-e2e-real.bat` to verify both local FFmpeg pipeline and live multi-platform downloads.
2. **Version Bump & Metadata:**
   - Bump `version` in `desktop/Cargo.toml`, `web/Cargo.toml`, and `mobile/Cargo.toml`.
   - Update the default `MEMEVAULT_RELEASE_TAG` in `build-all-release.bat` (preserving **CRLF** line endings).
   - Update `CHANGELOG.md` and cleanly overwrite `STATUS.md` with an `America/Sao_Paulo` timestamp.
   - Commit and push to `origin main`.
3. **Build & Publish:**
   - Ensure `RUSTC_WRAPPER=sccache` and `rust-lld.exe` are on `PATH` for fast local compilation.
   - Run `build-all-release.bat --publish` (builds Web, Desktop, and Mobile APK with the same `MEMEVAULT_BUILD_STAMP`, titles the release `"Build DD-MM-YYYY HH:mm"`, and uploads all 3 artifacts via `gh release create`).
4. **Post-release Verification:**
   - Smoke-test `desktop/memevault-desktop_<stamp>.exe --version`.
   - Verify all 3 release assets via `gh release view <tag>`.
   - Commit and push updated `Cargo.lock` files if modified by the version bump.
