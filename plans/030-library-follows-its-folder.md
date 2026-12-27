# Plan 030: A library that changes folder keeps its clips

> **Executor instructions**: found while executing 010. Run every verification command. If a STOP condition occurs,
> stop and report. Your reviewer maintains `plans/README.md`; do not edit it.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: MED
- **Depends on**: 005, 010
- **Category**: bug
- **Planned at**: commit `2db8350` (`advisor/core`), 2026-12-26

## Why this matters

Rows store full paths. Someone who moves the portable folder to another drive, or restores a backup in another place, opens
DoClip and sees a library whose clips do not play, although the files are right beside it.

## Steps

1. Test first: create a library with a playlist, a subfolder, clips, posters and a cover, close it, move the whole folder, open
   it, and look at every path.
2. On start, before the first read, compare each stored root with the current one. Rewrite the paths of a row only when the
   stored file is missing **and** the same relative file exists under the current root. One transaction, idempotent, and no
   file is ever moved or deleted. A clip that is missing in both places stays as it is.
3. A library opened from two places in turn (a USB drive with different letters) works every time.
4. The check must be cheap when nothing moved: at most one query and one file test for each folder root.
5. Never create a new library under Program Files, even when it is writable for the current account; use the user folder.
   An existing one there keeps working. This closes the first edge case reported in 010.
6. Update the paragraph of the docs that says a library cannot be moved.

Commits: `fix(library): find the clips again after the library folder is moved` and
`fix(library): never start a library inside program files`.

## Done criteria

- [ ] fmt, clippy and tests pass in `desktop/`, `web/` and `mobile/`

## STOP conditions

- The current root cannot be told apart from another library's root.
