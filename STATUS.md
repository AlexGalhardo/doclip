# STATUS — DoClip

**Updated at:** 27/12/2026 01:28 BRT (`America/Sao_Paulo`)
**Version:** `v0.16.0` published; `v0.17.0` in progress (draft PR #13, `release/v0.17.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Current state

Work is **paused** (usage quota). No agent is running. Everything is committed and on GitHub: this branch and the three `advisor/*` branches.

| Work | State | Where |
| :--- | :--- | :--- |
| New site, fixes of the audit, CI, designs | Done | In the PR |
| New interface: web | Done. The changes of 27/12 (sign-in, sidebar, full height) are not opened in the browser by the reviewer yet | PR; `advisor/web` `13c7066`, `712da7f` |
| New interface: desktop (028) | Done, reviewed in the open app | In the PR |
| New interface: Android (029) | Delivered. Reviewed on the emulator; one defect left (below) | `advisor/mobile`, `37354b8` to `f1dc9cc` |
| Change of password and backup codes (018) | Shared code and web done and reviewed. Desktop and Android screens missing | `advisor/web`, `ffc03f6` to `9da232b` |
| No ready-made `alex` account (032) | Delivered, tests pass by the report; **not reviewed** | `advisor/web`, `3b6d0f7` |
| Playlists and channels through MCP (031) | Written; **last checks missing, not reviewed** | `advisor/core`, `4d97f99` to `17794c1` |
| Reddit without cookies, site check (034) | Not started; the way was found and tested by hand (in the plan) | - |
| QA robot (033) | Planned | - |
| `design/` up to date with the app (035) | Planned | - |

## Where to continue, in this order

1. **Android (029).** Tested on the emulator over the older app: data kept, five tabs, Settings, player, floating video, cut saved, handles, light theme, Portuguese. Left:
   - Enter in the **password** field does not sign in (the "Sign in" button does). Cause not found: `commit-requested` of the `KitTextField` is not called there; the code of the field is `slint-kit-slint-0.9.0/ui/input.slint`, line 663. Check the same in Create account and Recover.
   - The floating video is black while paused, after leaving Edit (`PlayerSession.attach` already seeks; look at why it is not enough).
   - Test APK with the debug key: `C:/dev/doclip-wt/_session/doclip-mobile-ui-v2-full.apk`, next to the Reddit pages saved for plan 034 (`reddit-pages/`).
2. **Review 032 and the web screens** in `advisor/web`: read `git show 3b6d0f7`, open the web app with a new database and with an old one that has `alex`.
3. **Bring both lanes into this branch** with `plans/handoff/groupadd.py`, joined by subject: Android in 4 commits, 018 in 2, web screens in 1, 032 in 1. Known conflicts: `auth::DEFAULT_USERNAME` is gone and `DEFAULT_PASSWORD` is now
   `OLD_PUBLIC_PASSWORD`; `desktop/src/ui/login.rs` (first run) and `configuracoes.rs`; `mobile/src/mobile.rs`, `mobile/ui/app.slint`; texts of `shared/i18n.rs`. Then test the three apps.
4. **Finish 031** in `advisor/core` (`git show 17794c1` has the list, step by step). Written: safe temporary names, one encoding for MP3, listing, parallel job, the four tools, the text of Assistants, docs. Passed: 28 media tests and 10 of the job.
   Missing: give the new stdin test a deadline for the reply and run it; format, lint and all tests of the three apps (the changes in `mobile.rs` and in the Java were never compiled); the real check with a small Blender playlist, with error reports off; the review. Look at `ensure_seeded`, which now gives a
   category to root folders only. Also double the `%` in the `-o` template of single downloads (`shared/media.rs`). Then **034**.
5. **Practical test of 031**, through MCP only: first one playlist of `youtube.com/@TwoStepsFromHell-Official` in a separate folder; then the 36 playlists as MP3 in the owner's library, in one parent folder, with a copy of the database made before and a check that v0.16.0 still
   opens it. Report: number of tracks, size, time, failures. The music is protected: never in the repository, the site or the screenshots.
6. **Password and backup-code screens** on desktop and Android (with the accounts-off condition of 032); then plans 020, 019 and 016.
7. **035** (design files), **033** (QA robot) and the defects it finds.
8. New screenshots of the three apps in `README.md` and on the site, with the Blender films and never the owner's videos.
9. Version `0.17.0`, `CHANGELOG.md`, signed APK, PR out of draft. The PR ends with 90 to 95 commits (GitHub shows at most 100): join the documentation commits at the end. Refresh its text with `plans/handoff/prbody.sh`.
10. The owner tries the signed APK on a real phone: update over an earlier version, download a video on the device, cut a clip with sound.

## Decisions of the owner on 27/12

- The sign-in and account screens are the form alone: centred logo and title, no subtitle, no pictures, no card.
- The sidebar ends with the theme on its own line, then the user with the version (`v0.16.0`) below the name and the sign-out button on the right. No "..." menu.
- Panels reach the bottom of the window in every screen. Dialogs are centred and as tall as their content.
- A new installation has no account: the first screen creates one. Accounts of existing databases keep working, `alex` included.
- Automatic updates start on (they already did; a test now keeps it).
- Videos and MP3 files come out of a download already compressed. Plan 031 makes the MP3 be encoded once instead of twice.
- Links of Reddit, X, TikTok and Instagram must work without any setup.
- Every change of the interface has its change in `design/`, made with FigCraft.

## Found and not planned yet

- Messages of `shared/` (names, accounts, 2FA) and of the web sign-in reach the screen in English or Portuguese whatever the language: return a code and translate it in each app.
- Behind a reverse proxy every visitor looks local, so the first account should be created before the server is exposed: one line in `docs/architecture.md`.
- `web/resources/js/display.ts:90` still scales ultrawide screens by 1.2, unlike the desktop. `DisplayProfile` has sizes the desktop no longer reads.

## How the work is organised

The main session plans, reviews and integrates; one Sonnet 5.6 (high) agent works in each worktree (`.agents/workflows/orchestrated-session.md`). The plans are in `plans/`, with their index in `plans/README.md` and the rules for executors in `plans/handoff/EXECUTOR.md`.

| Folder | Branch | Content |
| :--- | :--- | :--- |
| `C:/dev/doclip` | `release/v0.17.0` | The PR |
| `C:/dev/doclip-wt/core` | `advisor/core` | Desktop (in the PR), 031, 034 |
| `C:/dev/doclip-wt/mobile` | `advisor/mobile` | Android, 029 |
| `C:/dev/doclip-wt/web` | `advisor/web` | 018, web screens, 032 |

On another computer: `git worktree add ../doclip-wt/core advisor/core`, the same for the others. A last commit named `chore: save unfinished work, not compiled or reviewed` may not compile: read it with `git show HEAD`, then `git reset --soft HEAD~1` to have its files back as changes.

**Do not** delete the worktrees or the `advisor/*` and `backup/*` branches before the release, touch the owner's library (`exports/`, `uploads/`, `shared/doclip.sqlite`) except in step 5, or merge the PR: that is the owner's decision.

## Verified for `v0.17.0` so far

| Target | Local checks on Windows | Result |
| :--- | :--- | :--- |
| `desktop/` | format, lint, `cargo test`, app opened at 1024 to 2560 px | OK on `advisor/core` (tests all passed on 27/12) |
| `web/` | typecheck, 52 TypeScript tests, build, 123 Rust tests | OK on `advisor/web`, by the report of the agent |
| `mobile/` | format, lint, 109 tests, emulator | OK on `advisor/mobile`; one defect left (above) |

CI of the PR on 27/12: all green but the macOS job, whose machine never started; the next push runs it again.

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
- No rate limiting on web login, 2FA or recovery (done in `v0.17.0`).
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
