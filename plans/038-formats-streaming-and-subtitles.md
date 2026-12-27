# 038 — Expanded media formats, HLS/DASH streaming input, and subtitles

- Priority: P1 (asked by the owner on 2026-12-27, for v0.18.0). Effort: L. Risk: MED.
- Depends on: 036 (cancel), 037 (quality probe), 034 (Reddit/site check).
- Surfaces: `shared/domain.rs`, `shared/media.rs`, `shared/store.rs`, `shared/i18n.rs`, `desktop/`, `web/`, `mobile/`.

## Why

DoClip currently only downloads `.mp4` and `.mp3` from 5 social platforms. Users want high-value video and audio containers, direct HLS/DASH stream URLs, and separate subtitle downloads in the language of their choice, inspected with FFprobe for accurate codec/container metadata.

## Approved Scope (owner decisions, 2026-12-27)

1. **Video containers (core):** `mp4`, `mkv`, `webm`, `mov`.
2. **Audio formats (core):** `mp3`, `m4a`, `aac`, `flac`, `wav`, `ogg`, `opus`.
3. **Streaming input (manifest URLs):** `HLS (.m3u8)`, `MPEG-DASH (.mpd)`, `M3U (.m3u)` (segments `.ts`/`.m4s` assembled by `yt-dlp` + `ffmpeg` into the chosen output format).
4. **Subtitles:** `srt`, `vtt`, `ass`, `ssa`.
   - Stored alongside the video in the vault (`video/<stem>.<lang>.<ext>`) as attachments on the clip (with download/view controls and `<track>` in the Web player when `.vtt`/converted).
   - Also supports **Subtitles only** mode (downloads the subtitle file without downloading the video).
5. **Codec & container inspection:** `ffprobe` extracts video codec (`h264`, `hevc`, `av1`, `vp9`, `vp8`, etc.), audio codec (`aac`, `mp3`, `opus`, `vorbis`, `flac`, `alac`), container format, bitrate, resolution, and duration.
6. **Compression rule:** Never auto-compress lossless audio (`flac`, `wav`) or re-encode video when already compressed in the chosen container; never downscale the user's chosen quality.

## Behaviour

### 1. Domain (`shared/domain.rs`)
- Expand `DownloadFormat` enum:
  - Video: `Mp4`, `Mkv`, `Webm`, `Mov`
  - Audio: `Mp3`, `M4a`, `Aac`, `Flac`, `Wav`, `Ogg`, `Opus`
  - Helper methods: `is_video()`, `is_audio()`, `is_lossless()`, `extension()`, `mime_type()`, `yt_dlp_audio_format()`, `vault_subdir()` (`"video"` vs `"audio"`).
- Add `SubtitleFormat` enum (`Srt`, `Vtt`, `Ass`, `Ssa`) and `SubtitleTrack { lang: String, label: String, auto_generated: bool }`.
- Extend `MediaPlatform` with `DirectStream` for public `https://` URLs pointing to `.m3u8`, `.mpd`, or `.m3u` manifests (path ends with extension, ignoring query string).
  - Security: `https://` only, refuse loopback/private/link-local hosts to prevent SSRF on Web, enforce the 2-hour ceiling, return a clear error for DRM-encrypted streams.
- Extend `MediaProbe` with `video_codec`, `audio_codec`, `container`, and `bitrate_kbps` from `ffprobe`.
- Extend `RemoteProbe` with `subtitles: Vec<SubtitleTrack>` parsed from `subtitles` + `automatic_captions` in `yt-dlp --dump-json`.

### 2. Media pipeline (`shared/media.rs`, `LocalYtDlpEngine.java`)
- **Video downloads:**
  - `mp4`: prefer H.264/MP4 + M4A (`--merge-output-format mp4`), remux/encode only when needed.
  - `mkv`: best video + best audio (`--merge-output-format mkv`).
  - `webm`: prefer VP9/AV1 + Opus (`--merge-output-format webm`).
  - `mov`: best video + AAC/M4A (`--merge-output-format mov` / `--remux-video mov`).
- **Audio downloads:**
  - `yt-dlp -x --audio-format <mp3|m4a|aac|flac|wav|vorbis|opus>` (note: `yt-dlp` uses `vorbis` to produce `.ogg` and `opus` for `.opus`; map quality cleanly: `-q 5` for lossy `mp3`/`ogg`, default/best for `aac`/`m4a`/`opus`, lossless for `flac`/`wav`).
