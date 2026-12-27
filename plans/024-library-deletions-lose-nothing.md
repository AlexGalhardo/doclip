# Plan 024: Deleting a folder never takes files that belong to something else

> **Executor instructions**: found while executing 005 and 006. Run every verification command. If a
> STOP condition occurs, stop and report. Your reviewer maintains `plans/README.md`; do not edit it.

## Status

- **Priority**: P1
- **Effort**: S
- **Risk**: MED
- **Depends on**: 005, 006
- **Category**: bug
- **Planned at**: commit `d87475f` (`advisor/core`), 2026-12-26

## Why this matters

A subfolder may be called `video` or `audio`, which are the names of the parent's own media folders. Deleting that
subfolder with its files would erase the clips of the parent. Two smaller cases also lose files or leave them behind.

## Steps

1. Reproduce first, in `desktop/tests/store_test.rs`: create `video` inside a folder with a clip, delete it with its
   files, and look at the parent's clip. If it is not lost, say so and skip step 2.
2. `shared/store.rs`, create and rename: refuse `video` and `audio` as the name of a subfolder, with a clear message.
   For a library that already has one, deletion must keep every file registered to another folder.
   Commit: `fix(library): never delete the clips of a folder through a subfolder called video or audio`.
3. `delete_vault`: when the directory cannot be removed, report it and keep the rows, as `delete_asset` does.
   Commit: `fix(library): keep a folder listed when its files cannot be deleted`.
4. `delete_asset`: keep a poster that another row still uses.
   Commit: `fix(library): keep the poster of a clip when another clip shares it`.
5. `shared/telemetry.rs`, `EXPECTED_ERRORS`: add the texts yt-dlp uses for scheduled streams and premieres. Read them
   in the yt-dlp source, not from memory. Commit: `fix(telemetry): do not report scheduled streams as bugs`.

## Done criteria

- [ ] fmt, clippy and tests pass in `desktop/`, `web/` and `mobile/`

## STOP conditions

- Step 2 needs a migration or a rename on disk of an existing library.
