# STATUS — DoClip

**Updated at:** 27/12/2026 18:30 BRT (`America/Sao_Paulo`)
**Version:** `v0.18.1` ready for merge in `release/v0.18.1` -> `main` (`v0.18.0` currently published)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Completed in `v0.18.1`

- **Categories filter moved to the top of the Library rail (`c8d570d`, `86a3dc5`):**
  - Moved the **Categories** section above **Playlists** on Desktop and Web so filtering clips by category is always immediately reachable without scrolling past long playlist collections.
- **Artist / parent folder accordion & improved creation flow (`a61c064`, `c8d570d`, `86a3dc5`, `02a4b84`):**
  - Shared domain helpers (`vault_parent_name`, `vault_leaf_name`, `vault_scope_ids`, `group_vaults`) group nested playlists under their parent artist folder and aggregate parent clip counts/scope without double-counting subfolder disk size.
  - Desktop and Web Library rails render parent/artist folders with collapsible accordion chevrons, aggregated playlist/clip/size summaries, indented child playlists with a vertical guide line, and a **"New playlist inside"** action in each artist's menu.
  - Updated the New Playlist modal on Desktop and Web with an explicit two-mode switch (**Artist / folder** vs **Playlist inside artist**) and conditional **Artist / parent folder** selector.
  - Updated Android Library (`mobile/src/mobile.rs`) so selecting an artist parent folder lists all clips inside its child playlists with aggregated clip counts.
- **FigCraft `design/v2/` mockups refreshed (`fe494e2`):**
  - Updated `design/v2/desktop.py`, `design/v2/mobile.py`, `design/v2/README.md`, `01-biblioteca.png`, new `09b-nova-playlist.png`, light theme renders, all 12 monitor packs, and contact sheets (`build_screens.py check` passed with 0 layout issues).

## Quality & Tests Verified for `v0.18.1`

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `web/` frontend | `bun run typecheck`, `bun run test` (60 tests), `bun run build` | OK |
| `web/` Rust | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1` (156 tests) | OK (0 warnings) |
| `desktop/` Rust | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1` (223 tests) | OK (0 warnings) |
| `mobile/` Rust | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1` (159 tests) | OK (0 warnings) |
| `design/v2/` | `python build_screens.py check`, `main`, `monitors`, `overview.py` | OK (0 issues) |
| `CHANGELOG.md` | `python scripts/changelog.py check 0.18.1` | OK |

## Next steps (owner)

1. Review and merge the `chore(release): v0.18.1` PR (recommended: **Create a merge commit** to keep every commit link in `CHANGELOG.md` intact on `main`).
2. Tag and push `v0.18.1` on `main` to publish the Windows, Linux, macOS, and signed Android APK release assets.
