# 043 — Browser bookmarklet and authenticated stream-capture companion

- Priority: P3 (research & pragmatic alternative to Downbit's embedded browser). Effort: M. Risk: MED.
- Planned at: commit `f227ba4`, 2026-12-29.
- Depends on: 039 (expanded sites & `WebPage`), 041 (`doclip` CLI).
- Surfaces: `web/`, `desktop/`, `docs/`.

## Why

Downbit ships an embedded browser (WKWebView / WebView2) that sniffs XHR/HLS/DASH media requests for pages whose video URL is hidden behind JavaScript players or login walls.

### Technical feasibility analysis for DoClip
1. **What already works today (after Plan 039):**
   - `yt-dlp`'s generic extractor + 31 named extractors handle almost all public pages that play HTML5, HLS, DASH, or embedded Vimeo/YouTube/Wistia/PeerTube players directly from the page URL (`MediaPlatform::WebPage`).
   - DoClip already supports `--cookies-from-browser` (Chrome, Edge, Firefox, Brave) and Netscape `cookies.txt` files for authenticated/private pages.
2. **Why a full in-process embedded browser is NOT ideal inside GPUI right now:**
   - `gpui-kit` renders natively via GPU shaders and does not provide a cross-platform embedded WebView surface; embedding WebView2 on Windows, WKWebView on macOS, and WebKitGTK on Linux would introduce three platform-specific native FFI stacks, heavy binary/runtime fragility, and security/ad-block maintenance burden.
   - The Web target (`web/`) runs inside the user's browser and cannot sniff cross-origin iframe traffic due to browser Same-Origin Policy.
3. **Pragmatic, high-value alternative that fits DoClip cleanly:**
   - **One-click Browser Bookmarklet (`javascript:...`)** generated in Settings (Web & Desktop): when clicked on any page in Chrome/Firefox/Edge/Safari, sends the current page URL (and any detected `<video src>` / `<source src>` media URLs in the DOM) to `http://127.0.0.1:<port>/download?url=...` (Web) or a registered `doclip://download?url=...` custom URI scheme (Desktop)!
   - **Optional Desktop URI scheme (`doclip://`)** installer in Settings (Windows registry `HKCU\Software\Classes\doclip`, macOS `Info.plist`, Linux `.desktop`) that hands a link directly to DoClip Desktop or `doclip open <url>`.
   - **Optional Chrome/Firefox Manifest V3 Companion Extension** (separate folder `extension/`) using `chrome.webRequest` to detect `.m3u8` / `.mpd` / `.mp4` streams played in the user's real browser (already signed in, with their own ad-blocker!) and send them to DoClip with one click.

## Planned Steps (when scheduled)

1. Add a generated Bookmarklet snippet + copy instructions in Web Settings (`web/resources/js/Pages/Settings.tsx`) pointing to `/download?url=<encoded>`.
2. Add `doclip open <url>` CLI subcommand and optional `doclip://` protocol handler registration for Desktop.
3. Prototype a lightweight MV3 browser extension (`extension/`) that detects `.m3u8`/`.mpd`/video URLs on the active tab and opens DoClip's Download screen pre-filled with that URL.

## Done when

- Bookmarklet opens DoClip Web `/download?url=...` cleanly with session guard intact.
- Extension manifest passes static validation and never exfiltrates cookies or tokens outside localhost.
