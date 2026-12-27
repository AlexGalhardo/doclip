# Plan 003: Android cuts play from the first frame, keep rotation and leave no leftovers

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- mobile/android mobile/src/mobile.rs mobile/tests`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P2
- **Effort**: M
- **Risk**: MED
- **Depends on**: 001, 002
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

Trim and 60-second parts start between keyframes, so clips open frozen or broken
until the next keyframe, and portrait recordings come out sideways. Audio files
other than `.mp3` are stored as videos, and each video picked for an edit leaves a
full private copy that nothing ever deletes.

## Current state

`mobile/android/java/com/alexgalhardo/doclip/DoClipActivity.java`, `muxSegment` near 778:

```java
extractor.seekTo(startUs, MediaExtractor.SEEK_TO_PREVIOUS_SYNC);
...
if (pts >= startUs) { if (basePts < 0) basePts = pts; ... writeSampleData } // drops the keyframe
```

`setOrientationHint` and `KEY_ROTATION` appear nowhere in the Java sources. The
picker copies to `files/uploads/pick_<ts>.mp4` (near 462-500) and only the import
into a folder moves the copy away. `mobile/src/mobile.rs` near 2920 treats every
name that does not end in `.mp3` as `mp4`, although the picker accepts `audio/*`.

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

**In scope**: `DoClipActivity.java`, `mobile/src/mobile.rs` (import branch only), `mobile/tests/`.

**Out of scope**: `LocalYtDlpEngine.java`, `shared/`, any new Android permission or service.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(mobile): keep the rotation of trimmed videos`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Start on the keyframe
Write from the sync sample at or before `startUs` and rebase every track to that
sample's time, dropping audio samples that come before it. Presentation times must
not go negative and audio must stay aligned with video. The clip may start
slightly early; report the real duration in the job payload.

### Step 2: Keep rotation
Read `KEY_ROTATION` from the video track format, falling back to
`MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION`, and call
`setOrientationHint` before `start()`.

### Step 3: Classify imports by type
Refuse audio that is not MP3 with a clear message instead of storing it as a video.

### Step 4: Clean the picked copies
Delete a partial copy when the pick fails, delete the previous pick when another
one replaces it and no job uses it, and sweep `uploads/pick_*` at startup.

## Test plan

Text-contract checks in `mobile/tests/jni_contract_test.rs` for `setOrientationHint` before `muxer.start()`, and unit tests for any Rust helper added. No emulator is assumed.

## Done criteria

- [ ] `cargo fmt --check`, clippy and tests pass in `mobile/`
- [ ] The Java sources parse: run `javac -proc:none -d <temp> -cp <SDK>/platforms/android-35/android.jar` on the package if that jar exists under `%LOCALAPPDATA%\PatrimonioAndroid\sdk`; report if it does not
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- Sample data cannot be rebased without re-encoding.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

Needs a look on a real phone: a trim in the middle of a video, a portrait recording and a 60 s split.
