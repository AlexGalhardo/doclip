# Plan 013: The web library always acts on the item the user sees

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- web/resources/js`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: LOW
- **Depends on**: none
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

In "Manage Library", each action reloads the data and the dialog jumps back to the
first playlist. Moving the clips out of one playlist and then clicking Delete deletes a
different one, with no confirmation. The detail panels keep an old copy of a clip after
a rename, so the next edit renames it back. Delete protection stays off after logout.

## Current state

`web/resources/js/components/ManageLibraryModal.tsx:66-95`: the effect that picks the
initial selection depends on `[open, initialTab, initialVaultId, initialCategoryId, vaults, categories]`,
and `router.reload()` changes `vaults`. The delete buttons (about 579 and 695) call the
handler directly. `Vault.tsx` already has confirmation dialogs (`confirmDeleteVault`);
follow their look and wording.

`Library.tsx:100` and `Vault.tsx:57` keep a whole `MediaAsset` in state:

```tsx
const [activeAsset, setActiveAsset] = useState<MediaAsset | null>(...);
if (!activeAsset || !tracks.some((item) => item.id === activeAsset.id)) setActiveAsset(tracks[0]);
```

`Vault.tsx` deep link: the effect re-reads `?vault_id=&asset_id=` whenever
`[vaults, assets]` change and resets the filters. `types.ts:265` keeps
`_sessionDeleteEnabled` in a module variable that logout never resets. `types.ts:145`
builds the cover URL from `updated_at`, which has minute precision. Logout is in
`components/AppLayout.tsx`. Texts go through `t(lang, key)` in `i18n.ts`
(en, pt, es), checked by `web/tests/i18n_keys.test.ts`.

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

**In scope**: `web/resources/js/components/ManageLibraryModal.tsx`, `Pages/Library.tsx`, `Pages/Vault.tsx`, `components/AppLayout.tsx`, `types.ts`, `i18n.ts`, `web/tests/`.

**Out of scope**: Rust, visual redesign, fetch error handling (plan 015).

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(web): keep the selected playlist after each action in manage library`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Keep the selection
Initialise only when the dialog opens. When data changes, keep the selected ids if they
still exist and choose another only if they are gone. Keep text typed but not saved.

### Step 2: Confirm deletions
Ask for confirmation showing the name, the number of clips and whether files are deleted
from disk, for playlists and categories. Use the project's dialog pattern and keep focus
handling. The confirmed id is fixed when the dialog opens.

### Step 3: Derive the active asset
Store the id and find the asset in props. The player must not restart when only the
metadata changed.

### Step 4: Read the deep link once
Apply it once per URL.

### Step 5: Reset delete protection
Turn it off on logout, manual or automatic, and when the login page mounts.

### Step 6: Fresh covers
After a cover upload, change the URL (a counter per vault in the module is enough).

## Test plan

Move the decisions into pure functions and test them with `bun test`, like `web/tests/player_queue.test.ts`: selection after reload (kept, gone, empty list), active asset by id, cover URL changes after an upload.

## Done criteria

- [ ] Typecheck, tests and bundle pass in `web/`
- [ ] No `any`, no `@ts-ignore` added
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- Deriving the asset by id restarts playback.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

The reviewer clicks through rename, move and delete in a browser.
