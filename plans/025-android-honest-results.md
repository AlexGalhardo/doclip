# Plan 025: Android tells the truth when something fails

> **Executor instructions**: found while executing 002, 003 and 021. Run every verification command. If a
> STOP condition occurs, stop and report. Your reviewer maintains `plans/README.md`; do not edit it.

## Status

- **Priority**: P2
- **Effort**: S
- **Risk**: LOW
- **Depends on**: 001, 002, 003, 021
- **Category**: bug
- **Planned at**: commit `4b11a9a` (`advisor/mobile`), 2026-12-26

## Steps

1. `DoClipActivity.java:729`, download through the PC: the name comes from the server and goes unchecked into
   `new File(dir, fileName)`. Keep only the base name, sanitize it like the on-device download, and pick a free name.
   Commit: `fix(mobile): keep files received from a pc inside the chosen folder`.
2. `LocalYtDlpEngine.java:424`: after updating yt-dlp, check the exit code of `--version`. If it does not run, put the
   previous copy back and report the failure.
   Commit: `fix(mobile): go back to the previous yt-dlp when an update does not run`.
3. `mobile.rs:2744`: when compressions fail, say how many failed. Move the work off the UI thread only if an existing
   pattern in this crate makes it small; otherwise leave it and say so.
4. `mobile.rs:2198`: show the error when a category change fails.
5. Fix the two older clippy lints of the Android target (`android.rs:15`, `mobile.rs:3008`) if each is a local change.

## Done criteria

- [ ] fmt, clippy and tests pass in `mobile/`; the Android target compiles; `javac` passes

## STOP conditions

- A step needs a new dependency.
