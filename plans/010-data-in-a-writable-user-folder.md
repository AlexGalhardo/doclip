# Plan 010: Installed copies keep their data in a user folder and report startup errors

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- shared/store.rs desktop/src/main.rs web/src/main.rs docs`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: HIGH
- **Depends on**: 005
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

Without a source checkout, the database and the library are created beside the
executable. In Program Files, `/usr/bin` or an AppImage that folder is read-only, so
the app exits; the release build has no console, so the user sees nothing at all. On
macOS the library ends up inside `DoClip.app`, and replacing the app deletes it.

## Current state

`shared/store.rs`, `resolve_default_db_path` (about 80) tries, in order:
`DATABASE_URL`; a project root found by `find_project_root()` -> `shared/doclip.sqlite`;
`<exe dir>/shared/doclip.sqlite` if that folder exists; `<exe dir>/doclip.sqlite`.
`exports/`, `uploads/` and thumbnails are resolved from the database path
(`resolve_workspace_root`).

`desktop/src/main.rs:59-67`, on failure: `eprintln!(..); return ExitCode::FAILURE;` with
`windows_subsystem = "windows"`. `rfd` 0.18 is already a desktop dependency.
`docs/database-schema.md:9` documents the overrides.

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

**In scope**: `shared/store.rs`, `desktop/src/main.rs`, `docs/database-schema.md`, tests in `desktop/tests/`.

**Out of scope**: Moving existing data automatically, installers, Android (it passes its own path).

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(desktop): open installed copies that live in a read-only folder`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Choose the folder with a pure function
`choose_db_path(candidates) -> PathBuf`, given the exe folder, whether it is writable,
the user data folder and which database files exist. Rules, in order: the overrides and
the project root exactly as today; **an existing database beside the exe always wins**;
an existing database in the user folder; Windows with a writable exe folder keeps the
portable layout; otherwise the user folder. On macOS never create data inside a `.app`.

User folders without new crates: `%LOCALAPPDATA%\DoClip`,
`~/Library/Application Support/DoClip`, `$XDG_DATA_HOME/doclip` or
`~/.local/share/doclip`. Test writability by creating and deleting a temporary file.

### Step 2: Check the existing-but-read-only case
If a database exists beside the exe and that folder is not writable, do not start a
second empty library: return an error that names the path.

### Step 3: Show startup failures
In `desktop/src/main.rs` show the message in an `rfd::MessageDialog`, except with
`--mcp`, where stderr is right.

### Step 4: Document the order in `docs/database-schema.md`.

## Test plan

Table-driven test of `choose_db_path` for every rule, including both databases present. A checkout still resolves to `shared/doclip.sqlite`.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, `desktop/` and `mobile/`
- [ ] In a checkout, the resolved path is unchanged (test)
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- Any rule would make an existing library invisible to its user.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

macOS users of older versions still have data inside the bundle: rule 2 keeps it in use, but updating by replacing the app deletes it. The release notes must tell them to copy it first.
