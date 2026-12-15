# STATUS — MemeVault

**Updated at:** 15/12/2026 15:52 BRT (`America/Sao_Paulo`)
**Version:** `v1.3.0`
**Branch:** `main`

## Release Summary (`v1.3.0`)

All 12 tasks from `TODO.md` have been implemented with full tri-target parity (`desktop/`, `web/`, and `mobile/`):

- **12 default `snake_case` Vault folders in `exports/`:** added `musicas`, `memes`, `tech`, `animais`, and `engracado` alongside the existing 7 (`video/` + `audio/`).
- **Hidden Delete buttons when session guard is OFF:** all Delete buttons stay completely hidden from the UI until explicitly enabled in Settings.
- **Collapsible sidebar:** minimize/maximize toggle button on Desktop and Web (persisted in `app_prefs.side_min`).
- **Home 3-column redesign & linked UPPERCASE categories:** `Create Folder` + `Create Category` on the far right of the Home header row, search bar at the top, `"Vault Folders / exports/..."` removed, 3 equal-width columns (`Folders` | `Assets` | `Playable Preview`), categories linked 1:1 with Vault folder names (UPPERCASE alphanumeric only, no special chars, no duplicates, max 20).
- **Unified asset naming & global uniqueness:** `title == disk file_stem` (4–128 chars), global duplicate name blocking across all vaults/categories, and duplicate `.mp3` audio extraction blocking.
- **Cleaner Download forms:** Vault selectors show folder name only (no byte sizes) and format selector shows `.mp4` / `.mp3` only.
- **Reddit authentication support:** `yt-dlp` cookies file (`--cookies`) and browser (`--cookies-from-browser`) controls right on the Reddit Download screen and Settings, plus automatic `cookies.txt` discovery.
- **Official icon everywhere:** converted `icon.png` into genuine RGBA PNG + Windows `.ico` across Desktop, Web (`/logo.png`, `/favicon.ico`), and Android APK.
- **Open-source standardization (English):** `README.md`, `LICENSE.md`, `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `docs/*`, `.agents/rules/*`, `.agents/skills/*`, and `.agents/workflows/*`.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `web/` (frontend) | `bun run build` (React + Inertia + Tailwind v4) | OK (`app.css` 38.01 kB, `app.js` 568.05 kB, 3.74s) |
| `web/` (Rust) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 tests, 44s) |
| `desktop/` (Rust) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 15 tests + offline E2E) |
| **E2E Real (5 platforms)** | `desktop/tests/e2e_platforms_test.rs` (`--ignored --nocapture`) | OK (40.27s): YouTube, X.com, Reddit, Instagram, TikTok, Direct MP3, MP4→MP3 + duplicate block, Trim+Crop, Rename+Move |
| `mobile/` (Rust + Slint) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 8 tests, 2m01s) |

## Next Step

- Build and publish synchronized release `v1.3.0` (`Build DD-MM-YYYY HH:mm`) on GitHub Releases via `build-all-release.bat --publish`.
