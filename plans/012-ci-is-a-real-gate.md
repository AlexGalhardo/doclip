# Plan 012: CI runs every check and releases are built from the tagged code

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- .github .githooks web/package.json web/tsconfig.json desktop/build-release.bat mobile/build-apk.bat mobile/Cargo.lock scripts`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: LOW
- **Depends on**: none
- **Category**: dx
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

Nineteen TypeScript tests never run in CI, the workflow called "Security Audit" does
not look at advisories, and the lists of migrations kept by hand are already stale in
two places. A manual release checks out the branch instead of the requested tag and
overwrites that tag's files, and a release is published even if two of the three
platforms failed.

## Current state

- `.github/workflows/ci.yml`: `web-frontend` runs only `tsc` and the build. Three jobs
  use `bun install --frozen-lockfile || bun install`; so do `release.yml` (3) and
  `pages.yml` (1). The hygiene job lists 7 migrations by name.
- `.githooks/pre-commit` lists the same 7; `.githooks/pre-push` checks 1;
  `desktop/build-release.bat` copies 7, twice; `mobile/build-apk.bat` copies 3.
- `web/package.json` has only `dev` and `build`. `web/tests/*.test.ts` run with `bun test`.
- `release.yml`: workflow-level `contents: write`; `actions/checkout@v7` with no `ref`;
  `publish` runs if any build succeeded; `inputs.tag` is only used for names.
- `security.yml` greps for `unsafe` and token patterns. `cargo deny check advisories`
  reports a vulnerable `url` 2.5.8 in `mobile/Cargo.lock` (fixed in 2.5.9) and several
  unmaintained transitive crates.
- No `rust-toolchain.toml`; CI uses `dtolnay/rust-toolchain@stable` with `-D warnings`.
- `.editorconfig`: 4 spaces, LF, CRLF for `.bat`.

Repo conventions that apply: Rust 2024, no `unwrap()` outside tests, errors are
`Result<_, String>` or `laravel::Result`, SQL only through `db::query!` with
captured binds, comments explain *why* and never restate code, 4-space
indentation, LF endings. Unexpected failures go through `shared/telemetry.rs`
(`watch`, `watch_media`, `capture`). `shared/*.rs` is compiled into `desktop`,
`web` and `mobile`, so a change there must build in all three.

## Commands you will need

| Purpose | Command (from the crate folder) | Expected |
| :--- | :--- | :--- |
| Web tests | `bun test` (in `web/`) | all pass |
| Typecheck | `bunx tsc --noEmit` (in `web/`) | no output |
| Advisories | `cargo deny check advisories` (per crate) | exit 0 |
| Changelog tests | `python -m unittest discover -s scripts` | OK |
| Shell syntax | `sh -n .githooks/pre-commit .githooks/pre-push` | exit 0 |

Never run two cargo commands at once: the repo builds with `-j 1`, one crate at
a time.

## Scope

**In scope**: The files in the drift check, plus new `deny.toml`, `scripts/verify.sh` and `scripts/verify.ps1`.

**Out of scope**: Repository settings on GitHub, `packaging/`, publishing anything, Rust sources.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `ci(web): run the typescript tests on every pull request`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Web scripts and tests in CI
Add `typecheck` and `test` scripts and a CI step for the tests. If the tests can be
typechecked by adding them to a tsconfig without new dependencies, do it; otherwise
leave a note.

### Step 2: Fail on lockfile drift
Remove every `|| bun install`. Check that `bun install --frozen-lockfile` succeeds in
`web/` and `site/`.

### Step 3: Compare folders, not lists
CI and both hooks compare the whole `database/migrations` folders with
`diff -r`, which also catches a file present on one side only. The `.bat` files copy
`*.rs` with a wildcard. Keep CRLF.

### Step 4: Release from the tag
In every checkout of `release.yml` use `ref: ${{ inputs.tag || github.ref }}` and
`persist-credentials: false`. Set `contents: read` for the workflow and `write` only on
`publish`. Publish only when the three builds succeed. Before building, run a job that
checks that the tag equals the version in `desktop/Cargo.toml`.

### Step 5: Pin third-party actions
Pin `dtolnay/rust-toolchain`, `Swatinem/rust-cache` and `oven-sh/setup-bun` to a full
commit SHA with the version in a comment. Resolve each SHA with
`gh api repos/<owner>/<repo>/commits/<ref> --jq .sha`; do not guess.

### Step 6: Advisories
`cargo update -p url --precise 2.5.9` in `mobile/`. Add a root `deny.toml` that checks
advisories only, ignoring each unmaintained transitive crate by id with a reason. Run
`cargo deny` for the three crates and `bun audit --production` for `web/` in
`security.yml`. Do not silence a vulnerability.

### Step 7: One verify command
`scripts/verify.sh` and `verify.ps1` run fmt, clippy and tests for web, desktop and
mobile in sequence with `-j 1`, then the web checks, and stop at the first failure.
Accept a target name to run only one.

### Step 8: Android helper test
If `mobile/android/tests/ZipModesTest.java` exists, compile and run it with the
runner's JDK in the mobile job; guard the step with `hashFiles`.

## Test plan

Break one migration locally and confirm that the hook and the CI command fail, then restore it.

## Done criteria

- [ ] Every command in the table passes
- [ ] `grep -rn "|| bun install" .github` returns nothing
- [ ] Workflows parse (`python -c "import yaml,sys;[yaml.safe_load(open(f,encoding='utf-8')) for f in sys.argv[1:]]" .github/workflows/*.yml`, or `actionlint` if installed)
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- `--frozen-lockfile` fails on a clean checkout.
- `cargo deny` reports a vulnerability with no fixed version.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

The owner should mark the CI jobs as required on `main` in the repository settings; the workflow cannot do that.
