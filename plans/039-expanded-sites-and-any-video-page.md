# 039 — Expanded multi-site support (31 named sites) and any video webpage

- Priority: P1 (requested in `TODO.md` after Downbit reference study, for v0.19.0). Effort: M. Risk: LOW.
- Planned at: commit `f227ba4`, 2026-12-29.
- Depends on: 038 (formats, streaming, and subtitles).
- Surfaces: `shared/domain.rs`, `shared/media.rs`, `shared/i18n.rs`, `desktop/`, `web/`, `mobile/`.

## Why

DoClip currently restricts remote downloads to 5 hardcoded social platforms (`YouTube`, `X.com`, `Reddit`, `Instagram`, `TikTok`) plus raw `HLS/DASH` manifests (`.m3u8`/`.mpd`/`.m3u`), even though its underlying `yt-dlp` runtime on Desktop, Web, and Android already ships native extractors for dozens of major video, social, live/VOD, and audio sites as well as a generic HTML5/embedded-player extractor.

Users want parity with Downbit's broad site coverage:
- **Social & posts:** Facebook, Threads, Bluesky, Tumblr, Pinterest, Imgur
- **Video, live & VOD:** Vimeo, Dailymotion, Twitch, Kick, Rumble, Odysee, PeerTube, VK, Bilibili, Douyin, Xiaohongshu, Weibo, Kuaishou, Loom, TED, Internet Archive, Streamable
- **Audio:** SoundCloud, Mixcloud, Bandcamp
- **Any page that plays video:** any public `https://` web page with an embedded or HTML5/HLS/DASH video stream, protected against SSRF (blocking loopback, private networks, link-local, metadata endpoints, credentials in URLs, and non-public hosts).

## Behaviour

### 1. Shared domain (`shared/domain.rs`)
- Expand `MediaPlatform` with all 26 newly named platforms plus `WebPage`:
  - Existing: `YouTube`, `X`, `Reddit`, `Instagram`, `TikTok`, `DirectStream`, `Local`, `Edited`, `Split60`
  - New named sites: `Facebook`, `Threads`, `Bluesky`, `Tumblr`, `Pinterest`, `Imgur`, `Vimeo`, `Dailymotion`, `Twitch`, `Kick`, `Rumble`, `Odysee`, `PeerTube`, `Vk`, `Bilibili`, `Douyin`, `Xiaohongshu`, `Weibo`, `Kuaishou`, `Loom`, `Ted`, `InternetArchive`, `Streamable`, `SoundCloud`, `Mixcloud`, `Bandcamp`
  - New generic fallback: `WebPage` (slug `"web"`, display name `"Web Page"`)
- Add structured site metadata:
  - `MediaPlatform::is_remote(self) -> bool`: true for every downloadable platform (all 31 named sites + `DirectStream` + `WebPage`), false for `Local`/`Edited`/`Split60`.
  - `MediaPlatform::supported_sites() -> &'static [Self]`: all 31 named sites in display order.
  - `MediaPlatform::download_platforms() -> &'static [Self]`: continues returning the 5 core featured platforms (preserving UI brevity where short lists are shown) while callers checking "is this clip downloaded from the web?" use `is_remote()`.
  - `SiteCategory` enum (`Social`, `Video`, `Audio`, `Stream`) and `MediaPlatform::site_category(self)` for clean CLI (`doclip sites`) and docs grouping.
- Shared SSRF-safe public URL helper `is_public_https_url(lower: &str) -> bool`:
  - Reused by both `DirectStream` (manifest suffix `.m3u8`/`.mpd`/`.m3u`) and `WebPage` (any public `https://` page with a non-private, non-loopback, non-link-local, dot-containing host and no `user@host` credentials).
  - For PeerTube (federated), match known PeerTube domains (`peertube.tv`, `*.peertube.*`, `framatube.org`, `tilvids.com`, `spectra.video`, `diode.zone`) AND path patterns (`/videos/watch/...`, `/w/...` on public `https://` hosts), while any other federated instance falls back seamlessly to `WebPage`.
