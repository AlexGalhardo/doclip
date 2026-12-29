# 046 — Export playlists and author collections as `.zip` and `.rar` archives (Tri-target + CLI)

- Priority: P1 (requested by the owner on 2026-12-29, for v0.19.0). Effort: M. Risk: LOW.
- Planned at: commit `f227ba4`, 2026-12-29.
- Depends on: 039, 041.
- Surfaces: `shared/archive_export.rs`, `shared/i18n.rs`, `desktop/`, `web/`, `mobile/`.

## Why

Users want a one-click way to package a single playlist or an entire artist/parent folder (including every child playlist inside it) into a `.zip` or `.rar` archive for cloud backup (Google Drive, OneDrive, iCloud), sharing, or offline archival.

## Behaviour

### 1. Shared archive engine (`shared/archive_export.rs`)
- `ArchiveFormat` enum: `Zip`, `Rar` with `extension()`, `mime_type()`, `FromStr`.
- Scope resolution reuses `vault_scope_ids(vaults, vault_id)`:
  - Selecting a single playlist (`games` or `artist/album`) packages all of its clips (`video/`, `audio/`), companion subtitles, optional playlist cover image, and a clean `manifest.json` describing every clip (title, file name, format, duration, platform, source URL, category).
  - Selecting a top-level artist/parent folder (`two_steps_from_hell`) packages direct clips **and** every nested child playlist (`two_steps_from_hell/unleashed/...`, `two_steps_from_hell/skyworld/...`) preserving the folder hierarchy inside the archive!
- **`.zip` (100% native pure Rust, zero external crates):**
  - Streaming ZIP writer writing directly to `BufWriter<File>` (never buffers large videos in RAM) with standard IEEE CRC-32 and Store method (`0`, instantaneous for already-compressed MP4/MP3/MKV/WebM media, with ZIP64 headers when entry or archive size exceeds `u32::MAX`).
  - Works identically offline on Windows, Linux, macOS, Web, Android, and CLI.
- **`.rar` (native `rar` / WinRAR CLI integration):**
  - Discovers trusted `rar` / `Rar.exe` (`PATH`, `%ProgramFiles%\WinRAR\Rar.exe`, `%ProgramFiles(x86)\WinRAR\Rar.exe`, `/usr/bin/rar`, `/usr/local/bin/rar`).
  - Stages the exact folder hierarchy into an isolated temp directory (using hardlinks when on the same filesystem, falling back to file copy), invokes `rar a -ep1 -r -m0 -y -- <dest.rar> <stage_root>/*`, and cleans up the staging directory deterministically.
  - When `rar` / WinRAR is not installed (e.g. Android or fresh OS without RARLAB's proprietary encoder), returns a clear localized error explaining how to install WinRAR/`rar` and suggesting `.zip`.

### 2. Tri-target & CLI parity
- **Desktop (`desktop/src/ui/library.rs`):** Add **"Export .zip"** and **"Export .rar"** to each playlist / artist folder menu -> native `rfd::FileDialog` -> background export -> confirmation toast.
- **Web (`web/src/routes/web.rs`, `web/src/http/handlers/api.rs`, `web/resources/js/components/library/PlaylistRail.tsx`):**
  - `GET /api/v1/vaults/{id}/export?format=zip|rar` inside `RequireSession`, streaming the generated archive with `Content-Disposition: attachment; filename="<slug>.<ext>"` and cleaning up temporary files.
  - Add **"Download as .zip"** and **"Download as .rar"** actions in `PlaylistRail.tsx` playlist and artist menus.
- **Android (`mobile/src/mobile.rs`, `mobile/ui/app.slint`):**
  - Export playlist / artist collection as `.zip` directly into `exports/` (pure-Rust native ZIP works on-device with zero JNI) and show a clear message for `.rar`.
- **CLI (`doclip playlist export <id|name> [--format zip|rar] [-o <path>]`):**
  - Package any playlist or artist folder directly from the terminal, returning structured JSON with entry count, total bytes, and output path.

## Tests

- `shared/archive_export.rs`: tests single playlist `.zip`, parent artist folder + nested child playlists `.zip` (verifying `manifest.json`, folder structure, companion subtitles, cover image, and CRC-32 via Python `zipfile.ZipFile.testzip()` / Rust reader), plus `.rar` execution when `Rar.exe` is present and clean error when absent.
- `web/tests/web_test.rs`: authenticated `GET /api/v1/vaults/{id}/export?format=zip` returns `200 OK` with `application/zip` and valid `PK\x03\x04` signature; unauthenticated returns `401`; invalid format returns `422`.
- `desktop/tests/cli_test.rs`: `doclip playlist export` round-trip.

## Done when

`cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, and `cargo test --locked -j 1` pass sequentially across `web/`, `desktop/`, and `mobile/`, plus `bun run typecheck`, `bun run test`, and `bun run build` in `web/`.
