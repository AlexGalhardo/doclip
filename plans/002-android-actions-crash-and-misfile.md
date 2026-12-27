# Plan 002: Android library actions finish without crashing or filing media in the wrong folder

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- mobile/src mobile/ui mobile/tests`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: LOW
- **Depends on**: none
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

Renaming, moving, compressing or deleting on Android does the work and then kills
the app, because the success arm borrows the controller mutably while it is still
borrowed. Around it, finished downloads are saved under whatever folder is
selected at that moment, a second tap starts a second download over the same
file, and "Compress" marks everything as compressed without touching it.

## Current state

`mobile/src/mobile.rs`. The `Ref` in a `match` scrutinee lives until the match ends:

```rust
match st.borrow().backend.create_category(name.as_str()) {
    Ok(upper) => { st.borrow_mut().reload(); // panics: already borrowed
```

Same shape near lines 1470, 1493, 1649, 1937, 2070, 2159, 2522, 2557, 2611, 2652,
2727, 2757, 2796 and 3067, plus rename playlist near 2495. The safe form already
used by `create_vault` is `let res = st.borrow().backend.x(..); match res { .. }`.

```rust
// handle_media_job_finished: downloads report "local_file_path", which is not read here,
// so the folder falls back to the current selection
let output = val["file_path"].as_str().or_else(|| val["clips"][0]["file_path"].as_str());

// compress_uncompressed_assets: no FFmpeg found -> marks as compressed anyway
} else { let _ = self.mark_asset_compressed(asset.id, sz, ..); summary.compressed_count += 1; }

// on_start_download has no busy guard; start_edit and start_split do
```

The download button in `mobile/ui/app.slint` (near 2697) has no disabled state.
`download_stage != 0` means a job is running. `on_logout` (near 1513) does not
reset `session_delete_enabled`, while the idle logout (near 2849) does; the domain
rule says deletion is off at the start of every session. `last_activity` is only
refreshed on login, tab change and playback (watchdog near 2822).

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

**In scope**: `mobile/src/mobile.rs`, `mobile/src/mobile/screens.rs`, `mobile/ui/app.slint`, `mobile/tests/mobile_test.rs`.

**Out of scope**: Java files, `shared/`, `mobile/src/android.rs`.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(mobile): keep the app open after renaming, moving or deleting an item`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Release the borrow before matching
Fix every site. Find them with
`grep -nE "(match|if let|while let) .*\.borrow\(\)" mobile/src/mobile.rs mobile/src/mobile/*.rs`
and bind the result first wherever an arm reaches `borrow_mut()`, directly or
through a helper. Also check calls that pass the guard into a function.

### Step 2: File downloads where they were written
Include `local_file_path` in the lookup. When saving a finished download fails,
delete the file it left, as the edit branch does.

### Step 3: One download at a time
Return early with a status message when `download_stage != 0`, and disable the
button.

### Step 4: Compress only when there is an encoder
Without FFmpeg return an error the user can read (use an existing i18n key, or a
plain English message if none fits) and mark nothing.

### Step 5: Session rules
Turn deletion off on logout. Refresh `last_activity` on user callbacks that change
something, and do not log out while a download, edit or split is running.

## Test plan

Extend `mobile/tests/mobile_test.rs`: compress without FFmpeg returns an error and leaves `compressed == false`; `output_destination` resolves the folder from a download path while another folder is selected. If a headless Slint window can be created in tests (see how existing tests build one), drive `create_category` and rename through the callbacks; if not, say so in the report.

## Done criteria

- [ ] `cargo fmt --check`, clippy and tests pass in `mobile/`
- [ ] No `match`/`if let` scrutinee holds `borrow()` while an arm calls `borrow_mut()`; list the sites you changed
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- A callback needs a change in `android.rs` or Java to work.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

Watch for new callbacks written as `match st.borrow()...`. `clippy::significant_drop_in_scrutinee` would catch them but is noisy.
