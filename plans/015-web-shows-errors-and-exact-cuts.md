# Plan 015: The web app shows every failure and cuts at the exact time

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- web/resources/js web/tests`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P2
- **Effort**: M
- **Risk**: LOW
- **Depends on**: 013, 014
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

When the server stops or a request times out, buttons simply go back to normal and the
user does not know that the action failed. Trim times are rounded to whole seconds, so
cropping a 10.4 s clip cuts its end, and clips under half a second cannot be edited.

## Current state

`web/resources/js/api.ts` has `apiFetch`, which returns the raw `Response`; callers do
`const data = await res.json(); if (!res.ok) pushToast("error", ...)`. A rejected fetch or
a non-JSON body throws: `Library.tsx:255-460` and `components/ManageLibraryModal.tsx` have
no `catch`, `Vault.tsx:175-297` uses `try/finally`. `errorReports.ts` ignores network
errors on purpose.

`Pages/EditVideo.tsx:67,125,142,143,286,290` format times with `formatDuration`
(`types.ts:331`), which rounds; the end time is always sent. The server parses decimals
(`parse_timestamp` in `shared/domain.rs`).

Repo conventions that apply: Rust 2024, no `unwrap()` outside tests, errors are
`Result<_, String>` or `laravel::Result`, SQL only through `db::query!` with
captured binds, comments explain *why* and never restate code, 4-space
indentation, LF endings. Unexpected failures go through `shared/telemetry.rs`
(`watch`, `watch_media`, `capture`). `shared/*.rs` is compiled into `desktop`,
`web` and `mobile`, so a change there must build in all three.

## Commands you will need

| Purpose | Command (from the crate folder) | Expected |
| :--- | :--- | :--- |
| Install | `bun install --frozen-lockfile` | exit 0 |
| Typecheck | `bunx tsc --noEmit` | no output |
| Tests | `bun test` | all pass |
| Bundle | `bun run build` | exit 0 |

Never run two cargo commands at once: the repo builds with `-j 1`, one crate at
a time.

## Scope

**In scope**: `web/resources/js/{api,types,i18n}.ts`, `Pages/*.tsx`, `components/ManageLibraryModal.tsx`, `web/tests/`.

**Out of scope**: Rust, layout, the login flow.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(web): tell the user when an action fails because the server is unreachable`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: One helper
`apiJson<T>(path, init): Promise<T>` built on `apiFetch`: throws an `ApiError` with a
message ready to show for network failures, non-JSON replies and `!res.ok` (using the
server's `error`). A 401 keeps today's redirect with no extra message. Validate only what
callers read; the project has no schema library, so use narrowing on `unknown`.

### Step 2: Use it
Replace the pattern in the three pages and the modal, always with a toast on error and the
busy flag cleared in `finally`. New texts in en, pt and es.

### Step 3: Exact times
Add `formatTimestamp(secs)` that keeps up to 3 decimals and drops trailing zeros, and use it
for the editable fields and the values sent. Labels keep `formatDuration`. Send start and
end only when they differ from the whole clip.

## Test plan

`bun test`: `apiJson` with a rejected fetch, an HTML 502, a 422 with `error` and a 200; `formatTimestamp` for 0, 0.4, 10.4, 59.9996, 3600.5, and a round trip through the page's parser.

## Done criteria

- [ ] Typecheck, tests and bundle pass in `web/`
- [ ] No handler in the changed files calls `res.json()` directly
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- The server rejects a decimal the client formats.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

New pages should use `apiJson` from the start.
