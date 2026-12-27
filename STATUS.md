# STATUS — DoClip

**Updated at:** 27/12/2026 10:20 BRT (`America/Sao_Paulo`)
**Version:** `v0.17.0` ready for merge in PR #13 (`release/v0.17.0` -> `main`; `v0.16.0` currently published)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Completed in `v0.17.0`

- **UI v2 across Desktop, Web, and Android (Plans 026–029, 035):** Unified design tokens (`shared/design.rs`), redesigned 3-target interfaces, FigCraft `design/v2/` refreshed (203 frames, 0 issues), and updated UI v2 screenshots in `README.md` and `site/`.
- **Account creation on first run & security hardening (Plans 018, 032):** No ready-made `alex` account on fresh databases, 5 single-use backup codes, password/2FA hardening, login rate-limiting/backoff, simplified `Login` screen heading across all 3 targets, and web password change + backup code regeneration.
- **Cancel active downloads (Plan 036):** Cancel button during active downloads (< 100%) on Desktop, Web (`POST /api/v1/downloads/{job_id}/cancel` behind `RequireSession` + CSRF), and Android (`cancelActiveDownload`), killing child process trees, cleaning partial `.part`/`.ytdl` files, with no DB row and no error telemetry.
- **Per-video quality selector (Plan 037):** Probes available resolutions (`360p`–`2160p`) via `yt-dlp --dump-json` before downloading, honors user-selected resolution (never downscales 1440p/4K), and skips automatic re-encode when streams arrive already compressed in the chosen container.
- **Expanded formats, HLS/DASH streaming, and subtitles (Plan 038):** 11 core formats (`MP4`, `MKV`, `WEBM`, `MOV`, `MP3`, `M4A`, `AAC`, `FLAC`, `WAV`, `OGG`, `OPUS`), lossless `FLAC`/`WAV` protection from lossy compression, public `https://` HLS/DASH (`.m3u8`, `.mpd`, `.m3u`) input with SSRF protection, DRM plain-language errors, and `SRT`/`VTT`/`ASS`/`SSA` companion subtitles + "Subtitles only" mode across all 3 targets (including secure `/media/{id}/subtitles/{file}` serving and `<track>` rendering on Web).
- **Live GitHub Releases Changelog:** Added a **Changelog** footer entry across Desktop, Web, and Android that fetches official GitHub Releases live (`api.github.com/repos/AlexGalhardo/doclip/releases`) with instant offline fallback to embedded `CHANGELOG.md`.
- **Parallel MCP playlists/channels & zero-cookie Reddit (Plans 031, 034):** All 29 MCP tools verified end-to-end against `doclip-desktop.exe --mcp` (including `.webm` + `.vtt` subtitles, `.flac`, `subtitles_only`, playlist jobs, and cancel); 27/27 public links verified without cookies across all 5 sites.
- **Desktop RPA QA robot & accessibility (Plan 033):** Standalone Windows UIA QA harness (`rpa/`) with 21 scenarios, silent non-intrusive background mode (`HWND_BOTTOM` + `SWP_NOACTIVATE`), and `.role(accesskit::Role::Button)` fixes exposing Desktop navigation and controls to Windows UIA/screen readers.
- **GitHub Issue #12 closed:** Verified fixed (`afdb9f5`, `ZipModesTest` passing on JVM) and closed on GitHub.

## Quality & Tests Verified for `v0.17.0`

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` | `bun run build` | OK |
| `web/` | `bunx tsc --noEmit`, `bun test` (53 tests), `bun run build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (141 tests) | OK (0 warnings) |
| `desktop/` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (237 tests), `cargo build --bin doclip-desktop` | OK (0 warnings) |
| `mobile/` | `javac -Xlint:all` (`android-35/android.jar`), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (146 tests) | OK (0 warnings) |
| **MCP E2E** | All 29/29 tools + 5 protocol methods against real `doclip-desktop.exe --mcp` (local FFmpeg + live YouTube WebM/FLAC/subtitles/playlist cancel) | OK (29/29 PASS) |
| **Auto-Update** | `self_update` (19 tests) + `updater` (6 tests) + live GitHub Releases test (`live_latest_release_downloads_verifies_and_swaps`: downloaded `0.16.0`, 60,137,984 bytes, SHA-256 + atomic swap + cleanup) | OK (26/26 PASS) |
| **Desktop RPA** | `doclip-rpa` silent `--background` mode (`first-run`, `sign-in`, `recovery`, `two-factor`, `sidebar` + Changelog, `history`, `assistants` + HTTP `/health`, `mini-assistant`, `delete` clip guard) | OK (8/8 unit + silent background UIA scenarios verified) |

## Next steps (owner)

1. Review and merge PR #13 (`https://github.com/AlexGalhardo/doclip/pull/13`) — a **merge commit** is recommended to preserve every commit link in `CHANGELOG.md`.
2. Run `build-all-release.bat --publish` to build and publish synchronized `v0.17.0` artifacts (Windows Desktop, Web, Android signed APK) to GitHub Releases.
3. Test the signed `v0.17.0` APK on a physical Android phone.
