# Plan 006: Edits, splits and imports check names first and leave no orphan files

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- shared/media.rs shared/store.rs desktop/src/services/backend.rs`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: MED
- **Depends on**: 004, 005
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

Clip names are unique across the library, but split and import only find a
conflict after encoding everything, then leave the files on disk with no row.
Poster images are named after the title, so renaming a clip and reusing its name
makes two clips share one poster, and deleting either removes both. Parts and
MP3s made on desktop are stored as "not compressed", so "Compress" re-encodes
them and loses quality.

## Current state

`shared/media.rs`: `split_video_60s` (about 1290) and `import_local_media_to_vault`
(about 1560) pick a free name with `unique_output_path`, which only looks at the
target folder. Part names come from `split_part_stem(&base_stem, seg.index, planned.len())`.
Posters are `thumb_dir.join(format!("{stem}.jpg"))` in the download, edit, split and
import functions; `backend.rs` does the same in `scan_vault_folder`.

`desktop/src/services/backend.rs`: `edit_video` and `download_from_platform` call
`store::assert_unique_asset_name` first (the pattern to follow); `split_video_60s`
(about 833) and `import_local_media` (about 896) do not. Split and
`extract_asset_audio_mp3` save with `store::create_asset`, which stores
`compressed = false`, although `ProcessedMedia::compressed` is `true`. When saving
fails, no path removes the file that was produced.

An asset row keeps its own `thumbnail_path`, so existing posters keep working.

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

**In scope**: `shared/media.rs`, `shared/store.rs`, `desktop/src/services/backend.rs`, `desktop/tests/`.

**Out of scope**: `web/src/http/handlers/api.rs` (plan 014 uses the helpers added here), UI code.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(editor): check clip names before cutting a video into parts`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Plan split names up front
Add `pub fn planned_split_stems(base, duration_secs, parts) -> Result<Vec<String>, String>`
to `media.rs`, used by `split_video_60s` itself. Each stem must pass
`validate_asset_name`, so a base name that becomes too long fails here.

### Step 2: Check them against the library
Add `store::assert_unique_asset_names(&[String])` and call it in the desktop split
before FFmpeg starts. For import, resolve the final stem before encoding: an
explicit name that is taken is an error; a name taken from the file gets the first
free suffix `_2`, `_3`, ... that is free in the library and on disk.

### Step 3: Clean up when saving fails
Add `media::discard_output(&ProcessedMedia)` that removes the media file and its
poster, and call it in every desktop path where creating the row fails. For a
split, parts already saved stay and the rest are discarded. Never delete a file
that belongs to an existing asset or that a scan merely found on disk.

### Step 4: Unique poster names
Name new posters with a unique suffix independent of the title (time in
nanoseconds plus a counter, no new dependency).

### Step 5: Keep the compressed flag
Use `create_asset_with_compressed(&rec, processed.compressed)` for parts and MP3s.

## Test plan

Split into a folder with a base name taken elsewhere fails with no new file on disk; two assets where one took the other's former name keep separate posters; parts and MP3 are `compressed`. Guard tests that need FFmpeg the way `desktop_test.rs` does (`if let Some(ffmpeg) = &tools.ffmpeg`).

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, `desktop/` and `mobile/`
- [ ] `grep -n "store::create_asset(" desktop/src/services/backend.rs` only matches the folder scan
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- The web or mobile crate depends on poster file names equal to the title.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

Web adopts the helpers in plan 014.
