# Media Tools (`yt-dlp`, FFmpeg, and Platform Cookies)

DoClip delegates remote video downloading to **`yt-dlp`** (or `youtube-dl`) and local video/audio processing to **`ffmpeg`** / **`ffprobe`**.

## Tool Discovery

`shared/media.rs::discover_tools_with_cookies` searches in priority order:
1. Custom paths saved in SQLite `app_prefs` (`yt_dlp_path`, `ffmpeg_path`, `ffprobe_path`)
2. System `PATH`
3. Managed directory `%LOCALAPPDATA%\DoClip\bin` (populated by the one-click *"Install yt-dlp"* button in Settings)
4. Standard Windows locations (`Stuarty-FFmpeg`, WinGet Links, Python `Scripts`)
5. On macOS, the Homebrew folders (`/opt/homebrew/bin`, `/usr/local/bin`)

## Two-Stage Downloads

1. **Stage 1 (Probe):** Runs `yt-dlp --dump-json --no-playlist --no-warnings <url>`, validates the 2-hour ceiling, and downloads the preview thumbnail.
2. **Stage 2 (Download):** Runs `yt-dlp` with `--progress-template download:DOCLIP_PCT:%(progress._percent_str)s`, streaming live 0..100% progress into the UI and writing `.mp4` into `exports/<vault>/video/` or `.mp3` into `exports/<vault>/audio/`.

Both stages retry an `HTTP 403 Forbidden` failure automatically, up to 5 attempts in total with a linear 1–4 s backoff; partial files from a failed attempt are removed first. Any other error fails immediately. The Android engine (`LocalYtDlpEngine.java`) follows the same policy.

## Reddit Without Cookies & Optional Account Cookies

Public Reddit posts (`reddit.com/r/.../comments/...`, `old.`, `new.`, `redd.it/<id>`, `v.redd.it/<id>`, and `/r/<sub>/s/<code>` share links) download without cookies or sign-in:

- DoClip reads Reddit's public `embed.reddit.com` page (HTTPS only, 4 MB ceiling, browser User-Agent) to resolve the `v.redd.it/<id>` video stream (`HLSPlaylist.m3u8`, including audio) and asks `www.reddit.com/oembed` for the post title.
- Crossposts and posts linking to another supported platform (YouTube, X.com, Instagram, TikTok) are forwarded to that platform while preserving the user's original Reddit link in `source_url`.
- The Android engine (`LocalYtDlpEngine.java`) mirrors the same embed and oEmbed flow on device.

Cookies are **never required for public links** and are always tried **as a last resort**, only if an anonymous request fails because a private or restricted post/community requires an account.

DoClip supports two optional `yt-dlp` authentication modes in **Settings** (and revealed on the Download screen only if a specific link fails for authentication):

1. **Netscape `cookies.txt` file (`--cookies <file>` — recommended on Windows):**
   - Export cookies from your browser using a standard extension (e.g., *Get cookies.txt LOCALLY*).
   - Select the file via **Select cookies.txt** in Desktop/Settings, enter its path in Web Settings, or drop it at `shared/cookies.txt` / `%LOCALAPPDATA%\DoClip\cookies.txt` for automatic detection.
2. **Browser cookies (`--cookies-from-browser <browser>`):**
   - Supported browsers: `firefox`, `chrome`, `edge`, `brave`.
   - Note: On Windows, Chrome/Edge lock their live SQLite cookie database with DPAPI while open; Firefox or an exported `cookies.txt` file works reliably at all times.

## Automatic Managed `yt-dlp` Refresh

If a download fails for a site/extractor reason (not login, length, removed/private post, geo-block, or offline network) and DoClip is using its own managed binary under `%LOCALAPPDATA%\DoClip\bin`, DoClip checks GitHub's `SHA2-256SUMS` at most once per day, updates the managed binary with SHA-256 verification if a newer build is published, and retries once. A user-installed `yt-dlp` on `PATH` or custom path is never modified.

## Video Editing, Audio Extraction & 60s Split

- **Edit Video:** Applies optional `-ss`/`-to` trim and FFmpeg `crop=w:h:x:y` (with even H.264-compatible dimensions derived from the visual mouse-drag crop box).
- **MP4 → MP3 Extraction:** Runs `ffmpeg -vn -c:a libmp3lame -q:a 2` into `exports/<vault>/audio/<stem>_audio.mp3`, blocking duplicate extractions.
- **60 Seconds Split:** Splits videos `> 60s` and `<= 7200s` (up to 120 parts) into sequential 60-second `.mp4` parts (`<base>_parte01.mp4`, `<base>_parte02.mp4`, ...; three digits when there are 100 or more).
- **Part selection:** Desktop and Web let the user uncheck parts (`Split60Request.parts`, web `parts` field); names keep their position in the full plan. MCP and requests without `parts` generate everything.
- **Timeline filmstrip:** 16 frames per video (`FILMSTRIP_FRAMES`), each extracted with input seeking (`-ss` before `-i`), cached under `thumbnails/filmstrip/` by path, size and modification time. Web serves them from `/filmstrip/{id}/{index}`.
- **Encoder Selection:** Automatically probes `ffmpeg -encoders` and selects `libx264`, `libopenh264`, `h264_mf`, or `mpeg4`.

## Mobile Standalone On-Device Runtime (Android ARM64)

On Android (`mobile/`), DoClip bundles ARM64 CPython 3.12, QuickJS, FFmpeg/FFprobe, and the official `yt-dlp` zipapp directly inside the APK so downloads work standalone with zero PC configuration (plus OTA `yt-dlp` updates from Settings). See [`docs/mobile-ytdlp-architecture.md`](./mobile-ytdlp-architecture.md) for the complete architecture, SELinux W^X design, and APK packaging workflow.
