# 040 — Advanced download pipeline (sections, SponsorBlock, rate/proxy, item picker, URL dedup) and Video-to-GIF

- Priority: P1 (inspired by Downbit `0.2.x` changelog, for v0.19.0). Effort: M. Risk: LOW.
- Planned at: commit `f227ba4`, 2026-12-29.
- Depends on: 039 (expanded sites).
- Surfaces: `shared/domain.rs`, `shared/media.rs`, `shared/store.rs`, `desktop/src/services/backend.rs`, `desktop/src/services/playlist_jobs.rs`.

## Why

Studying Downbit's changelog and CLI docs highlights several high-value media capabilities that fit naturally on top of DoClip's existing `yt-dlp` + `FFmpeg` pipeline with zero new external runtime dependencies:

1. **Section downloads (`--section 1:00-2:30`):** fetch only a slice of a remote video via `yt-dlp --download-sections` instead of downloading a full 2-hour stream and cutting later.
2. **SponsorBlock (`--sponsors-remove` / `--sponsors-mark`):** strip or mark sponsored segments on YouTube via `yt-dlp --sponsorblock-remove` / `--sponsorblock-mark`.
3. **Network controls (`--rate 2M`, `--proxy URL`, per-call cookies override):** let power users and scripts cap bandwidth, route through HTTP/SOCKS5 proxies, or pass a specific cookie file / disable cookies for a single command.
4. **Playlist item picker (`--items 1,3,5-7`):** select exact 1-based items from a remote playlist or 60-second split instead of downloading every item.
5. **URL deduplication (`find_asset_by_source_url`):** skip re-downloading a link that already exists on disk in the library unless `--force` is passed.
6. **Video-to-GIF conversion (`convert_video_to_gif`):** convert any library clip or local video file into a palette-optimized `.gif` via FFmpeg (`palettegen` + `paletteuse`), with configurable width, FPS, and optional start/end trim range (matching Downbit `0.2.10`).

## Behaviour

### 1. Domain parsers & validators (`shared/domain.rs`)
- `parse_timestamp_secs(raw: &str) -> Result<f64, String>`: accepts plain seconds (`90`, `12.5`), `MM:SS` (`1:30`), or `HH:MM:SS` (`1:02:15.5`). Rejects negative, NaN, or malformed values.
- `parse_section_spec(raw: &str) -> Result<SectionSpec, String>`: parses `START-END`, `START-`, or `-END` (e.g. `1:00-2:30`, `0:15-`, `-45`) into `SectionSpec { start_secs: Option<f64>, end_secs: Option<f64> }`, validates `start < end` and duration within `MAX_DURATION_SECS`, and formats canonical `yt-dlp` `--download-sections` argument `*<start>-<end>` (or `*<start>-inf`).
- `parse_item_selection(raw: &str) -> Result<Vec<usize>, String>`: parses comma-separated 1-based indices and ranges (`1,3,5-7`) into sorted, deduplicated 1-based indices (rejecting `0`, inverted ranges `7-5`, empty strings, or excessive ranges > `5000`).
- `validate_rate_limit(raw: &str) -> Result<String, String>`: accepts `yt-dlp` rate strings like `500K`, `2M`, `1.5M`, `100000` (strict ASCII digits + optional decimal + optional `K`/`M`/`G` suffix; rejects flags/shell metacharacters).
- `validate_proxy_url(raw: &str) -> Result<String, String>`: accepts `http://`, `https://`, `socks4://`, `socks5://`, `socks5h://` URLs without whitespace or control chars.
- `validate_sponsorblock_categories(raw: &str) -> Result<String, String>`: validates comma-separated SponsorBlock categories (`default`, `all`, `sponsor`, `intro`, `outro`, `selfpromo`, `preview`, `filler`, `interaction`, `music_offtopic`, `poi_highlight`, `chapter`).
- `GifRequest` / `GifResult` structs with validated bounds (`width: 120..=1280`, default `480`; `fps: 1..=30`, default `12`; optional `TrimRange`, max GIF clip duration `120s` to prevent multi-gigabyte accidental GIFs).

### 2. Media pipeline (`shared/media.rs`)
- Extend `DownloadRequest` with optional fields (defaulting to `None` so all existing callers stay clean via `..Default::default()` or explicit `None`):
  - `section: Option<SectionSpec>` -> passes `--download-sections *<start>-<end>` (and `--force-keyframes-at-cuts` when appropriate).
  - `sponsors_remove: Option<String>` -> passes `--sponsorblock-remove <cats>`.
  - `sponsors_mark: Option<String>` -> passes `--sponsorblock-mark <cats>`.
  - `rate_limit: Option<String>` -> passes `--limit-rate <rate>`.
  - `proxy: Option<String>` -> passes `--proxy <url>`.
- Add helper `build_ytdlp_extra_args(req: &DownloadRequest) -> Vec<String>` so argument construction is pure and directly unit-testable.
- Add `convert_video_to_gif(tools: &MediaTools, req: &GifRequest) -> Result<GifResult, String>`:
  - Probes source video with `ffprobe`, validates trim range and max GIF span (`<= 120s`), validates output directory, writes to an isolated temp `.gif` beside destination and atomically renames on success.
  - Uses FFmpeg two-step `split[s0][s1];[s0]palettegen=stats_mode=diff[p];[s1][p]paletteuse=dither=bayer:bayer_scale=3` filtergraph scaled to `width:-1:flags=lanczos` at `fps` for crisp colors and compact file size.

### 3. Store & Backend (`shared/store.rs`, `desktop/src/services/backend.rs`, `desktop/src/services/playlist_jobs.rs`)
- Add `store::find_asset_by_source_url(url: &str)` to detect already-downloaded assets whose file still exists on disk.
- Expose `DesktopBackend::find_existing_by_url`, `DesktopBackend::convert_video_to_gif`, and per-call tool overrides (`MediaToolsOverride`: `cookies_file`, `cookies_browser`, `no_cookies`) on `DownloadOptions` + `probe_remote_url_with_tools`.
- Extend `JobRequest` in `desktop/src/services/playlist_jobs.rs` with optional `items: Option<Vec<usize>>` so batch playlist downloads can fetch only selected item numbers (1-based).

## Tests

- `shared/domain.rs`: unit tests for `parse_timestamp_secs`, `parse_section_spec`, `parse_item_selection`, `validate_rate_limit`, `validate_proxy_url`, `validate_sponsorblock_categories`.
- `shared/media.rs`: unit tests for `build_ytdlp_extra_args`, FFmpeg GIF generation on a synthetic test MP4 generated via `ffmpeg -f lavfi -i testsrc`, verifying valid GIF89a magic bytes, non-zero size, and trim bounds enforcement.
- `desktop/`: test `find_existing_by_url` deduplication and playlist `items` filtering.

## Done when

`cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, and `cargo test --locked -j 1` pass sequentially across `web/`, `desktop/`, and `mobile/`.
