# Plan 009: Compression and folder scans never damage or duplicate media

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- shared/media.rs desktop/src/services/backend.rs desktop/src/main.rs`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P2
- **Effort**: S
- **Risk**: LOW
- **Depends on**: 006
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

When the compressed copy cannot be renamed over the original because the file is
open, DoClip copies over it in place: a crash or a full disk then leaves the only
copy broken. Closing the app during compression leaves a hidden temporary video
that the next "Scan" imports as a clip.

## Current state

`shared/media.rs`, `compress_media_in_place` (about 1470):

```rust
let tmp_path = parent.join(format!(".doclip_cmp_{ts}.{}", format.extension()));
if std::fs::rename(&tmp_path, path).is_err() {
    std::fs::copy(&tmp_path, path).map_err(..)?;   // truncates the original; leaks tmp on error
    let _ = std::fs::remove_file(&tmp_path);
}
```

`desktop/src/services/backend.rs`, `scan_vault_folder` (about 540) imports every
`.mp4` and `.mp3`. yt-dlp intermediates look like `name.f137.mp4` and `name.temp.mp4`.
`shared/store.rs` has `retry_while_locked` for Windows sharing errors.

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

**In scope**: `shared/media.rs`, `desktop/src/services/backend.rs`, `desktop/tests/`, visibility of `retry_while_locked` in `shared/store.rs`.

**Out of scope**: Encoder settings, UI.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(library): keep the original video when compression cannot replace it`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Replace or keep, never overwrite
Retry the rename while the file is locked; if it still fails, delete the temporary
file and return an error that says the file is in use. Remove the copy fallback.

### Step 2: Check the result before replacing
Probe the temporary file. If its duration differs from the source by more than 1
second or 1 percent, whichever is larger, discard it and return an error. Remove the
temporary file on every error path.

### Step 3: Ignore work files in scans
Skip names starting with `.` and yt-dlp intermediates. Put the rule in a pure function.

### Step 4: Sweep leftovers
At desktop start, on a background thread, delete `.doclip_cmp_*` older than one day
inside the known folders.

## Test plan

Pure rule: `.doclip_cmp_1.mp4`, `a.f137.mp4` and `a.temp.mp4` skipped; `a.mp4` and `f137.mp4` kept. On Windows: with the target open without delete sharing, compression fails and the original bytes are unchanged. Guard FFmpeg tests as `desktop_test.rs` does.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, `desktop/` and `mobile/`
- [ ] `compress_media_in_place` has no `fs::copy`
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- FFmpeg reports durations too imprecisely for the tolerance on MP3.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

FFmpeg processes are not killed when the app closes; a Windows job object would do it.
