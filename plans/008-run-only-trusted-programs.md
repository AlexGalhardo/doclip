# Plan 008: DoClip only runs programs it can trust

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- desktop/src shared/media.rs shared/telemetry.rs shared/domain.rs web/src/http/handlers/api.rs`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: MED
- **Depends on**: 004
- **Category**: security
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

A portable copy usually lives in Downloads. At startup, before any window and
without asking, DoClip runs any file beside it whose name matches a dated build
pattern, with no signature or hash check. It also starts `curl`, `powershell` and
`cmd` by bare name, which Windows looks up in the app folder first, and opens media
through `cmd`, where `&` in a file name is read as shell syntax. `SECURITY.md`
promises the opposite.

## Current state

- `desktop/src/services/updater.rs`: `candidate_update_dirs` (about 300) returns the
  exe folder; `check_local_update_in_dirs` trusts the date in
  `doclip-desktop_DD-MM-YYYY_HH-MM.exe`; `desktop/src/main.rs:81-92` launches the
  match. `auto_upgrade` defaults to `true`. The release updater
  (`self_update.rs`) verifies size and SHA-256 and is not affected.
- `self_update.rs:205` already has the right helper:

```rust
pub(crate) fn system_tool(relative: &str, name: &str) -> PathBuf  // %SystemRoot%\System32\...
```

- Bare names: `shared/telemetry.rs` (curl, gh, about 938-1021), `shared/media.rs`
  (`curl.exe` about 398 and 654), `web/src/http/handlers/api.rs:308` (curl),
  `updater.rs` (powershell about 208, 654, 695; cmd about 269).
- `backend.rs:1123` `open_in_native_player` runs `cmd /C start "" <path>`;
  `reveal_in_explorer` just below uses `explorer.exe` directly.
- `shared/domain.rs` `validate_url`: `Self::Local | Self::Edited | Self::Split60 => true`
  accepts any host, and both the web API and MCP parse the platform from input.
- `shared/media.rs` `install_yt_dlp_windows` (about 389, used on every desktop OS) downloads with curl
  straight over the working binary, with no checksum.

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

**In scope**: `desktop/src/services/{updater,backend,self_update}.rs`, `desktop/src/main.rs`, `shared/{media,telemetry,domain}.rs`, `web/src/http/handlers/api.rs` (the curl call only), tests in those files, `SECURITY.md`.

**Out of scope**: The release updater's verification logic, UI files, new dependencies.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(security): stop launching builds found beside the portable app`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Scan for local builds only in development
`candidate_update_dirs` returns `DOCLIP_UPDATE_DIR` when set, and `desktop/` when the
exe runs from `desktop/target/{debug,release}`. Nothing else. Adjust the tests that
relied on the exe folder. Keep the cleanup of obsolete builds as it is.

### Step 2: One helper for system tools
Move `system_tool` to `shared/` (inside `media.rs`, or a small file only if all three
crates include it without extra changes) and use it for every call above.
PowerShell is at `WindowsPowerShell\v1.0\powershell.exe`. `gh` is not a system tool:
resolve it through PATH while skipping the app folder and the current folder.

### Step 3: Open media and links without a shell
On Windows use `explorer.exe` by full path (`%SystemRoot%\explorer.exe`) with the path
or URL as a single argument. Check that a name with `&`, `%`, `^`, spaces and commas
reaches it as one argument; `explorer` treats commas specially, so quote the path as
`reveal_in_explorer` does.

### Step 4: Refuse non-download platforms
`validate_url` returns an error for `Local`, `Edited` and `Split60`. Add
`--proto =http,https` and `--proto-redir =http,https` to the thumbnail curl and put
`--` before positional URLs for yt-dlp.

### Step 5: Verify yt-dlp before installing it
Download to a temporary file beside the target, download `SHA2-256SUMS` from the same
release, compare with `ring::digest` (already a dependency), then swap. On any failure
keep the working binary.

## Test plan

Updater: an exe beside the app is not a candidate. Domain: the three platforms are refused. A pure function that parses `SHA2-256SUMS` for a file name, including a missing entry. Opening: a pure function that builds the command, tested with hostile names.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, `desktop/` and `mobile/`
- [ ] `grep -rnE 'Command::new\("(cmd|curl|powershell)' shared desktop/src web/src` returns nothing
- [ ] `SECURITY.md` matches the code
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- Something other than tests depends on `validate_url` accepting `Local`.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

Release binaries are still unsigned (known limit).
