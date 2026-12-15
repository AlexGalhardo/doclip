# STATUS — MemeVault

**Updated at:** 15/12/2026 16:54 BRT (`America/Sao_Paulo`)
**Version:** `v1.4.0`
**Branch:** `main`

## Release Summary (`v1.4.0`)

All 10 tasks from `TODO.md` have been implemented with tri-target parity (`desktop/`, `web/`, and `mobile/`):

- **Smart Reddit/platform cookie scoping (Task 1):** Fixed the Brave/Chrome/Edge Windows DPAPI lock bug and stopped browser cookies from breaking YouTube/X.com/Instagram/TikTok (non-Reddit-post URLs always run anonymously first; temporary `erro_reddit_denovo.png` removed).
- **4-step didactic tutorials & input tooltips (Task 2):** Clear numbered 1–4 setup steps for `cookies.txt` on Reddit & Settings plus tooltips/hints across main forms.
- **Spotify-style `.mp3` Audio Player in Preview (Task 3):** Native Windows `winmm.dll` `waveOut` + FFmpeg PCM real-time audio player on Desktop and custom Spotify-style HTML5 player on Web (Play/Pause, clickable scrubber, `-10s`/`+10s`, volume + mute, speed `0.5x–2x`).
- **Processing spinners (Task 4):** Animated spinners and background processing banners on **Edit Video** and **60 Seconds**.
- **Level-2 subfolder creation (Task 5):** Create subfolders inside `Create Folder` modal up to max depth 2 (`0. exports/` -> `1. exports/games/` -> `2. exports/games/gta6/`).
- **Desktop file-picker crash fix (Task 6):** Moved all `rfd::FileDialog` calls (`Edit Video`, `60 Seconds`, `Select cookies.txt`) onto dedicated OS threads bridged via async channels, eliminating Win32 COM re-entrancy panics in GPUI.
- **Home filter bar redesign (Task 7):** Search strictly filters by asset description/name (`title`/`file_name`), paired with 3 clean dropdowns (**Folder**, **Category**, **Format**).
- **Cleaner destination label (Task 8):** Renamed download destination label to **`Destination Folder`** / **`Pasta de Destino`**.
- **New `History` (`Histórico`) sidebar tab (Task 9):** Synchronized SQLite migration `2026_12_15_000002_create_activity_history.rs` across all 3 targets + `GET /api/v1/history` + full audit log UI.
- **Built-in MCP Server + `MCP` tab & docs (Task 10):** JSON-RPC 2.0 MCP server in Desktop supporting stdio (`--mcp`) and local HTTP (`127.0.0.1:7337/mcp`), 11 autonomous tools, 2 live resources, copyable configs, and `docs/mcp-server.md`.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `web/` (frontend) | `bun run build` (React + Inertia + Tailwind v4) | OK (`app.css` 42.12 kB, `app.js` 582.49 kB, 4.18s) |
| `web/` (Rust) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 tests incl. Level-2 subfolders & `/api/v1/history`, 50.5s) |
| `desktop/` (Rust) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 16 tests incl. subfolders, history & MCP JSON-RPC + offline E2E) |
| **E2E Real (5 platforms)** | `desktop/tests/e2e_platforms_test.rs` (`--ignored --nocapture`) | OK (42.44s): YouTube, X.com, Reddit, Instagram, TikTok, MP4→MP3, Trim+Crop, Rename+Move |
| `mobile/` (Rust + Slint) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 8 tests, 1m59s) |

## Next Step

- Commit & push `v1.4.0`, build synchronized release binaries (`Web` + `Desktop` + `Mobile APK`), smoke-test `memevault-desktop_*.exe --version` and `--mcp`, and publish `v1.4.0` (`Build DD-MM-YYYY HH:mm`) to GitHub Releases.
