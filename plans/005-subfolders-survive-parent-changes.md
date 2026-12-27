# Plan 005: Renaming or deleting a folder keeps its subfolders safe

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- shared/store.rs desktop/tests`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: MED
- **Depends on**: none
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

Folders can hold a second level (`games/gta6`). Renaming `games` moves the child's
files on disk but not its rows, so every clip in it shows as missing. Deleting
`games` with its files permanently erases the child's media while its rows stay.
This is silent loss of user data. The same file also counts child folders twice
in disk usage and reads the whole library, walking every folder, to find one item.

## Current state

`shared/store.rs`. Child vaults are rows whose `name` starts with `<parent>/`; there
is no parent column. Max depth is 2.

```rust
// update_vault, about 1063: renames the directory, then
UPDATE vaults SET name = .., folder_path = .., cover_image_path = .. WHERE id = {vault_id}
SELECT id, file_name, file_path, format FROM assets WHERE vault_id = {vault_id}
// a failed directory rename falls back to an empty new folder, and a failed file move is ignored:
let _ = retry_while_locked(|| std::fs::rename(&old_file, &new_file));
UPDATE assets SET file_path = {new_file_str} ..      // even when the move failed

// delete_vault, about 1309
if mode == VaultDeleteMode::AlsoRemoveDiskFiles { remove_dir_all(p) }   // takes the children too

// load_snapshot, about 780
for vault in &mut vaults { let disk_size = compute_directory_size(folder); total += vault.size_bytes; }

// find_asset / find_vault, about 1732
let snap = load_snapshot().await?; Ok(snap.assets.into_iter().find(|a| a.id == asset_id))

// delete_asset, about 1694: deletes the row, then ignores a failed file removal
```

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

**In scope**: `shared/store.rs`, `desktop/tests/desktop_test.rs` or a new `desktop/tests/store_test.rs`.

**Out of scope**: Migrations, UI code, `shared/domain.rs`, `create_asset`.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(library): keep subfolders when their parent folder is renamed`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Characterize
Write tests on a temporary database through `DesktopBackend::boot` (pattern:
`desktop_library_playlist_and_category_rename_move_and_transfer_delete`): parent
with a child holding a real file, then rename and delete the parent. They must
fail for the reasons above.

### Step 2: Rename with children
Move the directory once. If the move fails, return an error and change nothing.
Then, in one transaction (`db::transaction` in laravel-rust-database 0.4, `src/db.rs:586`), rewrite name, folder, cover and asset paths of the
parent and every child by replacing the old prefix. Escape `_` and `%` when
matching with `LIKE`, or compare prefixes in Rust. When the target directory
already exists, keep today's per-file behaviour but update a path only after its
file moved. Rename each child's linked category only if today's code would.

### Step 3: Refuse to delete a parent that still has children
`delete_vault` returns an error naming how many subfolders exist, in both modes.
Every caller already shows errors.

### Step 4: Delete the file before the row
In `delete_asset`, remove the media file first; if it exists and cannot be removed,
return an error and keep the row. A missing file is not an error.

### Step 5: Count each folder once
The total sums only level-1 folders. Per-folder sizes stay as they are.

### Step 6: Look up one row
`find_asset` and `find_vault` query by id through a row mapper shared with
`load_snapshot`. Returned values must be equal to the snapshot's, including names,
live size, asset count and folder size of that vault.

## Test plan

Rename parent: child rows and files resolve, and the asset opens at its new path. Delete parent: refused, nothing lost. A name containing `_` does not match siblings (`a_b` and `axb/child`). `find_asset(id)` and `find_vault(id)` equal the snapshot entries. Total counts a nested folder once.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`, `desktop/` and `mobile/`
- [ ] The new tests fail on the old code (state how you checked)
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- `db` offers no transaction API usable here; report what it offers.
- A caller relies on deleting a parent together with its children.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

A `parent_id` column would replace prefix matching, at the cost of a migration in all three targets.
