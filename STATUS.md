# STATUS — DoClip

**Updated at:** 26/12/2026 20:12 BRT (`America/Sao_Paulo`)
**Version:** `v0.16.0` published; `v0.17.0` in progress (draft PR #13, `release/v0.17.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Current state

Work on `v0.17.0` is **paused in the middle of three tasks**, to be continued in another session with another assistant. No agent is running. Everything is committed.

| Work | State |
| :--- | :--- |
| New site, fixes of the audit, CI, designs in `design/v2/` | In the PR |
| New interface: web | In the PR, reviewed |
| New interface: desktop | Theme, menu and Library reviewed, not in the PR. Other screens started |
| New interface: Android | Five tabs and Library reviewed on the emulator, not in the PR. Other screens started |
| Change of password and backup codes | Started in the shared code; nothing compiled or reviewed |
| Remembered user name, date library, docs, screenshots, release | Not started |

## How to continue (Gemini or any other assistant)

The three tasks are in **git worktrees**: normal folders of this same repository, each on its own branch. `git worktree list` shows them. The three branches are also on GitHub as a backup; on another computer, create the folders with `git worktree add ../doclip-wt/core advisor/core` (the same for `mobile` and `web`).

| Task | Folder | Branch | Plan | Last reviewed commit |
| :--- | :--- | :--- | :--- | :--- |
| Desktop interface | `C:/dev/doclip-wt/core` | `advisor/core` | `plans/028-ui-v2-desktop.md` | `a8d21c3` |
| Android interface | `C:/dev/doclip-wt/mobile` | `advisor/mobile` | `plans/029-ui-v2-android.md` | `e5e9af3` |
| Password and backup codes | `C:/dev/doclip-wt/web` | `advisor/web` | `plans/018-change-password-and-recovery.md` | start of the branch |

1. Open the assistant in the folder of the task, for example `cd C:/dev/doclip-wt/core` and then `gemini`. One assistant for each folder.
2. Read, in this order: `AGENTS.md`, `C:/dev/doclip/plans/HANDOFF.md` (what is done, what is left and what the review asked for), the plan of the task and `C:/dev/doclip/plans/handoff/EXECUTOR.md` (rules for executors). The plans are in the release branch, `C:/dev/doclip/plans`, not in the worktrees.
3. The last commit of each branch, `chore: save unfinished work, not compiled or reviewed`, may not compile. Look at it with `git show HEAD`, then run `git reset --soft HEAD~1` to have its files back as changes, and go on.
4. Work and commit in that folder only. Build one app at a time, with the same `CARGO_TARGET_DIR` for the three folders.
5. Review and test a finished task, then bring its commits into `release/v0.17.0` in `C:/dev/doclip` with cherry-pick, never with a merge.

If the assistant only reads files inside the folder it was opened in, start it with access to `C:/dev/doclip` too (Gemini CLI: `gemini --include-directories C:/dev/doclip`).

First message to use: *"Read STATUS.md and plans/HANDOFF.md in C:/dev/doclip and continue the task of this folder."*

**Do not:**

- delete the worktrees or the `advisor/*` and `backup/*` branches before the release;
- touch the owner's library (`exports/`, `uploads/`, `shared/doclip.sqlite`);
- merge the PR: that is the owner's decision.

## Next steps

1. Finish, review and bring in the desktop and Android interfaces and the change of password, then its screens on desktop and Android.
2. Remember only the user name, replace the date library, and update the docs (plans 020, 019 and 016).
3. New screenshots of the three apps in `README.md` and on the site, with the Blender films and never the owner's videos.
4. Version `0.17.0`, `CHANGELOG.md`, signed APK, and take the PR out of draft. The PR has 81 commits and ends with 90 to 95; its text has the format of the release notes.
5. The owner tries the signed APK on a real phone: update over an earlier version, download a video on the device, and cut a clip with sound.

## Verified for `v0.17.0` so far

| Target | Local checks on Windows | Result |
| :--- | :--- | :--- |
| `web/` | typecheck, TypeScript tests, build, format, lint, `cargo test` | OK (100 Rust tests) |
| `desktop/` | format, lint, `cargo test` | OK (177 tests) |
| `mobile/` | format, lint, `cargo test` | OK (99 tests) |

CI passed on Windows, macOS, Linux, web and Android.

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
