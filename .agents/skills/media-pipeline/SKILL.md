---
name: media-pipeline
description: Operational guide for yt-dlp/youtube-dl downloads, Reddit/platform cookies auth, FFmpeg/FFprobe trim and visual crop, MP4-to-MP3 extraction, 10-minute ceiling, and 60-second Reels splitting.
---

# Skill: Media Pipeline (`yt-dlp` & FFmpeg)

1. **Tool Discovery (`shared/media.rs`):**
   - Resolve `yt-dlp`/`youtube-dl`, `ffmpeg`, and `ffprobe` via `discover_tools_with_cookies(...)` checking saved preferences, `PATH`, `%LOCALAPPDATA%\MemeVault\bin`, and standard Windows install paths.
   - Pass `--cookies <file>` when `cookies.txt` is configured (or found in `shared/cookies.txt` / `%LOCALAPPDATA%\MemeVault\cookies.txt`) or `--cookies-from-browser <browser>` when a browser is selected in Settings / Reddit Download.
2. **Enforce Domain Invariants Before Running External Processes:**
   - Validate platform URL via `MediaPlatform::validate_url`.
   - Validate asset name (`4..=128` chars, unified `title == disk file_stem`) via `validate_asset_name` and check global uniqueness via `store::assert_unique_asset_name`.
   - Enforce the strict **10-minute (`600s`) ceiling** via `validate_duration` on both remote probe and local probe.
3. **Output Directory Structure:**
   - Save `.mp4` videos into `exports/<vault>/video/<stem>.mp4`.
   - Save `.mp3` audio files into `exports/<vault>/audio/<stem>.mp3`.
   - Archive locally uploaded source videos into `uploads/`.
   - Block duplicate `.mp3` extraction from the same video via `store::assert_audio_not_extracted_yet`.
4. **FFmpeg Compatibility:**
   - Dynamically select the available H.264 encoder (`libx264`, `libopenh264`, `h264_mf`, or `mpeg4`) and use `libmp3lame` for `.mp3` extraction.
   - Ensure crop dimensions are even numbers (`width % 2 == 0`, `height % 2 == 0`) for `yuv420p` compatibility.
5. **E2E Verification:**
   - Run `desktop/tests/e2e_platforms_test.rs` (via `run-e2e-real.bat`) to verify offline FFmpeg processing and live downloads across YouTube, X.com, Reddit, Instagram, and TikTok.
