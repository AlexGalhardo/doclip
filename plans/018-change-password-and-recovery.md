# Plan 018: Users can change their password, get new backup codes and end old sessions

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- shared/store.rs shared/auth.rs shared/domain.rs shared/i18n.rs desktop/src web/src web/resources/js mobile/src mobile/ui desktop/database web/database mobile/database`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: L
- **Risk**: MED
- **Depends on**: 014, 015, 010, 021 (all lanes merged)
- **Category**: security
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

No screen can change a password. The built-in account has a public one, which keeps working
even after the owner creates their own account, and it has no backup codes, so losing the
two-factor phone locks the user out for good. A two-factor code can be used twice, a password
reset does not end sessions opened elsewhere, and sign-in has no limit on attempts.

## Current state

Decisions (2026-12-26, delegated by the owner):

1. **The `alex` / `alex123` account stays** (rule 7 of `AGENTS.md`) and is never locked, because
   accounts share one library and locking it could shut someone out. Whoever signs in with that
   password sees a notice that leads to the new screen.
2. The new controls are cards in Settings that copy the existing two-factor card. No mockup.
3. A new migration is accepted in the three targets.

- `shared/store.rs`: seed (about 200), `register_user` (about 1925, creates 5 codes),
  `reset_password_with_backup_code` (about 1987), `verify_user_totp_or_backup` (about 2266,
  `auth::verify_totp_now` with no memory of the last code).
- `shared/auth.rs`: `USER_PASSWORD_ITERATIONS = 100_000`; `hash_strong_password`,
  `generate_backup_codes`, `hash_backup_code`, `verify_totp_code`.
- `shared/domain.rs:891` `AuthSession { username, is_admin }`, stored in the web session as
  `auth_user` and read by `signed_in` in `web/src/http/guard.rs`.
- Routes in `web/src/routes/web.rs:27-33`; new ones go inside the `RequireSession` group.
- Two-factor cards: `desktop/src/ui/two_factor.rs`, the one in `Pages/Settings.tsx`, and the one
  in `mobile/ui/app.slint`.
- Migrations are identical files in the three targets; newest: `2026_12_22_000007_add_user_totp.rs`.
- Texts: `shared/i18n.rs` and `web/resources/js/i18n.ts`, in en, pt and es.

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
| Install | `bun install --frozen-lockfile` | exit 0 |
| Typecheck | `bunx tsc --noEmit` | no output |
| Tests | `bun test` | all pass |
| Bundle | `bun run build` | exit 0 |

Never run two cargo commands at once: the repo builds with `-j 1`, one crate at
a time.

## Scope

**In scope**: The paths in the drift check and their tests, `docs/database-schema.md`, and the migration lists if plan 012 did not remove them.

**Out of scope**: E-mail recovery, roles, the remembered password (plan 020), new dependencies.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `feat(auth): change the password from settings`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Migration `2026_12_26_000008_add_user_security.rs`
Table `user_security`: `user_id` primary key with cascade, `session_version`, `last_totp_step`,
`failed_attempts`, `retry_after` (unix seconds), all integers defaulting to 0. A missing row means
zeros.

### Step 2: Store functions, each in one transaction
`change_password(username, current, new)`: checks the current password, applies the strong rules,
refuses the same password, raises `session_version`. `regenerate_backup_codes(username, password)`:
replaces all codes and returns 5 new ones, shown once. Resetting with a backup code also raises
`session_version`. History entries carry no secrets.

### Step 3: Codes work once
`verify_user_totp_or_backup` refuses a time step not greater than `last_totp_step` and stores the one
it accepts. Two simultaneous uses of a code must not both pass.

### Step 4: Slow down guessing
After 5 failures in a row (password, two-factor or backup code) wait 5, 10, 20, 40 and then 60
seconds at most. Success resets the count. An unknown username gets the same message and does
comparable work. Never lock an account for longer.

### Step 5: Stronger hash
New hashes use 600,000 iterations; an older hash is replaced after a successful sign-in. Keep hashing
off the UI thread if it takes more than 100 ms there.

### Step 6: Web sessions
Add `session_version` to `AuthSession` with a serde default. `RequireSession` compares it with the
database and answers 401 when it is old. The session that changed the password stays signed in.

### Step 7: Screens
A "Password" and a "Backup codes" card in Settings on the three targets, with the strength checklist
used at registration, plus the notice for the default password.

## Test plan

Shared: change with a wrong current password, weak, same and correct; old password fails after; old codes fail after regeneration; the same two-factor code twice; delays with an injected clock; an old hash is upgraded; a database at migration 7 with users opens. Web: an old session gets 401 and the current one continues; the new routes need a session and CSRF.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, `desktop/` and `mobile/`; typecheck, tests and bundle pass in `web/`
- [ ] The migration is byte-identical in the three targets
- [ ] `alex` / `alex123` still signs in on a new database
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- The session comparison would sign out everybody on every update.
- 600,000 iterations take more than one second on a phone: report the measure and keep 100,000 there.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

Accounts share one library. If they become separate, revisit decision 1.
