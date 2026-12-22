# STATUS — DoClip

**Updated at:** 22/12/2026 07:27 BRT (`America/Sao_Paulo`)
**Version:** `v0.14.0` (branch `release/v0.14.0` -> `main`, PR #9)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Current state

All `TODO.md` items (`1`–`14`) and MCP full feature parity (`25` tools + `4` live resources) are implemented, verified across all targets, and pushed to PR #9 (`release/v0.14.0`) ready for rebase merge.

### Next steps (manual verification & release)

| # | Next step |
| :-: | :--- |
| 1 | Rebase-merge PR #9 (`release/v0.14.0` -> `main`). |
| 2 | Visual check of the new UI running on desktop, web, and Android (Edit Video, 60 Seconds, History, ultrawide 3-column Download, mini player, accent colors, Error Reports card in Settings). |
| 3 | Test `mobile/doclip-mobile.apk` on the Galaxy S20 FE via **wireless** ADB debugging (phone USB port reports moisture): open, wait ~10 s on the signup screen, go back and reopen, share a link into the app. |
| 4 | Run `build-all-release.bat --publish` after merging PR #9 to publish `v0.14.0` artifacts on GitHub Releases and refresh local `desktop/doclip-desktop.exe`, `desktop/doclip-desktop-v0.14.0.exe`, and `web/doclip-web.exe`. |

## Completed in `v0.14.0`

- **MCP parity:** 25 JSON-RPC 2.0 tools + 4 live resources (`desktop/src/services/mcp.rs`, `desktop/src/ui/mcp.rs`, `docs/mcp-server.md`).
- **Items 2, 6:** minimum window 1024×600; window title `DoClip <version>`.
- **Item 3:** six accent colors in Settings (green, blue, red, orange, mono, purple) applied across Desktop, Web, and Android.
- **Items 4, 5, 10:** skip buttons removed, 0–100 persisted volume slider, seek bar, and fullscreen playback on all three targets.
- **Item 7:** duration ceiling raised to 2 hours (web uploads up to 8 GB).
- **Item 8:** automatic retry up to 5 sequential attempts on HTTP 403 (`shared/media.rs` and `LocalYtDlpEngine.java`).
- **Item 9:** structured, sanitized automatic error reporting (`shared/telemetry.rs`, `docs/error-reporting.md`) wired across Desktop (`desktop/src/ui/error_reports.rs`, backend, panic hook), Web (`web/src/http/handlers/error_reports.rs`, `ErrorReportsCard.tsx`, `errorReports.ts`, API + browser errors, panic hook), and Android (`mobile/src/mobile/reports.rs`, `CrashReport.java`, `DoClipActivity.java` `githubRequest`/`onFailure`, JNI bridge, panic hook). Token stored in `telemetry_token` (gitignored), never returned to clients or MCP.
- **Items 11, 14:** ultrawide three-column Download, 25% wider sidebar, larger base font, wider Library/Home previews.
- **Item 12:** persistent mini player on all three targets (audio footer bar + floating bottom-right video player).
- **Item 13:** FigCraft mockups (`design/screens-v0.15/`) approved and implemented for Edit Video, 60 Seconds, and History across Desktop, Web, and Android.
- **Android crash on signup:** fixed (`System.loadLibrary("app")` added in `DoClipActivity.java`, verified statically by `mobile/tests/jni_contract_test.rs`).

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` | `bun run build` | OK (Astro static build, 1 page) |
| `web/` | `bunx tsc --noEmit`, `bun test`, `bun run build`, `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, `cargo test -j 1` | OK (17 TS tests, 51 Rust tests, 0 warnings) |
| `desktop/` | `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, `cargo test -j 1` | OK (80 Rust tests passed, 1 ignored live E2E, 0 warnings) |
| `mobile/` | `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, `cargo test -j 1` | OK (59 Rust tests incl. 6 JNI contract tests, 0 warnings) |
| Android APK | `mobile/build-apk.bat` (`aarch64-linux-android` + `javac` + yt-dlp runtime bundle) | OK, rebuilt 22/12/2026 07:25 BRT (127.8 MB); ready for device test |
| Parity | All 6 SQLite migrations + `assets/logo.png` hash check across `desktop/`, `web/`, `mobile/` | OK (byte-for-byte identical) |

## Android build notes

- `mobile/build-apk.bat` requires SDK platform 35: set `ANDROID_HOME=%LOCALAPPDATA%\PatrimonioAndroid\sdk`, `ANDROID_NDK_ROOT=%LOCALAPPDATA%\PatrimonioAndroid\android-ndk-r30`, and `JAVA_HOME=C:\Program Files\Eclipse Adoptium\jdk-21.0.12.101-hotspot`.
- Output: `mobile/doclip-mobile.apk` (gitignored, signed with the local debug keystore). If it refuses to install over `v0.13.0`, uninstall the old app first.

## Open risks and decisions

- Every download/upload is still recompressed with FFmpeg: slow for 2 h videos, with no cancel.
- Long web operations are still synchronous requests; the browser or an MCP client may time out although the work finishes.
- Copies in `uploads/` and the filmstrip cache are never cleaned up.
- Anyone with UI zoom saved at 120% on an ultrawide monitor now gets about 144% of the old size; set it back to 100%.
- Desktop fullscreen decodes up to 1080p; CPU cost on ultrawide is unmeasured.
- Android: the editor shows a poster that opens the native player (no embedded video); aspect chips are preview only; playback pauses in background.
- Android (older behaviour): segment muxing may drop samples at the start of each part.
- Auto-logout: on Android, playing media now counts as activity. Confirm this is wanted.
- Desktop on Windows: renaming or deleting the playing file right after pausing retries on lock, though very slow handle release may still surface "file in use".
