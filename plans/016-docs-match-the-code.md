# Plan 016: Documentation commands and claims match the repository

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- AGENTS.md docs .agents CONTRIBUTING.md SECURITY.md`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P3
- **Effort**: S
- **Risk**: LOW
- **Depends on**: all executed plans
- **Category**: docs
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

The documented commands point to a folder that does not exist, and people and AI agents run
them as written. Several statements contradict the code: supported versions, default
folders, what is built locally and which files Git tracks.

## Current state

- `C:\dev\vault` appears in `AGENTS.md`, `docs/release-workflow.md`,
  `docs/testing-and-debugging.md`, `.agents/workflows/rust-session.md` (and
  `docs/mcp-server.md`, handled in plan 007).
- `SECURITY.md` lists `1.x` as supported; the product is `0.x`.
- `AGENTS.md` and `docs/domain-doclip.md` describe 12 pre-seeded folders;
  `DEFAULT_VAULTS` and `DEFAULT_CATEGORIES` in `shared/domain.rs` are empty.
- `docs/release-workflow.md:3` says all targets are built locally; `release.yml` builds
  desktop and web, and only the APK is local.
- `.agents/rules/code-style-and-git.md` says `exports/*/*/.gitkeep` is tracked; only
  `exports/.gitkeep` is.

Repo conventions that apply: Rust 2024, no `unwrap()` outside tests, errors are
`Result<_, String>` or `laravel::Result`, SQL only through `db::query!` with
captured binds, comments explain *why* and never restate code, 4-space
indentation, LF endings. Unexpected failures go through `shared/telemetry.rs`
(`watch`, `watch_media`, `capture`). `shared/*.rs` is compiled into `desktop`,
`web` and `mobile`, so a change there must build in all three.

## Commands you will need

| Purpose | Command (from the crate folder) | Expected |
| :--- | :--- | :--- |
| Paths | `grep -rn "dev.vault" --include=*.md . \| grep -v node_modules` | no output |

Never run two cargo commands at once: the repo builds with `-j 1`, one crate at
a time.

## Scope

**In scope**: The files above.

**Out of scope**: Code, README, CHANGELOG.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `docs(agents): use paths relative to the repository root`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Use commands relative to the repository root, as `CONTRIBUTING.md` does.
### Step 2: Fix each statement above after checking it against the code.
### Step 3: Mention `scripts/verify` if plan 012 created it, in `AGENTS.md`, `CONTRIBUTING.md` and `docs/testing-and-debugging.md`.

## Test plan

None; run the documented commands that are cheap.

## Done criteria

- [ ] The path search prints nothing
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- The owner's intent about default folders is unclear: describe what the code does.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

None.
