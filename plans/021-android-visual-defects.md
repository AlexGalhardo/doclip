# Plan 021: Android shows real icons, aligned covers and useful posters

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- mobile/ui mobile/src mobile/android/java/com/alexgalhardo/doclip/Thumbnails.java`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P2
- **Effort**: S
- **Risk**: LOW
- **Depends on**: 002
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

Seen on Android 15 while taking the store screenshots: every dropdown, the drawer's close button
and the History row show an empty box instead of an icon, playlist covers in the Library list
overflow the top of their row, most video posters are black, and labels mention other brands and
internal tools ("Spotify Playlists", "yt-dlp").

## Current state

- `mobile/ui/app.slint` writes icons as text characters. The device font has no glyph for some of
  them: the arrow of the format, folder and category selectors and of "Save to folder", the
  close button in the drawer header, and the History item. Others, such as the scissors and
  the play sign, render.
- In Library, the 36 px cover of each playlist row is drawn above its row's padding.
- `Thumbnails.java` takes the first frame, which is black in most films.
- The Library subtitle says "Spotify Playlists (exports/)"; drawer badges say "Spotify", "yt-dlp",
  "cookies" and "Audit".
- The drawer leaves an empty gap of about 130 px between "WORKSPACE" and "Home".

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

**In scope**: `mobile/ui/app.slint`, `mobile/src/mobile.rs` and `screens.rs` (labels only), `Thumbnails.java`, `mobile/tests/`.

**Out of scope**: Layout redesign, new screens, `shared/` except existing i18n keys.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(mobile): show the arrow and history icons on android`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Replace characters with drawn icons
Use Slint `Path` elements or SVG images already in the project for every icon that is not plain
ASCII. Slint Kit may ship an icon set: check before adding files.
### Step 2: Align the cover inside its row and close the gap in the drawer.
### Step 3: Take the poster at 10 percent of the duration, between 1 and 30 seconds, and fall back to the first frame.
### Step 4: Write neutral labels: "Playlists", and no badge for tools or other brands.

## Test plan

Extend `jni_contract_test.rs`: no non-ASCII character is used as an icon in `app.slint` (list the allowed punctuation), and the poster time is not zero.

## Done criteria

- [ ] fmt, clippy and tests pass in `mobile/`
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- Slint cannot draw the icon without a new dependency.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

The reviewer retakes the Android screenshots from a new APK.
