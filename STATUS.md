# STATUS — DoClip

**Updated at:** 26/12/2026 18:02 BRT (`America/Sao_Paulo`)
**Version:** `v0.16.0` published; `v0.17.0` in progress (draft PR #13, `release/v0.17.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Current state

`v0.17.0` is in progress. The new site and the fixes of the audit are in PR #13. The new interface is being written for the three apps. The merge is the owner's.

| Work | State |
| :--- | :--- |
| New site, README and screenshots | Done |
| Fixes for the library, downloads, security, MCP, web, desktop and Android, and CI | In the PR, reviewed |
| New interface, designs approved in `design/v2/` | In progress: one agent for each app |
| Change of password, recovery codes and remembered user name | Not started |
| Docs, version, changelog, signed APK and final screenshots | Not started |

## Next steps

1. Review the new interface of each app against `design/v2/` and bring it into the PR.
2. Change of password and recovery codes, then the docs.
3. Try the signed APK on a real phone: update over an earlier version, download a video on the device, and cut a clip with sound.
4. Version `0.17.0`, `CHANGELOG.md`, final screenshots, and take the PR out of draft. The PR stays at 90 to 95 commits.

Work is organised as in `.agents/workflows/orchestrated-session.md`: the main session plans and reviews, Sonnet 5.6 high agents implement.

## Verified for `v0.17.0` so far

| Target | Local checks on Windows | Result |
| :--- | :--- | :--- |
| `web/` | typecheck, TypeScript tests, build, format, lint, `cargo test` | OK (91 Rust tests) |
| `desktop/` | format, lint, `cargo test` | OK (177 tests) |
| `mobile/` | format, lint, `cargo test` | OK (99 tests) |

CI passed on Windows, Linux, web and Android. The macOS job was cancelled because GitHub had no machine free, so macOS is not verified yet.

## Completed in `v0.16.0`

- **In-app update (Windows desktop):** the sidebar button downloads the official release asset with a 0–100% progress bar, checks its size and SHA-256 digest, replaces the running executable (or runs the installer for installed copies) and reopens the new version. Checked end to end on a temporary portable copy built as `0.14.0` that updated itself to the published `0.15.0`.
- **Sidebar:** the update control is a pulsing "Update to x.y.z" button; the sidebar is wider on ultrawide screens and fits any window size without scrolling.
- **Web security:** `/api/v1` and media routes require a session and CSRF token, the login page no longer receives saved credentials, an active 2FA cannot be overwritten, and the server listens on `127.0.0.1` by default.
- **Release notes:** every version in `CHANGELOG.md` and on GitHub Releases is one linked line per change (`scripts/changelog.py`, `.agents/rules/changelog.md`). Merge this PR with a merge commit, not squash.

## Known limits of `v0.16.0`

- Versions up to `0.15.0` have no in-app update: moving to `0.16.0` is one manual download.
- Web and Android show the new label but do not update themselves.
- Release binaries are not code signed, so Windows may show "unknown publisher" when the installer path elevates.
- The update digest comes from the same GitHub account as the binary, so it protects the transfer and the local file, not a compromised account.
- No rate limiting on web login, 2FA or recovery.
- The installer update path is covered by automated tests with a stand-in installer, not by a real installed copy.
- The Android first-launch crash fix from `0.14.0` is still not confirmed on a physical device.

## Quality & Tests Verified in `v0.16.0`

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` | `bun run build` | OK |
| `web/` | `bunx tsc --noEmit`, `bun test`, `bun run build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | OK (19 TS tests, 59 Rust tests, 0 warnings) |
| `desktop/` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | OK (106 Rust tests, 0 warnings) |
| `mobile/` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | OK (62 Rust tests, 0 warnings) |

Linux and macOS desktop builds are verified only by CI.
