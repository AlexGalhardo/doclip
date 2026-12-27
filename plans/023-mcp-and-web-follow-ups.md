# Plan 023: Assistants get an error for a misspelled argument, and two web screens stop using stale data

> **Executor instructions**: found while executing 007 and 013. Run every verification command. If a
> STOP condition occurs, stop and report. Your reviewer maintains `plans/README.md`; do not edit it.

## Status

- **Priority**: P1 (step 1), P3 (the rest)
- **Effort**: S
- **Risk**: LOW
- **Depends on**: 007, 013
- **Category**: bug
- **Planned at**: commit `08b2b57` (`advisor/web`), 2026-12-26

## Why this matters

`compress_media {"vaultId": 5}` ignores the unknown name and compresses the whole library instead of one
playlist. The other items are small leftovers of the same two plans.

## Steps

1. `desktop/src/services/mcp.rs`, `execute_tool`: refuse any argument that is not in the tool's own
   `input_schema.properties`, naming the argument and the accepted ones. Read the names from `tool_specs()`, so
   there is no second list. Commit: `fix(mcp): refuse tool calls with unknown argument names`.
2. Same file, HTTP: a JSON-RPC notification (no `id`) gets `202 Accepted` with an empty body.
   Commit: `fix(mcp): answer notifications with 202 and no body`.
3. `desktop/src/ui/mcp.rs:37`: replace the fallback path `C:\dev\vault\...` with a neutral one.
4. `web/resources/js/Pages/Download.tsx:68`: keep the id of the clip and derive it with `findById`, as Vault and
   Library do. Commit: `fix(web): show the current name of a clip on the download screen after it is edited`.
5. `web/resources/js/Pages/Vault.tsx`, delete dialogs: reuse `ConfirmDeleteDialog`, with the clip count for a
   playlist. Commit: `fix(web): close the delete dialogs of the home screen with esc and show the clip count`.
6. Add a line about unknown arguments and the `202` to `docs/mcp-server.md`.

## Tests

In `desktop/tests/mcp_test.rs`: an unknown name fails and changes nothing; every tool still accepts all the
arguments of its own schema; a notification over HTTP gets 202 and no body.

## Done criteria

- [ ] fmt, clippy and tests pass in `desktop/`; `bunx tsc --noEmit`, `bun test` and `bun run build` pass in `web/`

## STOP conditions

- A real client sends extra arguments inside `arguments` by design (check the protocol text for `_meta`, which
  belongs beside `arguments`).
