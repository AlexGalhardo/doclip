---
name: media-pipeline
description: Operational guide for yt-dlp/youtube-dl downloads across 31+ sites and public video pages, SponsorBlock/section/rate/proxy/cookies controls, FFmpeg/FFprobe trim, visual crop, GIF export, MP4-to-MP3 extraction, 3-hour ceiling, and 60-second Reels splitting.
---

# Skill: Media Pipeline (`yt-dlp` & FFmpeg)

1. **Tool Discovery (`shared/media.rs`):**
   - Resolve `yt-dlp`/`youtube-dl`, `ffmpeg`, and `ffprobe` via `discover_tools_with_cookies(...)` checking saved preferences, `PATH`, `%LOCALAPPDATA%\DoClip\bin`, and standard Windows install paths.
   - Pass `--cookies <file>` when `cookies.txt` is configured (or found in `shared/cookies.txt` / `%LOCALAPPDATA%\DoClip\cookies.txt`) or `--cookies-from-browser <browser>` when a browser is selected in Settings / per-call CLI override.
2. **Supported Sites & Domain Invariants Before Running External Processes:**
   - Validate platform URL via `MediaPlatform::detect_from_url` / `MediaPlatform::validate_url`: supports **31 named sites** (YouTube, X.com, Reddit, Instagram, TikTok, Facebook, Threads, Bluesky, Tumblr, Pinterest, Imgur, Vimeo, Dailymotion, Twitch, Kick, Rumble, Odysee, PeerTube, VK, Bilibili, Douyin, Xiaohongshu, Weibo, Kuaishou, Loom, TED, Internet Archive, SoundCloud, Mixcloud, Bandcamp, Streamable) + **HLS/DASH** streams + **any public `https://` video webpage** (`WebPage`, SSRF-safe blocking private/loopback/link-local hosts).
   - Validate asset name (`4..=128` chars, unified `title == disk file_stem`) via `validate_asset_name` and check global uniqueness via `store::assert_unique_asset_name`.
   - Enforce the strict **3-hour (`10800s`) ceiling** via `validate_duration` on both remote probe and local probe.
3. **Advanced Download Controls (`DownloadExtraOptions`):**
   - Supports `--section` (`--download-sections`), SponsorBlock (`remove` / `mark`), `--rate` (`--limit-rate`), `--proxy`, playlist item ranges (`--items` / `CollectionItems`), per-call cookies overrides, and URL deduplication (`find_asset_by_source_url`).
4. **Output Directory Structure:**
   - Save video files (`.mp4`, `.mkv`, `.webm`, `.mov`, `.gif`) into `exports/<vault>/video/<stem>.<ext>`.
   - Save audio files (`.mp3`, `.m4a`, `.aac`, `.flac`, `.wav`, `.ogg`, `.opus`) into `exports/<vault>/audio/<stem>.<ext>`.
   - Archive locally uploaded source videos into `uploads/`.
   - Block duplicate `.mp3` extraction from the same video via `store::assert_audio_not_extracted_yet`.
5. **FFmpeg Compatibility & Exports:**
   - Dynamically select the available H.264 encoder (`libx264`, `libopenh264`, `h264_mf`, or `mpeg4`) and use `libmp3lame` for `.mp3` extraction.
   - Ensure crop dimensions are even numbers (`width % 2 == 0`, `height % 2 == 0`) for `yuv420p` compatibility.
   - Video-to-GIF (`export_gif`) uses two-pass FFmpeg palette optimization (`palettegen` + `paletteuse` with configurable FPS, width, and time range).
6. **E2E Verification:**
   - Run `desktop/tests/e2e_platforms_test.rs` (via `run-e2e-real.bat`) and `desktop/tests/cli_test.rs` to verify offline FFmpeg/GIF/export pipelines and live downloads.
