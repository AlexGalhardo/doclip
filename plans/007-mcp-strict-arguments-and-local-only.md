# Plan 007: The MCP server rejects bad arguments and requests coming from web pages

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- desktop/src/services/mcp.rs desktop/tests docs/mcp-server.md`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: MED
- **Depends on**: none
- **Category**: security
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

AI agents drive the library through this server. An optional id with the wrong type
is treated as absent, which widens destructive calls: a delete that asked for a
transfer deletes without one, and a compress for one folder runs on the whole
library. Renaming a clip silently removes its category. The optional HTTP
transport accepts requests from any origin, so a web page open in the browser
could reach it while it is on.

## Current state

`desktop/src/services/mcp.rs`:

```rust
let transfer_to = args.get("transfer_to_vault_id").and_then(Value::as_i64); // "5" -> None
let vault_id = args.get("vault_id").and_then(Value::as_i64);                // compress_media
(Some(s), Some(e)) => Some(TrimRange::try_new(..)), _ => None,              // only start_secs: ignored
backend.edit_asset_full(asset_id, new_name, Some(new_name), category_id, vault_id)?; // None clears it
```

`delete_asset` requires `confirm: true`; `delete_vault` with `remove_disk_files`
does not. In `handle_http_connection` (about 1155) only `Content-Length` is read;
replies carry `Access-Control-Allow-Origin: *` and `OPTIONS` is answered with
permissive CORS. The listener is non-blocking and on Windows accepted sockets
inherit that, so the 10 s read timeout has no effect and slow requests fail with
"Incomplete body". The server binds `127.0.0.1` and is off by default. stdio is the
recommended transport. No test covers the HTTP path.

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

**In scope**: `desktop/src/services/mcp.rs`, `desktop/tests/` (a new `mcp_http_test.rs` is fine), `docs/mcp-server.md`.

**Out of scope**: The MCP screen in `desktop/src/ui/`, protocol version, new tools.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(mcp): refuse tool calls whose optional ids have the wrong type`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Test the HTTP transport as it is
Start `McpHttpServer` on a free port with a temporary database and use a raw
`TcpStream`: health, a JSON-RPC call, unknown path, body sent 200 ms after the
headers.

### Step 2: Typed argument helpers
`req_i64`, `opt_i64`, `opt_f64`, `opt_u32`, `opt_bool`, `opt_str`, all returning
`Result`. Absent or `null` is `None`; any other type is an error naming the
argument. Use them in every tool. Integers sent as `5.0` are accepted, strings are
not.

### Step 3: Fix partial edits and lost categories
`edit_video`: a missing `start_secs` is 0 and a missing `end_secs` is the source
duration when the other is present; crop needs all four values or none, otherwise an
error. `rename_or_move_asset`: without `category_id` keep the current category;
`null` clears it. Say so in the tool schema.

### Step 4: Confirm disk deletion
`delete_vault` with `remove_disk_files: true` needs `confirm: true`, with the same
wording style as `delete_asset`.

### Step 5: Only local, non-browser clients
Call `set_nonblocking(false)` on accepted streams. Remove all CORS headers and the
`OPTIONS` answer. Reject with 403 a request that has an `Origin` header, or whose
`Host` is not `127.0.0.1`, `localhost` or `[::1]` with the right port. Reject a POST
whose `Content-Type` is not `application/json` with 415. Cap header size and count.

### Step 6: Document
Update `docs/mcp-server.md` for the new confirmation, categories and HTTP rules, and
use neutral paths instead of `C:\\dev\\vault`.

## Test plan

Per tool: string id rejected with nothing changed (delete with transfer, compress, category move). Rename keeps the category. HTTP: each rejected header, slow body accepted, no `Access-Control-` header in any reply.

## Done criteria

- [ ] fmt, clippy and tests pass in `desktop/`
- [ ] `grep -nE "Access-Control|and_then\(Value::as_(i64|f64|u64|bool)" desktop/src/services/mcp.rs` only matches inside the helpers
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- An official client documented in `docs/mcp-server.md` sends an `Origin` header.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

Other programs on the same PC can still call the server while it is on. A per-install token shown on the MCP screen is the next step and needs a UI design.