- Update `MediaPlatform::detect_from_url(raw_url)`:
  1. Match all 31 named platforms (exact + subdomain hosts, including shortlinks like `fb.watch`, `b23.tv`, `xhslink.com`, `pin.it`, `dai.ly`, `bsky.app`, `redd.it`, `instagr.am`, `vm.tiktok.com`, `vt.tiktok.com`, `on.soundcloud.com`, `v.douyin.com`, `v.kuaishou.com`).
  2. Match `DirectStream` (`.m3u8`, `.mpd`, `.m3u`).
  3. Fall back to `WebPage` for any valid public `https://` URL.
- Update `FromStr for MediaPlatform` to accept canonical slugs and common aliases (`fb`, `facebook`, `bsky`, `bluesky`, `sc`, `soundcloud`, `archive`, `internet_archive`, `xhs`, `xiaohongshu`, `web`, `webpage`, `any`, etc.).

### 2. Media pipeline (`shared/media.rs`)
- Allow `list_collection` to accept any remote URL (`MediaPlatform::detect_from_url(url)`) instead of only `YouTube`, so SoundCloud sets/artists, Bandcamp albums, Bilibili series, Vimeo showcases, and YouTube playlists/channels all list cleanly through `yt-dlp --flat-playlist -J`.
- Ensure audio-only sites (SoundCloud, Mixcloud, Bandcamp) work smoothly when probed or downloaded with audio formats (`mp3`, `m4a`, `flac`, `opus`, `wav`, `ogg`, `aac`) even when video width/height are `0`.
- Enforce the existing 2-hour duration ceiling (`7200s`), live-stream rejection (`--match-filter !is_live`), and SSRF validation consistently across all 33 remote platform variants.

### 3. Tri-target parity & MCP (`desktop/`, `web/`, `mobile/`)
- **Desktop (`desktop/`):**
  - Update `desktop/src/ui/download.rs` and `desktop/src/ui/history.rs` to use `MediaPlatform::is_remote()` so clips from all 31+ sites and generic web pages appear in Recent Downloads and History.
  - Keep the Download screen clean: show the recognized site in the green badge (e.g., `Vimeo`, `SoundCloud`, `Twitch`, `Web Page`) and display a concise summary line (`YouTube, X.com, Reddit, Instagram, TikTok + 26 sites & any video page`).
  - Update `desktop/src/services/mcp.rs` (`probe_media_url`, `download_media`) so `platform` accepts all new site slugs and `"web"`, and becomes **optional** (auto-detected from `url` when omitted).
- **Web (`web/`):**
  - Mirror all 31 named sites + `stream` + `web` (with identical SSRF host checks) in `web/resources/js/library.ts`.
  - Update `web/src/http/handlers/api.rs` (`platform_of`) and `web/src/http/handlers/pages.rs` (`download_page`) to use `MediaPlatform::is_remote()`.
  - Update `web/resources/js/Pages/Download.tsx` (`RecognisedSite`) so the green tag displays the exact recognized site while keeping the muted helper text concise (not a 33-item wall of text).
- **Mobile (`mobile/`):**
  - Update `mobile/src/mobile.rs` recent downloads filter to use `MediaPlatform::is_remote()` so clips from all new sites appear in Android's Download recents and display their recognized site name via `MediaPlatform::detect_from_url`.
- **i18n (`shared/i18n.rs`, `web/resources/js/i18n.ts`):**
  - Update the Download helper strings in `en`, `pt`, and `es` to reflect `+ 26 sites and any video page`.

## Tests

- `shared/domain.rs`: unit tests verifying URL detection, validation, and `FromStr` round-trip for ALL 26 new named platforms (including shortlinks), PeerTube instances, generic public `https://` video pages (`WebPage`), and SSRF rejections (`http://`, `localhost`, `127.0.0.1`, `10.0.0.1`, `192.168.1.1`, `169.254.169.254`, `[::1]`, `user:pass@host`, `file://`).
- `web/tests/library.test.ts`: TypeScript tests mirroring Rust detection for all new sites, generic `https://` video pages, and SSRF rejections.
- `desktop/`, `web/`, `mobile/`: full existing test suites + MCP auto-detect platform tests.

## Done when

`cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, and `cargo test --locked -j 1` pass in `web/`, `desktop/`, and `mobile/`, plus `bun run typecheck`, `bun run test`, and `bun run build` in `web/`.
