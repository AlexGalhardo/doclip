# Plan 019: Dates come from a maintained library

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- shared/media.rs shared/store.rs shared/telemetry.rs desktop/src web/src desktop/Cargo.toml web/Cargo.toml mobile/Cargo.toml`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P3
- **Effort**: S
- **Risk**: MED
- **Depends on**: 011 and 014 merged
- **Category**: migration
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

RUSTSEC-2026-0543 marks `chrono` as unmaintained: no known flaw, and no fix if one appears.
`jiff` 1.1.1 is already in the three lockfiles through other crates, so the change adds
nothing to download.

## Current state

Decision (2026-12-26, delegated by the owner): replace `chrono` with `jiff` 1.1.1.

Uses: `shared/media.rs` (two `timestamp_millis`), `shared/store.rs:4` (`Local` in
`now_timestamp`), `shared/telemetry.rs:883` and `:1199`, `desktop/src/services/backend.rs:117`,
`desktop/src/ui/history.rs:85-87` (today and yesterday), `web/src/http/handlers/api.rs:72`.
Stored dates are text in `DD/MM/YYYY HH:MM`, local time. In `desktop` and `web` only our
crate uses `chrono`; in `mobile`, Slint still brings it.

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

**In scope**: The files in the drift check, the three `Cargo.lock` files, `deny.toml` if it exists.

**Out of scope**: The stored format, Slint, any other dependency change.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `refactor(shared): read the clock with jiff`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: One place for time
Add small functions in `shared/` for the stored timestamp, file stamp, milliseconds and the UTC text
of a report, still on `chrono`, with tests on fixed instants.

### Step 2: Swap the library behind them
Declare `jiff` as `"=1.1.1"` with the smallest set of features. "Yesterday" uses calendar days, not
24 hours. The tests of step 1 stay unchanged.

### Step 3: Clean up
Remove `chrono` from the manifests. In `deny.toml` keep the exception only for `mobile/`.

## Test plan

Fixed instants around midnight, a change to daylight saving time and the end of the year.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, `desktop/` and `mobile/`
- [ ] `grep -rn "chrono" shared desktop/src web/src mobile/src desktop/Cargo.toml web/Cargo.toml mobile/Cargo.toml` returns nothing
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- `jiff` cannot read the phone's time zone and falls back to UTC (check its Android support in the source).
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

The reviewer checks in the emulator, set to Sao Paulo time, that a new clip shows the local hour.
