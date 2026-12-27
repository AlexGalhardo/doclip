# Plan 020: DoClip remembers the username, never the password

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- shared/auth.rs shared/store.rs shared/i18n.rs desktop/src mobile/src mobile/ui`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P2
- **Effort**: S
- **Risk**: MED
- **Depends on**: 018
- **Category**: security
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

The key that opens the remembered password sits in the same folder as the database, so whoever copies
the folder can read the password. It is also saved before the two-factor step.

## Current state

Decision (2026-12-26, delegated by the owner): remember only the username, as the web version already
does. It needs no dependency and works the same everywhere. Users type the password again.

- `shared/auth.rs`: `SavedLogin`, `load_or_create_local_key` (about 631), `seal_saved_login`,
  `open_saved_login`; the key file is `.doclip_local.key` beside the database.
- `shared/store.rs:2076-2115`: `saved_login_v1` in `app_prefs`.
- `desktop/src/ui/login.rs:156-170, 267-275, 345-355, 654-730`;
  `desktop/src/services/backend.rs:286-306`; the same calls in `mobile/src/mobile.rs` (about 212).
- Text `login.remember` in `shared/i18n.rs:1420`; the web wording is "Remember username",
  "Lembrar usuário", "Recordar usuario".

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

**In scope**: The files in the drift check and their tests.

**Out of scope**: The web login, session length, auto-logout.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(security): remember the username but not the password`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Store the username only
A plain `remembered_username` preference, written after a complete sign-in, two-factor included.

### Step 2: Clean up what exists
On start, if `saved_login_v1` exists, move its username to the new preference, then delete the entry
and the key file. First search for every user of the key file: if anything else is encrypted with it,
keep the file.

### Step 3: Screens
Fill in the username, leave the password empty and focus it. Use the web wording.

### Step 4: Remove the unused sealing code and its tests.

## Test plan

A database with a saved login ends with the username, no `saved_login_v1` and no key file. Nothing is stored when two-factor is not completed. Turning the option off clears it.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, `desktop/` and `mobile/`
- [ ] `grep -rn "seal_saved_login\|open_saved_login" shared desktop mobile web --include=*.rs` returns nothing
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- The key file protects something besides the saved login.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

The release notes must say that the password is asked again after the update.
