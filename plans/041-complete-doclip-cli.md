# 041 — Complete `doclip` CLI for downloads, editing, crops, cuts, 60s split, GIF, playlists, and library management

- Priority: P1 (requested in `TODO.md` #2a after Downbit reference study, for v0.19.0). Effort: L. Risk: LOW.
- Planned at: commit `f227ba4`, 2026-12-29.
- Depends on: 039 (expanded sites), 040 (advanced download & GIF pipeline).
- Surfaces: `desktop/Cargo.toml`, `desktop/src/bin/doclip.rs`, `desktop/src/cli/`, `desktop/src/lib.rs`, `desktop/src/main.rs`, `desktop/tests/cli_test.rs`.

## Why

DoClip already has a mature desktop GUI, web interface, Android app, and MCP server, all backed by the same SQLite library (`shared/doclip.sqlite`), `exports/` playlists, `yt-dlp`, and `FFmpeg`. However, users and automation scripts have no full command-line interface (`doclip`) to download videos/audio, inspect formats, trim/crop clips, split 60s Reels, extract MP3s, convert GIFs, or manage playlists, categories, assets, and settings directly from the terminal.

Downbit proved how compelling a unified native CLI is: `downbit <url>` works out of the box with the app's settings and library, every command supports `--json` for scripts and AI agents, `--quiet` prints file paths, and exit codes are predictable (`0` success, `1` runtime failure, `2` bad usage).

## Architecture

- **Console binary `doclip` (`desktop/src/bin/doclip.rs` + `[[bin]] name = "doclip"` in `desktop/Cargo.toml`):**
  - Uses standard console subsystem on Windows (so `stdout`, `stderr`, pipes, redirection, `--json` NDJSON, and exit codes work natively in PowerShell, cmd.exe, Git Bash, Linux, and macOS).
  - Links directly against `desktop`'s `app` library (`DesktopBackend`, `shared/domain.rs`, `shared/media.rs`, `shared/store.rs`, `services/mcp.rs`, `services/playlist_jobs.rs`) — zero duplicated domain logic and zero new crates required.
- **Unified dispatch in `doclip-desktop` (`desktop/src/main.rs`):**
  - Invoking `doclip-desktop` with no arguments (or only `--no-auto-upgrade` / `--db`) opens the GUI as before.
  - Invoking `doclip-desktop --mcp` keeps backward-compatible MCP stdio behavior.
  - Invoking `doclip-desktop <subcommand>` or `doclip-desktop <https://...>` routes to the exact same `app::cli::run(...)` engine (attaching to parent console on Windows when available).
- **Zero-dependency typed parser (`desktop/src/cli/`):**
  - Split cleanly into focused modules following `rust-best-practices`:
    - `desktop/src/cli/mod.rs` — entry point, exit codes (`0`, `1`, `2`), global flags (`--db`, `--json`, `--quiet`), dispatch, structured JSON/human output helpers.
    - `desktop/src/cli/args.rs` — strongly typed `Command` enum and argument parser with comprehensive `--help` text for root and every subcommand.
    - `desktop/src/cli/download.rs` — `get` / `<url>` shorthand, `info`, `formats`, `sites`, `batch list`, `batch get`, NDJSON progress events, URL deduplication, optional `-o <dir>` export copy.
    - `desktop/src/cli/media_ops.rs` — `edit` (`cut`/`trim`/`crop`), `split60` (`reels`), `audio` (`mp3`/`extract-audio`), `gif`, `compress`, `import`.
    - `desktop/src/cli/library.rs` — `list` (`ls`/`assets`), `asset` (`show`/`rename`/`move`/`delete`), `playlist` (`list`/`create`/`rename`/`move-all`/`cover`/`delete`), `category` (`list`/`create`/`rename`/`move-all`/`delete`), `history`, `settings`, `stats`, `tools`, `mcp`.

## Command Reference

| Command | Aliases | Purpose |
| :--- | :--- | :--- |
| `doclip <url> [flags]` | `get`, `download`, `dl` | Download video/audio/subtitles from any of 31+ sites, HLS/DASH, or any video webpage into the library (and optionally copy to `-o DIR`). Supports `-f`, `-a`, `-q`, `-n`, `-p`, `-c`, `-o`, `-i`, `--section`, `--subs`, `--sub-lang`, `--sub-format`, `--sub-auto`, `--subs-only`, `--sponsors-remove`, `--sponsors-mark`, `--rate`, `--proxy`, `--cookies`, `--cookies-browser`, `--no-cookies`, `--force`, `--platform`, `--json`, `--quiet`. |
| `doclip info <url\|file>` | — | Inspect remote URL (site, title, uploader, duration, qualities, subtitles) or local file (`ffprobe` codecs, resolution, bitrate, duration, size). |
| `doclip formats <url>` | — | List available video qualities, supported output formats, and subtitle languages for a URL. |
| `doclip sites` | — | List all 31 named platforms + HLS/DASH + any public video webpage, grouped by category. |
| `doclip batch list <url>` | — | List items of a remote playlist/channel/set without downloading. |
| `doclip batch get <url>` | — | Parallel batch download of a playlist/channel with `-f`, `--parent`, `-c`, `--items 1,3,5-7`, `--parallel`. |
| `doclip edit <id\|file>` | `cut`, `trim`, `crop` | Trim (`--start`, `--end`) and/or crop (`--crop x,y,w,h` or `--crop-x/y/w/h`) an existing library video or local file via FFmpeg. |
| `doclip split60 <id\|file>` | `reels` | Split a `> 60s` (`<= 2h`) video into 60-second Reels clips, with `--base-name`, `--parts 1,3-5`, `-p`, `-c`. |
| `doclip audio <id\|file>` | `mp3`, `extract-audio` | Extract `.mp3` audio from a library video asset (enforcing duplicate guard) or local file. |
| `doclip gif <id\|file>` | — | Convert a library video or local video file to a palette-optimized `.gif` (`--start`, `--end`, `--section`, `--width`, `--fps`, `-o`). |
| `doclip compress` | — | Batch-compress uncompressed lossy assets via FFmpeg (`--playlist <id\|name>` optional). |
| `doclip import <file>...` | `upload` | Import local video/audio files into a playlist (`-n`, `-p`, `-c`). |
| `doclip list` | `ls`, `assets` | List & filter library assets (`--query`, `--playlist`, `--category`, `--format`, `--compressed`). |
| `doclip asset <subcmd>` | — | `show <id>`, `rename <id> <name>`, `move <id> [--playlist] [--category]`, `delete <id> --yes`. |
| `doclip playlist <subcmd>` | `playlists`, `vault` | `list`, `create <name> [--parent] [--description]`, `rename <id\|name> <new>`, `move-all <src> <dst>`, `cover <id\|name> <img\|--clear>`, `delete <id\|name> [--transfer-to] [--remove-files] --yes`. |
| `doclip category <subcmd>` | `categories` | `list`, `create <name>`, `rename <id\|name> <new>`, `move-all <src> [dst]`, `delete <id\|name> [--transfer-to] --yes`. |
| `doclip history` | — | Show activity audit log (`--limit N`, `--action <kind>`). |
| `doclip settings [k [v]]` | — | View or update shared app preferences (`lang`, `theme`, `zoom_pct`, `accent`, `auto_upgrade`, `auto_logout_mins`, `error_reports`, `cookies_browser`, `cookies_file`). |
| `doclip stats` | — | Show library totals (playlists, categories, videos, audios, duration, disk usage). |
| `doclip tools` | — | Check discovered `yt-dlp`, `ffmpeg`, `ffprobe` paths (plus `tools install-ytdlp` on Windows). |
| `doclip mcp` | — | Start the MCP JSON-RPC stdio server for AI agents. |

## Safety & Ergonomics

- Destructive commands (`asset delete`, `playlist delete`, `category delete`) require explicit `--yes` and refuse to run without it (exit code `2`).
- Playlists and categories can be referenced either by numeric ID (`3`) or by name (`games`, `artist/album`, `GAMES`) — ergonomic in terminal scripts!
- Global `--db <path>` works in any position before or after the subcommand, enabling isolated test databases and multi-library workflows.
- `--json` emits clean JSON (or NDJSON event stream `start`/`info`/`progress`/`done`/`skipped`/`error` for downloads) to `stdout`; human diagnostics go to `stderr` when `--json` or `--quiet` is active.
- Exit codes: `0` success, `1` runtime/media error, `2` invalid CLI usage/arguments.

## Tests

- Unit tests in `desktop/src/cli/args.rs`: parsing every subcommand, aliases, global flags (`--db`, `--json`, `--quiet`), shorthand URL (`doclip https://...`), `--crop x,y,w,h`, `--section`, `--items`, `--parts`, missing `--yes` rejection, unknown flags -> usage error (exit 2).
- End-to-end CLI integration tests in `desktop/tests/cli_test.rs` executing the compiled `doclip` binary against an isolated temporary SQLite database (`--db <tmp>`):
  - `sites --json` (verifies all 31+ sites + `stream` + `web`)
  - `playlist create/list/rename/delete` & `category create/list/rename/delete`
  - `settings` get/set round-trip & `stats --json`
  - Synthetic FFmpeg video creation -> `import`, `list --json`, `info <file> --json`, `edit --start --end --crop`, `audio`, `gif`, `split60 --parts`, `asset rename/move/delete --yes`, `history --json`!

## Done when

`cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, and `cargo test --locked -j 1` (including `cli_test`) pass in `desktop/`, plus `web/` and `mobile/` remain green with 0 warnings.
