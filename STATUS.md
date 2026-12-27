# STATUS — DoClip

**Updated at:** 27/12/2026 12:30 BRT (`America/Sao_Paulo`)
**Version:** `v0.17.1` ready for merge in PR (`release/v0.17.1` -> `main`; `v0.17.0` currently published)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Completed in `v0.17.1`

- **Fixed Windows Scoop shim & NTFS junction failure under RedirectionGuard (Issues #14 & #15):**
  - Unwraps Scoop `.shim` files (when `args` is empty) and resolves NTFS junctions/symlinks component-by-component via `std::fs::read_link` in `shared/media.rs` (`resolve_binary` and `find_on_path`), skipping broken shims when another valid binary exists in `PATH` or `%LOCALAPPDATA%\DoClip\bin`.
  - Adds Windows `GetProcessMitigationPolicy(ProcessRedirectionTrustPolicy)` defense-in-depth in `shared/media.rs`: sanitizes child `PATH` junction entries and passes `--no-plugin-dirs` to `yt-dlp` when RedirectionGuard is enforced on the process.
  - Adds `#if VER >= EncodeVer(6, 7, 0) && VER < EncodeVer(6, 7, 4)` -> `RedirectionGuard=no` in `packaging/windows/doclip.iss` to prevent Inno Setup 6.7.0–6.7.3 from leaking RedirectionGuard to post-install child launches while keeping it enabled on 6.7.4+.
- **Renamed sidebar `Assistants` entry to `Agents`:**
  - Updated `ui.nav.assistants` in `shared/i18n.rs` (`Agents` in EN, `Agentes` in PT/ES) and updated Desktop RPA scenarios (`rpa/src/scenarios/{navigation,system}.rs`).

## Quality & Tests Verified for `v0.17.1`

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `web/` | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1` | OK (0 warnings) |
| `desktop/` | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1` | OK (0 warnings) |
| `mobile/` | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1` | OK (0 warnings) |
| `rpa/` | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings` | OK (0 warnings) |
| `CHANGELOG.md` | `python scripts/changelog.py check 0.17.1` | OK |

## Next steps (owner)

1. Review and merge the `chore(release): v0.17.1` PR (recommended: **Create a merge commit** so commit links in `CHANGELOG.md` stay valid on `main`).
2. Tag and push `v0.17.1` on `main` to publish the updated Windows/Linux/macOS release assets.
3. Optionally build and upload the signed Android APK (`doclip-android-arm64.apk`) and test on a physical Android device.
