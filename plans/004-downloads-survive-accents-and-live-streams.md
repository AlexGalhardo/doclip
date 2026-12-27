# Plan 004: Downloads work with accented names and refuse live streams

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- shared/media.rs`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: S
- **Risk**: LOW
- **Depends on**: none
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

On Windows yt-dlp writes piped output in the system code page. One accented letter
in the clip name or the folder path makes the line invalid UTF-8; DoClip stops
reading and closes the pipe, and yt-dlp dies with `[Errno 22] Invalid argument`.
Names like `ação` always fail, as does any user folder such as `C:\Users\José`.
Also, a live stream has no duration, passes the 2-hour check and records until
the disk is full, and a video of exactly 2 hours is deleted after downloading.

## Current state

`shared/media.rs`:

```rust
// about 865
for line in reader.lines().map_while(Result::ok) {
    if let Some(pct) = parse_ytdlp_percent(&line) { on_pct(pct); }
}
// about 618
let duration_secs = parsed.duration.unwrap_or(0.0);
if duration_secs > 0.0 { validate_duration(duration_secs)?; }
// about 925, after the download
if duration_secs > 0.0 && let Err(err) = validate_duration(duration_secs) {
    let _ = std::fs::remove_file(&final_path); return Err(err);
}
// about 933: re-encodes with no progress, so the bar sits at 100% for minutes
let compressed = compress_media_in_place(tools, &final_path, req.format).is_ok();
```

`remote_preview_<ts>.jpg` files are written per probe (about 651) and never removed.
Desktop, web and mobile show `on_progress` values as a percentage.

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

**In scope**: `shared/media.rs`.

**Out of scope**: UI labels, `shared/i18n.rs`, the compression function itself (plan 009).

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(downloads): save clips whose name or folder has accents on Windows`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Read output as bytes
Read with `read_until(b'\n')` and `String::from_utf8_lossy`, always to EOF. Put
the loop in a small function that takes `impl BufRead` and the callback so it can
be tested. Pass `--encoding utf-8` to yt-dlp in both commands if the real binary
accepts it (`yt-dlp --help`).

### Step 2: Refuse live streams
Parse `is_live` and `live_status` from the probe JSON and return a clear error for
a stream that is live or upcoming. Key on those fields, not on a missing duration:
some Reddit and X clips have none. Add `--match-filter "!is_live"` to the download.

### Step 3: Tolerate container rounding
After the download accept up to 2 seconds over the ceiling. The check on the probe
stays strict.

### Step 4: Show that the last stage is still working
Report download progress up to 90% and leave the rest for the re-encode, so 100%
means finished. Only map the numbers passed to `on_progress`.

### Step 5: Prune old previews
When a probe writes a preview, delete `remote_preview_*` older than one day in the
same folder.

## Test plan

In the `tests` module of `shared/media.rs`: the reader keeps going past a line with byte `0xE3` and still reports a later percentage; JSON with `is_live: true` is refused and one with no duration is accepted; pruning removes only old previews.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, `desktop/` and `mobile/`
- [ ] `grep -n "map_while(Result::ok)" shared/media.rs` returns nothing
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- `--encoding utf-8` changes the file names yt-dlp writes.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

Cancelling a running download is not covered; it needs a kill handle shared with the UI.
