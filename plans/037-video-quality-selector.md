# 037 — Video quality selector probed per video (360p to 2160p)

- Priority: P1 (asked by the owner on 2026-12-27, for v0.18.0). Effort: M. Risk: LOW.
- Surfaces: `shared/domain.rs`, `shared/media.rs`, `shared/i18n.rs`, `desktop/`, `web/`, `mobile/`.

## Why

Video downloads always default to a fixed `<=1080p` cap. Users want to choose the resolution (`360p`, `480p`, `720p`, `1080p`, `1440p`, `2160p`) based on what that specific video actually provides, before starting the download.

## Behaviour

1. **Probe available qualities (`shared/domain.rs`, `shared/media.rs`)**:
   - Define `VideoQualityOption { height: u32, label: String, estimated_bytes: Option<u64> }` and standard ladder `[360, 480, 720, 1080, 1440, 2160]`.
   - Extend `RemoteProbe` with `available_qualities: Vec<VideoQualityOption>` extracted from `formats[]` in the existing Stage 1 `yt-dlp --dump-json` response (no extra network request).
   - For each standard height `h` present in `formats[]` (video streams where `vcodec != "none"` and `height >= h` matched to the closest tier, or exact heights), collect only the tiers actually supported by that video, ordered ascending (`360p`..`2160p`), along with the best estimated size (video + best audio) when available.
   - If a source exposes a single non-standard height (e.g. a 540p social clip), expose that height or `"Best available"` cleanly so the user is never stuck with an empty list.

2. **Selection & yt-dlp format string (`shared/media.rs`, `LocalYtDlpEngine.java`)**:
   - Add `max_height: Option<u32>` to `DownloadRequest` (default `None` = best up to 1080p for backward compatibility with MCP/older callers; when set to e.g. `2160`, use `bestvideo[height<=2160]+bestaudio/best[height<=2160]/best` with container preferences).
   - **Compression interaction (owner decision, 2026-12-27):** Always respect the user's chosen resolution — never downscale `1440p` or `2160p` to `1080p`. Skip automatic post-download re-encode when the downloaded video is already compressed in the chosen container (keeping the manual Compress button in the Library).

3. **Tri-target UI (`desktop/`, `web/`, `mobile/`)**:
   - **Desktop & Web:** Already probe the pasted link automatically. Once the probe completes and a video format is selected, show the **Quality** selector populated exclusively with `probe.available_qualities` (plus estimated size when known), defaulting to the highest available up to `1080p` (or highest available if lower). Hide the quality selector when an audio-only format is selected.
   - **Android:** Add a lightweight probe step (`probeUrl` via `LocalYtDlpEngine`) triggered when a valid URL is pasted/changed on the Download screen, populating the Quality sheet/selector from the real available heights before the user taps Download; pass `max_height` in the `local_download` JSON request.
   - **MCP (`desktop/src/services/mcp.rs`):** Accept optional `max_height` on `download_media` and return `available_qualities` from `probe_url` / preview tools if present.

## Tests

- Unit tests on JSON fixtures from `yt-dlp --dump-json`: 4K YouTube video yields `[360, 480, 720, 1080, 1440, 2160]`; 720p clip yields `[360, 480, 720]`; audio-only or non-standard height handled gracefully; format selector string honors `max_height` and container.
- Compression test verifies a `2160p` download is never downscaled to `1080p`.
- Frontend TS test + Rust API tests verify `available_qualities` round-trip and `max_height` validation (`360..=4320`).

## Done when

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass in `web/`, `desktop/`, and `mobile/`, plus `bunx tsc --noEmit`, `bun test`, and `bun run build` in `web/`.
