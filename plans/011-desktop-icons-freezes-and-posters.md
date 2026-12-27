# Plan 011: Desktop shows every icon, never freezes on updates or scans, and picks useful posters

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- desktop/src/ui desktop/src/services shared/media.rs desktop/assets`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P2
- **Effort**: M
- **Risk**: MED
- **Depends on**: 009
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

The mute button is an empty box on every player and the "open" button is a small
circle. "Check for updates" can freeze the window for about 20 seconds offline, and
"Scan" freezes it for as long as the files take to read. Posters are taken at second 1,
which in most videos is a black frame. An undecodable clip in the editor restarts
FFmpeg many times per second with no message.

## Current state

- `desktop/src/ui/player_controls.rs:99-104` uses `LucideIcon::VolumeX` / `Volume2`.
  `desktop/src/ui/assets.rs` (`AppAssets`) only serves the logo and
  `gpui_kit::assets::Assets`, which embeds the 101 icons of `default-icons.txt`.
  `volume-2`, `volume-x`, `play` and `music` are not in it; `folder-open`,
  `external-link` and `pause` are. The crate ships all SVGs under `assets/icons/`
  and an example named `selected_assets`.
- Text glyphs used as buttons: `preview.rs:594,608,919`, `studio.rs:595,633,642`,
  `mini_player.rs:418`.
- `desktop/src/ui/mod.rs:790` `check_for_updates` calls curl on the UI thread;
  `desktop/src/ui/vault.rs:693` calls `backend.scan_vault_folder` in the click handler.
  Long jobs elsewhere in `mod.rs` use `cx.background_executor().spawn`; copy that.
- `mod.rs:1485`: `if ended { if let Some((loop_start, _)) = app.loop_window(cx) { app.start_live_video_stream(..)`
  with no check that a frame was shown.
- `mod.rs:1849,2179`: `extract_preview_frame(&path, 1.0, "edit_local")` and `"split_local"`
  are constant cache keys, so the first local video ever picked is shown for all others.
- `shared/media.rs` `generate_thumbnail` seeks `-ss 00:00:01`.

Repo conventions that apply: Rust 2024, no `unwrap()` outside tests, errors are
`Result<_, String>` or `laravel::Result`, SQL only through `db::query!` with
captured binds, comments explain *why* and never restate code, 4-space
indentation, LF endings. Unexpected failures go through `shared/telemetry.rs`
(`watch`, `watch_media`, `capture`). `shared/*.rs` is compiled into `desktop`,
`web` and `mobile`, so a change there must build in all three.

## Commands you will need

| Purpose | Command (from the crate folder) | Expected |
| :--- | :--- | :--- |
| Format | `cargo fmt --check` | exit 0 |
| Lint | `cargo clippy --locked -j 1 --all-targets -- -D warnings` | exit 0 |
| Tests | `cargo test --locked -j 1` | all pass |

Never run two cargo commands at once: the repo builds with `-j 1`, one crate at
a time.

## Scope

**In scope**: `desktop/src/ui/{assets,player_controls,preview,studio,mini_player,mod,vault}.rs`, `desktop/src/services/{backend,video_player}.rs`, `desktop/assets/icons/` (create), `shared/media.rs` (`generate_thumbnail` only).

**Out of scope**: Layout, colours, copy, list virtualization, other screens.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(desktop): show the volume, folder and open icons on the players`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Serve the missing icons
Copy the needed Lucide SVGs from the `gpui-kit-assets` 1.0.0 crate into
`desktop/assets/icons/` with its `LICENSE-LUCIDE`, and serve them from `AppAssets` in
`load` and `list`. Replace the text glyphs that act as buttons with `Icon`s and keep
sizes and handlers. Add a test that loads through `AppAssets` every icon path the UI
uses by name in these files, so a missing icon fails the build.

### Step 2: Move the update check and the scan off the UI thread
Follow the existing background pattern, with a busy flag that ignores repeated clicks
and the same toasts at the end.

### Step 3: Stop the restart loop
Loop only if the stream that ended delivered at least one frame. Otherwise stop and
show the player's error message.

### Step 4: Key local posters by file
Use path, size and modification time in the cache key, as `filmstrip_dir` does.

### Step 5: Better posters
In `generate_thumbnail`, seek to 10 percent of the duration (between 1 and 30 s) and
use FFmpeg's `thumbnail` filter over a short window so a black frame is not chosen.
Keep the frame-0 fallback. Existing posters stay.

## Test plan

The icon test above; the cache key differs for two files; the seek time function at 0.5 s, 10 s, 2 h; the loop decision as a pure function.

## Done criteria

- [ ] fmt, clippy and tests pass in `desktop/`, `web/` and `mobile/`
- [ ] `grep -nE '"(📁|↗|⏸|▶)"' desktop/src/ui/{preview,studio,mini_player}.rs` returns nothing
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- The background pattern needs a change in how `DesktopBackend` is shared.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

The reviewer checks the screens in the real app and retakes the README screenshots.
