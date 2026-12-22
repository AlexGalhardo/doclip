# STATUS — DoClip

**Updated at:** 22/12/2026 18:25 BRT (`America/Sao_Paulo`)
**Version:** `v0.16.0` (branch `release/v0.16.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Current state

Release `v0.16.0` is implemented and verified across `web/`, `desktop/`, `mobile/`, and `site/`, and is waiting for PR review. It is not merged, tagged or published.

## Completed in `v0.16.0`

- **In-app update (Windows desktop):** the sidebar button downloads the official release asset with a 0–100% progress bar, checks its size and SHA-256 digest, replaces the running executable (or runs the installer for installed copies) and reopens the new version. Checked end to end on a temporary portable copy built as `0.14.0` that updated itself to the published `0.15.0`.
- **Sidebar:** the update control is a pulsing "Update to x.y.z" button; the sidebar is wider on ultrawide screens and fits any window size without scrolling.
- **Web security:** `/api/v1` and media routes require a session and CSRF token, the login page no longer receives saved credentials, an active 2FA cannot be overwritten, and the server listens on `127.0.0.1` by default.
- **Release notes:** every version in `CHANGELOG.md` and on GitHub Releases is one linked line per change (`scripts/changelog.py`, `.agents/rules/changelog.md`). Merge this PR with a merge commit, not squash.

## Known limits

- Versions up to `0.15.0` have no in-app update: moving to `0.16.0` is one manual download.
- Web and Android show the new label but do not update themselves.
- Release binaries are not code signed, so Windows may show "unknown publisher" when the installer path elevates.
- The update digest comes from the same GitHub account as the binary, so it protects the transfer and the local file, not a compromised account.
- No rate limiting on web login, 2FA or recovery.
- The installer update path is covered by automated tests with a stand-in installer, not by a real installed copy.
- The Android first-launch crash fix from `0.14.0` is still not confirmed on a physical device.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` | `bun run build` | OK |
| `web/` | `bunx tsc --noEmit`, `bun test`, `bun run build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | OK (19 TS tests, 59 Rust tests, 0 warnings) |
| `desktop/` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | OK (106 Rust tests, 0 warnings) |
| `mobile/` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | OK (62 Rust tests, 0 warnings) |

Linux and macOS desktop builds are verified only by CI.
