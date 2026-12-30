---
name: sync-release
description: Compiles and publishes synchronized DoClip releases (Desktop Windows, Web Laravel Rust, and Mobile Android APK) to GitHub Releases.
---

# Skill: Synchronized Tri-Target Release

1. **Pre-release Checklist (including Dependency Freshness & UI/Docs/Site Sync):**
   - **UI <-> FigCraft (`design/v2/`), `site/`, `README.md`, `docs/`, `.agents/skills/` & `.agents/rules/` sync:** If any screen, button, menu, modal, capability, CLI/MCP tool, pipeline, or packaging step changed in this release, update `design/v2/` via FigCraft incrementally for undocumented UI changes, refresh `site/` copy and **native Desktop app (`doclip-desktop.exe`) screenshots** (using an isolated AI demo sandbox, following `.agents/rules/landing-page-copy.md` + `bun run build`), update root `README.md`, and sync affected `docs/`, `.agents/skills/`, and `.agents/rules/` before opening the release PR (`.agents/rules/docs-and-site-sync.md`).
   - Check and bump dependencies to their latest compatible stable versions across `web/` (`bun outdated` / `bun update` + `cargo update`), `site/` (`bun outdated` / `bun update`), `desktop/` (`cargo update`), `mobile/` (`cargo update`, keeping `slint`/`slint-kit` aligned), and Windows installer tooling (`Inno Setup` latest stable in `packaging/windows/doclip.iss` and `.github/workflows/release.yml`).
   - Confirm `bun run typecheck`, `bun run test`, and `bun run build` succeed in `web/` and `bun run build` succeeds in `site/`.
   - Confirm `cargo fmt --check`, `cargo clippy --locked -j 1 --all-targets -- -D warnings`, and `cargo test --locked -j 1` pass sequentially with 0 warnings across `web/`, `desktop/`, and `mobile/`.
   - Run `packaging/windows/test-installer.ps1` on Windows to audit the Inno Setup installer end-to-end and run `run-e2e-real.bat` when verifying live links.
2. **Version Bump & Metadata:**
   - Bump `version` in `desktop/Cargo.toml`, `web/Cargo.toml`, and `mobile/Cargo.toml`.
   - Update `releaseVersion` in `site/src/pages/index.astro` so the landing-page OS download buttons point directly to `/releases/download/vX.Y.Z/<installer>` (never `/releases/latest`), and verify `cd site && bun run build`.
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
