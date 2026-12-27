# 036 — Cancel an active download before it finishes

- Priority: P1 (asked by the owner on 2026-12-27, for v0.18.0). Effort: M. Risk: LOW.
- Surfaces: `shared/media.rs`, `shared/i18n.rs`, `desktop/`, `web/`, `mobile/`.

## Why

Once a download starts, the user has to wait for it to finish (or close the app), even if they pasted the wrong link or picked the wrong format.

## Behaviour

1. **Shared (`shared/media.rs`)**:
   - Accept an optional cancellation flag (`Option<&AtomicBool>`) in `download_from_platform_with_progress` (and a thin wrapper keeping existing callers working).
   - Poll cancellation while waiting on Stage 1 (`--dump-json`), Stage 2 (`yt-dlp` progress lines), and post-processing (`ffmpeg` / compression).
   - When cancelled: kill the running child process (`child.kill()` + `child.wait()`), remove any partial/temp files for that stem (`<stem>.*`, `*.part`, `*.ytdl`, `.doclip_cmp_*`), and return a dedicated `DownloadError::Cancelled` (or typed error / sentinel recognized cleanly without filing an error report in `telemetry.rs`!).
   - Never register a cancelled download in SQLite or History as a completed asset.

2. **Desktop (`desktop/`)**:
   - Store an `Arc<AtomicBool>` for the active download job in `DoClipApp`.
   - Show a visible **Cancel** button beside the download progress bar while a download is running (`stage > 0`).
   - Clicking Cancel flips the flag, kills `yt-dlp`/`ffmpeg`, clears the progress UI, shows a neutral status message (not an error toast, no telemetry error report), and re-enables the form.

3. **Web (`web/`)**:
   - Track an `Arc<AtomicBool>` per running download job in the web job store.
   - Add `POST /api/v1/downloads/{job_id}/cancel` inside the `RequireSession` group (`web/src/routes/web.rs`), guarded with CSRF (`apiFetch`).
   - Return `{ "cancelled": true }` and transition the job state to `cancelled`.
   - Show a **Cancel** button on `Download.tsx` while a download is active; when clicked, call the endpoint, stop polling cleanly, and display the neutral cancelled message.

4. **Android (`mobile/`)**:
   - In `LocalYtDlpEngine.java`, track the active `AtomicReference<Process>` and `AtomicBoolean cancelled` for the current download.
   - Expose `cancelDownload()` in `DoClipActivity.java` and `PlatformBridge::cancel_download()` in `mobile/src/mobile.rs` + `mobile/src/android.rs` (keeping `jni_contract_test.rs` passing).
   - When tapped, call `destroyForcibly()` on the child process, clean `<stem>.*` and `*.part` files, reset `download-stage = 0`, and show a neutral cancelled message.

5. **i18n (`shared/i18n.rs`, `web/resources/js/i18n.ts`, `mobile/src/mobile/text.rs`)**:
   - Localized "Cancel download" / "Cancelling..." / "Download cancelled." strings in English, Portuguese, and Spanish.

## Tests

- Unit/integration test with stand-in slow `yt-dlp`: cancelling mid-download stops the child quickly, leaves zero partial files on disk, creates zero DB records, and triggers zero error reports.
- Web API test: `POST /api/v1/downloads/{job_id}/cancel` requires session + CSRF, rejects unknown job IDs cleanly, and marks a running job cancelled.
- Android JNI contract test verifies `cancelDownload` signature parity.

## Done when

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass in `web/`, `desktop/`, and `mobile/`, plus `bunx tsc --noEmit`, `bun test`, and `bun run build` in `web/`.