- **Streaming input (`DirectStream`):**
  - Pass `--` + URL to `yt-dlp` with `--ffmpeg-location` and the chosen output format/quality; handle live streams (refuse unbounded live streams as today) and DRM errors cleanly.
- **Subtitles:**
  - When downloading video + subtitle: pass `--write-subs` (and `--write-auto-subs` if selected track is auto-generated), `--sub-langs <lang>`, `--convert-subs <srt|vtt|ass|ssa>`. Locate `<stem>.<lang>.<ext>` beside the video in `video/`.
  - When downloading **subtitles only**: pass `--skip-download` with the same subtitle flags, saving `<stem>.<lang>.<ext>` into the chosen playlist's `video/` folder (or a `subtitles/` companion lookup) and returning the file path/info without failing for missing video.
  - Helper `list_clip_subtitles(video_path: &Path) -> Vec<SubtitleFile>` scans the video's folder for `<stem>.<lang>.(srt|vtt|ass|ssa)` so no schema migration is required!
  - Cleanup on clip delete/rename/move: when a video is deleted, renamed, or moved in `shared/store.rs`, also delete/rename/move its companion `<stem>.*.(srt|vtt|ass|ssa)` files!

### 3. Playback & compatibility across targets
- **Web (`web/`):**
  - Serve media with the exact `Content-Type` for all 11 formats (`video/mp4`, `video/x-matroska`, `video/webm`, `video/quicktime`, `audio/mpeg`, `audio/mp4`, `audio/aac`, `audio/flac`, `audio/wav`, `audio/ogg`, `audio/opus`).
  - Serve companion subtitles via `GET /media/{id}/subtitles/{file}` (inside `RequireSession`, strict basename validation preventing traversal) with `text/vtt` / `text/plain`, and render `<track>` in `<video>` for `.vtt` (plus download button for all subtitle files).
  - For containers browsers cannot decode inline (e.g. `mkv` / `mov` on unsupported browsers), show a clean fallback notice with a one-click Download / Open file action rather than a broken black player.
- **Desktop (`desktop/`):**
  - FFmpeg inline player decodes all 4 video containers and audio formats; show codec/container summary and companion subtitle badges (with "Open folder" / copy path) on clip details.
- **Android (`mobile/`):**
  - Support selecting all 4 video + 7 audio formats, HLS/DASH input URLs, and subtitle download in `LocalYtDlpEngine.java`.
  - Keep `MediaMuxer` trim/60s split enabled for `mp4`/`webm` (formats Android's `MediaMuxer` supports) and show a clear message if asked to lossless-mux an unsupported container.

### 4. UI (`desktop/`, `web/`, `mobile/`)
- Organize format selection cleanly into **Video** (`MP4`, `MKV`, `WEBM`, `MOV`), **Audio** (`MP3`, `M4A`, `AAC`, `FLAC`, `WAV`, `OGG`, `OPUS`), plus an optional **Subtitles** row (when the probed video has subtitles: None / language picker + format `SRT`, `VTT`, `ASS`, `SSA` + checkbox/mode "Subtitles only").
- Keep the Download screen clean and uncluttered (grouped selector/chips, default `MP4`, matching `design/v2/`).

## Tests

- `shared/domain.rs`: parse/round-trip all 11 formats + 4 subtitle formats; `DirectStream` URL detection (accepts `https://.../master.m3u8?token=x`, `https://.../manifest.mpd`, rejects `http://`, `localhost`, `127.0.0.1`, private IPs, random `.html`).
- `shared/media.rs`: `yt-dlp` argument generation for every video/audio/subtitle mode; `ffprobe` codec/container parsing; `list_clip_subtitles` discovery; companion subtitle rename/move/delete in `shared/store.rs`.
- `web/`: HTTP Content-Type + Range streaming for new formats, subtitle route security (auth + path traversal blocked), frontend TS tests.
- `mobile/`: JNI contract + format mapping tests.

## Done when

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass in `web/`, `desktop/`, and `mobile/`, plus `bunx tsc --noEmit`, `bun test`, and `bun run build` in `web/`.
