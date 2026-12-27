# Plan 014: Web media jobs finish, validate names first and use one data folder

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- web/src shared/store.rs docs/database-schema.md`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: MED
- **Depends on**: 005, 006
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

On the web, edits, splits and uploads fail on a duplicate name only after encoding, and
splits say "created" even when saving failed. Downloads are stored as not compressed and
get encoded twice. Closing the tab stops "Compress" and can leave an MP3 that blocks new
attempts. With `--db`, rows go to one place and files to another. A database error shows
an empty library.

## Current state

`web/src/http/handlers/api.rs`:

- `execute_edit` (about 1182), `execute_split60` (about 1433) and `upload_media_asset`
  (about 680) do not check names; downloads do, with `store::assert_unique_asset_name`.
- `match store::create_asset(&record).await` at about 1083 (download) and 1491 (split)
  drops `processed.compressed`. In the split, a failed insert is only sent to telemetry
  and the reply is still 201.
- `run_detached` (about 87) lets work outlive the request; `extract_asset_mp3` (about 599)
  and `compress_assets` (about 781) do not use it.
- `resolve_db_path` (110) and `pages.rs:377` read the variable `DOCLIP_DB_PATH`;
  `web/src/main.rs:56` uses `--db` or `resolve_default_db_path`, and `app.rs:64` only puts
  the value in the framework's env.
- `pages.rs:267,283,302,329,345,362`: `store::load_snapshot().await.unwrap_or_default()`.
- `inertia.rs:75` loads a full snapshot on every page only for `total_size_bytes`.
- `DOWNLOAD_JOBS` keeps finished jobs forever.

Plan 006 added `media::planned_split_stems`, `store::assert_unique_asset_names` and
`media::discard_output`; see their use in `desktop/src/services/backend.rs`.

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

**In scope**: `web/src/**`, `web/tests/*.rs`, `docs/database-schema.md`, `resolve_default_db_path` in `shared/store.rs` (only to honour `DOCLIP_DB_PATH`).

**Out of scope**: Front end, media functions, routes and guards.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(web): refuse a duplicate clip name before encoding starts`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: One database path
Resolve it once in `main` and share it with the handlers through a `OnceLock` or the
application context. Order: `--db`, `DATABASE_URL`, `DOCLIP_DB_PATH`, default. Tests that
set the variable keep working.

### Step 2: Names first
Check names before FFmpeg in edit, split and upload, with a 422. Reserve the name of a
running download so that a second request for it is refused.

### Step 3: Save consistently
Use `create_asset_with_compressed` everywhere, discard outputs whose row fails, and make
the split reply list what failed: 201 when all parts were saved, 500 when none was, and
201 with a `failed` count when some were.

### Step 4: Detach MP3 and compress
Wrap both in `run_detached`. An orphan MP3 with no row must not block a new attempt.

### Step 5: Errors are errors
When the snapshot fails, answer with the framework's error page and report it. Do not
render an empty library.

### Step 6: Less work per page
Remove `total_size_bytes` from the shared props if nothing in `web/resources/js` renders
it (check the type and the reload lists). Drop finished jobs after 10 minutes.

## Test plan

In `web/tests/`: duplicate name in edit, split and upload gives 422 with no new file; `DOCLIP_DB_PATH` and `--db` resolution as a pure function; finished jobs expire. Follow `security_test.rs` for signed-in requests and guard FFmpeg tests.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, and in `desktop/` and `mobile/` if `shared/` changed
- [ ] `grep -n "store::create_asset(" web/src -r` returns nothing
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- A front-end page breaks without the removed prop; keep it and report.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

Compress still has no progress; a job with a status route would allow it.
