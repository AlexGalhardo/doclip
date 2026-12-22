# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.0] - 2026-12-22

### Added

- **In-app update on Windows:** clicking **Update to X.Y.Z** downloads the release with a 0–100% progress bar, checks its size and SHA-256 against the GitHub release, replaces the app (or runs the installer silently) and starts the new version with the same arguments. It applies from 0.16.0 on; older versions still need one manual download.

### Changed

- **Update notice:** the sidebar card is now a single pulsing orange button (still under `prefers-reduced-motion` on the web).
- **Sidebar:** wider on ultrawide screens, grows with the interface zoom and never scrolls, down to the 1024×600 minimum window.
- **Web server binds `127.0.0.1` by default** (`DOCLIP_HOST` or `--host` to change it).

### Security

- The web login page no longer sends the saved password (or username) to the browser. "Remember" keeps only the username in that browser.
- `/api/v1/*` and the media routes require a signed-in session and CSRF protection.
- 2FA can only be enabled with the current password, and an active secret cannot be overwritten.
- Creating an account and signing in with the default password work only from the computer running the server.

**Upgrading:** if the 0.15.0 web server ran on a network you do not trust with "remember me" on, change that password.

## [0.15.0] - 2026-12-22

### Added

- **Remember username & password on Login (Desktop, Web, Android):** Added an opt-in **"Remember username & password"** checkbox on the Login screen backed by authenticated local encryption (`AES-256-GCM` via `ring` with a per-installation random 256-bit key in `.doclip_local.key`, never plaintext). Unchecking clears saved credentials immediately.
- **100% Offline Two-Factor Authentication (2FA — Google Authenticator / TOTP RFC 6238):**
  - Added synchronized SQLite migration `2026_12_22_000007_add_user_totp.rs` (`user_totp`) across `desktop/`, `web/`, and `mobile/`.
  - Implemented standard RFC 6238 SHA-1 TOTP (6 digits, 30s period, ±1 step clock-skew tolerance), RFC 4648 Base32 secret generation, `otpauth://totp/DoClip:...` URI formatting, and **100% offline QR code rendering** (`qrcode`, zero network requests) across Desktop (GPU `RenderImage`), Web (inline SVG), and Android (`slint::Image`).
  - Added a dedicated **Two-Factor Authentication (2FA — 100% Offline)** card in Settings to scan the QR code or copy the manual Base32 setup key, verify a live 6-digit code to activate, or confirm password/code to disable.
  - Added a **Two-Factor Verification** step during Login when 2FA is active, with single-use backup code fallback so users are never locked out offline.
- **FigCraft v0.15 Harmony Design Round:** Added versioned design mockups and generator script in `design/screens-v0.15-harmony/` for `1366×768` desktop and `412×915` mobile layouts.

### Changed

- **Clean fresh-install Login inputs (removed `'alex'` prefill):** Removed the hardcoded `"alex"` default value from the Login username input across Desktop (`desktop/src/ui/login.rs`), Web (`web/resources/js/Pages/Login.tsx`), and Android (`mobile/ui/app.slint` / `mobile/src/mobile.rs`). Fresh installations now open with completely blank inputs unless the user explicitly enables **"Remember username & password"**.
- **1366×768 monitor UI harmony:**
  - Adjusted `DisplayProfile::initial_window_size` to account for Windows DWM titlebar/border chrome so the initial window sits cleanly centered inside `1366×728` work areas with zero taskbar clipping.
  - Tuned compact-tier proportions (`sidebar_w: 162px`, `library_rail_w: 184px`, `library_preview_w: 348px`, `home_preview_w: 378px`, `video_stage_h: 196px`) and studio 3-column breakpoints (`Workbench::fit` stacks only below `920px` content width) so **Edit Video** and **60 Seconds** keep all 3 columns (Library, Stage/Timeline, Export panel) visible above the fold on `1366×768`.
  - Fixed `CATEGORIES (12/20)` header clipping in the Library left rail, fixed preview header timestamp wrapping, aligned the Download `Destination Folder` dropdown trigger left to match `Category`, compacted Settings Accent Color cards into sleek horizontal pills, and scaled MCP typography harmoniously on compact screens.
- **Updated README & landing page showcase screenshots:** Refreshed all 5 showcase screenshots in `site/public/images/` (`doclip-library.png`, `doclip-home.png`, `doclip-download.png`, `doclip-editor.png`, `doclip-reels-mobile.png`) with crisp live `v0.15.0` UI captures and bumped all targets to `0.15.0` (Android `versionCode="9"`).

## [0.14.0] - 2026-12-22

### Added

- **Persistent mini player (Desktop, Web, Android):** audio keeps playing in a bottom bar and video in a floating bottom-right window while you use other screens.
- **Player controls:** draggable 0–100 volume (persisted), seek bar, and a real fullscreen mode on all targets.
- **Accent color setting:** green (default), blue, red, orange, black/white and purple for everything that used to be green.
- **Redesigned Edit Video, 60 Seconds and History:** library picker inside the screen, thumbnail timeline, selectable 60s parts, History entries grouped by day with Edit / Cut 60s actions.
- **Ultrawide layout (>= 2.3:1):** three-column Download screens, 25% wider sidebar and a 20% larger base font.
- **Automatic retry on HTTP 403:** up to 5 sequential `yt-dlp` attempts (desktop, web, MCP and Android).
- **Design history:** mockups and generator scripts in `design/screens-v0.15/`, plus FigCraft MCP rule, skill and workflow in `.agents/`.
- **Automatic error reports:** unexpected failures become sanitized, de-duplicated GitHub issues when a token is saved in Settings (or, in release builds, when `gh` is signed in as the owner); otherwise a **Report** button opens the pre-filled issue. See `docs/error-reporting.md`.
- **MCP Server full feature parity (25 tools + 4 live resources):** Expanded `desktop/src/services/mcp.rs` from 11 tools / 2 resources to **25 autonomous JSON-RPC 2.0 tools** and **4 live resources** covering every `v0.12.0` and `v0.13.0` capability:
  - **Playlists & Covers:** `rename_vault`, `move_all_assets_between_vaults`, `delete_vault` (with optional `transfer_to_vault_id` and safe `remove_disk_files: false` default), `set_playlist_cover`, and `clear_playlist_cover`.
  - **Categories:** `rename_category`, `move_all_assets_between_categories`, and `delete_category` (with optional `transfer_to_category_id`).
  - **Local Uploads, Compression & Probing:** `upload_local_media` (auto-compressed into a chosen playlist or lazily into `exports/outros/`), `compress_media` (batch FFmpeg compression skipping already-compressed `✓` assets), `probe_media_url` (pre-download inspection + 10-min check), `delete_asset` (explicit `confirm: true` guard), and enhanced `list_assets` with optional `compressed` filter and filename/category search.
  - **Settings & System:** `get_settings` and `update_settings` (`lang`, `theme`, `zoom_pct`, `auto_upgrade`, `auto_logout_mins`), exposing auto-detected monitor `display_profile` and installed tool paths (`yt-dlp`, `ffmpeg`, `ffprobe`).
  - **New Live Resources:** `doclip://settings` (preferences + detected monitor profile + tools) and `doclip://stats` (library counts, compression coverage, duration, and disk usage).

### Changed

- **Duration ceiling raised from 10 minutes to 2 hours** for downloads, imports, edits and 60s splits; web upload limit raised to 8 GB.
- **Window title** is now `DoClip <version>` and the desktop/web window has a 1024×600 minimum.
- **Wider preview** in Library and Home.
- **Removed** the fixed skip buttons (±5s on video, ±10s on audio).
- **MCP UI, docs & site:** Updated `desktop/src/ui/mcp.rs`, `docs/mcp-server.md`, and `site/src/pages/index.astro` to reflect all 25 MCP tools and 4 live resources, and bumped all targets to `0.14.0` (Android `versionCode="8"`).

### Fixed

- **Editing and 60s splitting** refuse audio files and a trim end past the video (MCP used to accept it).
- **Web theme:** `dark:` styles follow the app theme instead of the operating system, fixing the unreadable Library with a dark app on a light Windows; two missing translations added.
- **Web server** answers on `http://127.0.0.1:8080`, the address it prints (it returned 400).
- **File in use:** deleting or renaming media right after playback retries instead of leaving the file behind.
- **60s split failures** remove the parts already written.
- **Auto-logout** no longer fires while media is playing.
- **Desktop playback:** video no longer drifts from audio on long files; several stale-state bugs after switching screens fixed.
- **Android:** a download with an existing name is refused instead of overwriting it.
- **Android crash on first launch (signup screen):** the Java side never called `System.loadLibrary("app")`, so the update check's native callback threw `UnsatisfiedLinkError` and killed the app. Related native callbacks (back key, shared links, media jobs) now work.
- **Web background downloads** run with the application context, so the asset can be saved.
- **Trim validation** no longer rejects the default end time when `MM:SS` rounds up.

## [0.13.0] - 2026-12-21

### Fixed

- **desktop audio (`waveOutOpen code 2`):** Playing a `.mp3` no longer fails with *"Failed to open Windows audio output device (waveOutOpen code 2)"*. `desktop/src/services/audio_player.rs` now negotiates the output device across `WAVE_MAPPER` and every enumerated `waveOut` device (`44.1 kHz` / `48 kHz`, stereo / mono) and gracefully falls back to a silent real-time clock plus a non-fatal warning toast when Windows exposes zero active audio endpoints, instead of aborting playback.
- **desktop upload crash:** Clicking **Upload Video/Audio** no longer closes the app. All native file pickers (`Upload Video/Audio`, `Import Cover`, `Cookies`, `Edit Video`, `60s Split`) now run on dedicated OS threads (avoiding the Win32 COM / GPUI main-thread conflict) while import and FFmpeg compression run in the background executor.
- **site download links & release publishing:** Fixed 404 errors on the 4 OS download buttons (`Windows .exe`, `macOS .dmg`, `Linux .deb`, `Android .apk`) in `site/src/pages/index.astro` by pointing to `v0.13.0` with automatic client-side GitHub Releases asset resolution (preferring `v0.13.0` and falling back to the newest published asset per OS so buttons never 404). Hardened `.github/workflows/release.yml` so the `publish` job uploads all succeeded OS artifacts even if a single runner (e.g., macOS) experiences capacity timeouts.

### Changed

- **library preview always on:** The Library **Video / Audio Preview** panel is now permanently active by default across Desktop, Web, and Mobile (no more `Preview: ON/OFF` toggle or `Hide` button) and the bottom **Now Playing** footer card was removed so the tracklist uses the full height.
- **20% slimmer sidebar & cleaner user card:** The expanded sidebar is ~20% narrower (`168px`–`240px` depending on the monitor tier, down from `236px`–`256px`) on Desktop and Web, and the Mobile drawer shrank from `310px` to `250px`. The sidebar signed-in user card now shows only the user icon + username on the left and the Logout button on the right (removed the extra `"User"` label and `"@"` prefix across Desktop, Web, and Mobile).
- **clean fresh installs (no pre-created personal `exports/` folders):** Stopped tracking personal subfolders under `exports/` in Git (keeping only `exports/.gitkeep`) and emptied `DEFAULT_VAULTS` / `DEFAULT_CATEGORIES` so brand-new release installations start with an empty `exports/` directory without personal pre-seeded folders; existing local databases/folders remain untouched and uploads without a playlist lazily create `exports/outros/` on demand.
- **subtle corner radii:** Cards, panels, inputs, modals, and buttons now use lightly rounded corners (`4px` controls / `6px` cards) across Desktop (`Theme.radius`, `rounded_sm` / `rounded_md`), Web (Tailwind `@theme` radius tokens), and Mobile (`app.slint`).
- **redesigned Library & streamlined Auth screens:** Rebuilt the Desktop Library layout (playlist rail, streamlined hero, dense tracklist, always-on preview panel) for `1366×768` and the other top monitor sizes, removed the Library/Home topbar subtitle so all 5 action buttons fit cleanly without clipping, made Library category rows full-width (`100%` row width with counts), and fixed playlist/category/format filtering so switching playlists resets stale category filters and immediately syncs the Preview panel. Narrowed the Login / Create Account / Recover Account form container across Desktop (`292 px`), Web (`300 px`), and Mobile, displaying only the app logo + screen title (`Login`, `Create Account`, `Recover Account`), a single primary button, and clean text links for the other 2 modes.
- **release:** Bump Desktop, Web, and Mobile crate versions to `0.13.0` and Android `versionCode` to `7`.

### Added

- **automatic monitor detection (adaptive UI):** New `DisplayTier` / `DisplayProfile` in `shared/domain.rs` (`Compact`, `Standard`, `FullHd`, `Qhd`, `UltraWide4k`) with the **top 10 worldwide PC resolutions** (`1920×1080`, `1536×864`, `1366×768`, `2560×1440`, `1280×720`, `1440×900`, `1600×900`, `2560×1600`, `3840×2160`, `3440×1440`). Desktop (`desktop/src/services/display.rs`, Win32 monitor work-area + live viewport observer in the background) and Web (`useDisplayProfile` in `web/resources/js/display.ts`) automatically scale base font, sidebar width, panel widths, stage heights, and page padding for the user's monitor. Shows the detected profile in **Settings → Auto Display Profile** (en / pt / es).
- **design (`design/monitors/`):** FigCraft sources and PNG renders of all 9 screens (`Login`, `Home`, `Library`, `Download`, `Edit Video`, `60 Seconds`, `History`, `MCP`, `Settings`) for each of the 10 monitor resolutions, plus a refreshed `1366×768` Library in Light and Dark (`design/library/`) and `design/README.md` documenting the research and tokens.
## [0.12.0] - 2026-12-21

### Added

- **library (Spotify-style `Biblioteca`) with Live `.mp4` Video Preview:** Added a new **Library / Biblioteca** sidebar destination across Desktop (`desktop/src/ui/library.rs`), Web (`/biblioteca` in `web/resources/js/Pages/Library.tsx`), and Mobile (`active-tab == 10` in `mobile/ui/app.slint` & `mobile/src/mobile.rs`), mapping existing `exports/.../` folders directly into Spotify-style **Playlists** for `.mp4` videos and `.mp3` audios with cover tiles, playlist hero banner, format pills (`All` / `Videos .mp4` / `Audios .mp3`), category filter pills, tracklist table, a dedicated live **Video Preview (`.mp4`)** panel (so `.mp4` videos always render visually with synced audio instead of audio-only mode), `.mp3` playback controls, and sticky bottom Now Playing bar.
- **playlist covers & image validation:** Added synchronized SQLite migration `2026_12_21_000004_add_vault_cover_image.rs` (`vaults.cover_image_path`) across Desktop, Web, and Mobile with shared zero-dependency validation (`PNG/JPEG/WebP` magic-byte sniffing, `256×256`–`4096×4096 px`, ideal `512×512`/`1024×1024` `1:1`, max `5 MB`, ratio `≤ 1.5:1`), cover import/remove actions in Library Hero & Manage Modal, and cover persistence across folder renames.
- **local video/audio upload & smart compression (`Comprimir Vídeos`):** Added local upload support for popular video (`.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, `.flv`, `.wmv`) and audio (`.mp3`, `.wav`, `.m4a`, `.ogg`, `.flac`, `.aac`, `.opus`) extensions into any pre-created playlist OR without a playlist (automatically saving into `exports/outros/`). Added synchronized SQLite migration `2026_12_21_000005_add_asset_compressed.rs` (`assets.compressed`), automatic FFmpeg compression on downloads and uploads, a **Compress Videos / Comprimir Vídeos** batch button, and a green `✓` compressed check badge on every `.mp4` and `.mp3` that is already optimized so it is skipped automatically.
- **open-source GitHub Releases (`latest`) auto-upgrade alert:** Enabled automatic GitHub `/releases/latest` SemVer checks at session start and every 1 hour across Desktop, Web (`/api/v1/updates/check`), and Mobile (`DoClipActivity.java`) when Auto-Upgrade is active, surfacing a vibrant orange sidebar alert card with an **Update / Atualizar** CTA button.
- **settings auto-logout dropdown (default 30 min):** Added an **Auto-logout** inactivity selector in Settings across Desktop, Web, and Mobile with options **Never / Nunca**, **5 minutes**, **15 minutes**, **30 minutes (default selected)**, and **1 hour**, persisted in SQLite `app_prefs` and actively signing out idle sessions across all 3 targets.
- **open-source first-time setup, account creation, strong password checklist & 5 backup recovery codes:** Added synchronized SQLite migration `2026_12_21_000006_create_user_backup_codes.rs` (`user_backup_codes`) across Desktop, Web, and Mobile. Fresh setups now open an **Initial Account Setup / Create Account** flow enforcing live lowercase usernames (`4–16` chars), a live 5-rule strong password checklist (`>= 8` chars, `1` uppercase, `1` lowercase, `1` digit, `1` special character), and issuing **5 cryptographically random one-time backup recovery codes** (`XXXX-XXXX`, PBKDF2-HMAC-SHA256 hashed at rest) with one-click Copy All, backup-code password reset, and seamless **Create Account <-> Sign In** navigation buttons.
- **manage playlists & categories modal:** Added a unified **Manage Playlists & Categories** modal across Desktop (`ActiveModal::ManageLibrary`), Web (`ManageLibraryModal.tsx`), and Mobile (`modal-kind == "manage-library"`) to import playlist covers, rename playlists (`exports/` folders), rename categories (`UPPERCASE`), bulk-move all items between playlists or categories, and transfer all items to another playlist/category before deleting (respecting the session delete guard).
- **shared store & REST API:** Added `update_category`, `move_all_assets_between_vaults`, `move_all_assets_between_categories`, `delete_vault_with_transfer`, `delete_category`, `set_vault_cover_from_bytes`, `set_vault_cover_from_file`, and `clear_vault_cover` in `shared/store.rs`, exposed via `DesktopBackend`, `MobileBackend`, and Web REST endpoints (`POST/DELETE /api/v1/vaults/{id}/cover`, `GET /vault-cover/{id}`, `GET /api/v1/updates/check`, `POST /api/v1/vaults/{id}/move-all`, `PUT /api/v1/categories/{id}`, `POST /api/v1/categories/{id}/move-all`, `DELETE /api/v1/categories/{id}`, and `DELETE /api/v1/vaults/{id}?target_vault_id=...`).
- **design (`design/`):** Reorganized FigCraft design assets into structured subfolders (`design/desktop/`, `design/mobile/`, and `design/library/`), created new Light and Dark Spotify-style Library & Manage Modal screens with `figcraft-cli` (featuring live `.mp4` Video Preview and `512×512` cover artwork), and tracked `design/` in Git.

### Changed

- **store:** Preserved Level-2 subfolder parent prefixes (e.g., `exports/games/gta6/`) when renaming nested Vault folders in `shared/store.rs::update_vault` and added duplicate folder name validation.
- **site:** Point direct hero OS installer buttons to `v0.12.0` release artifacts (`.exe`, `.dmg`, `.deb`, `.apk`).
- **release:** Bump Desktop, Web, and Mobile crate versions to `0.12.0` and Android `versionCode` to `6`.

## [0.11.0] - 2026-12-18

### Changed

- **home:** Replace horizontal wrapping filter strips and remove the redundant horizontal folder tabs strip (`All Folders (...)` / per-folder pill buttons) on the Home (`Vault`) screen across Desktop, Web, and Mobile, keeping asset counts and disk usage cleanly inside the vertical Folder dropdown (`Popover` + `dropdown_caret` on Desktop, native `<select>` on Web, and vertical dropdown lists on Mobile) for **Folder**, **Category**, and **Format** filters, matching the 5 platform Download screens.
- **site:** Point direct hero OS installer buttons to the `v0.11.0` release artifacts (`.exe`, `.dmg`, `.deb`, `.apk`).
- **release:** Bump Desktop, Web, and Mobile crate versions to `0.11.0` and Android `versionCode` to `5`.

### Fixed

- **mobile:** Fix `$PSScriptRoot` default-parameter resolution in `mobile/scripts/bundle-ytdlp-apk.ps1` on Windows PowerShell 5.1 so `mobile/build-apk.bat` embeds the standalone `yt-dlp` + CPython + QuickJS + FFmpeg runtime into the APK automatically without extra arguments.

## [0.10.0] - 2026-12-18

### Added

- **edit:** Make the `Trim Range` bar directly interactive across Desktop, Web, and Mobile with draggable Start/End handles, a draggable center trim window, a live red playhead, one-click `Preview Trim`, and real-time playback looping inside `[start, end]` without needing manual `MM:SS` typing.
- **edit:** Allow moving an existing visual crop box (drawn freehand or applied via `9:16`, `1:1`, or `16:9` presets) anywhere across the video frame while preserving its exact `width x height` dimensions clamped inside the video bounds across Desktop, Web, and Mobile.
- **history:** Persist the original download URL (`source_url`), `asset_id`, and `file_path` in `activity_history` via synchronized SQLite migration `2026_12_18_000003_add_history_source_and_asset.rs`, adding a **Copy Link** action for downloads plus live **Play** and **View in Folder** (and OS Explorer reveal on Desktop) buttons shown only when the asset still exists on disk across Desktop, Web, and Mobile.
- **mobile:** Embed a standalone on-device `yt-dlp` + CPython 3.12 ARM64 + QuickJS + FFmpeg/FFprobe engine inside the Android APK (`LocalYtDlpEngine.java`, `extractNativeLibs="true"`, `mobile/scripts/bundle-ytdlp-apk.ps1`) with zero-config default downloads, one-tap OTA `yt-dlp` updates in Settings, optional PC LAN override, and full English documentation in `docs/mobile-ytdlp-architecture.md`.

### Changed

- **download:** Reorder all 5 platform download screens (YouTube, X.com, Reddit, Instagram, TikTok) across Desktop, Web, and Mobile so file-saving fields (clean `File Name` label with rules tooltip, format, web-style vertical dropdowns for Destination Folder and Category, and resolved destination path) appear directly below the link input, with the video preview placed last at the bottom.
- **mcp:** Scale all typography on the Desktop MCP screen by +50% at 100% normal zoom (`1.125rem` body, `1.3125rem` subheadings, `1.5rem` headings, `1.6875rem` page title) and stack JSON configuration cards vertically for effortless readability.
- **workflow:** Codify the sequential release-per-PR rule in `AGENTS.md`, `.agents/rules/code-style-and-git.md`, and `.agents/workflows/rust-session.md` so every new PR targeting `main` represents the next sequential SemVer release.
- **site:** Point direct hero OS installer buttons to the `v0.10.0` release artifacts (`.exe`, `.dmg`, `.deb`, `.apk`).
- **release:** Bump Desktop, Web, and Mobile crate versions to `0.10.0` and Android `versionCode` to `4`.

## [0.9.0] - 2026-12-17

### Added

- **ui:** Display `Build 0.9.0` below the Light/Dark theme toggle on the Login screen and below the signed-in user card in the sidebar/drawer across Desktop, Web, and Mobile.

### Changed

- **theme:** Soften the Light Theme across Desktop, Web, and Mobile with airy gray surfaces (`#f8f9fb`/`#ffffff`), subtle gray borders (`#e2e6ec`/`#d5dbe3`), and balanced slate typography (`#1e293b`/`#64748b`) instead of heavy pure-black outlines.
- **deps:** Upgrade `laravel-rust` from `0.3.0` to `0.4.0` across Desktop, Web, and Mobile.
- **site:** Point direct hero OS installer buttons to the `v0.9.0` release artifacts (`.exe`, `.dmg`, `.deb`, `.apk`).
- **release:** Bump Desktop, Web, and Mobile crate versions to `0.9.0` and Android `versionCode` to `3`.

### Fixed

- **preview:** Stop active video/audio streams and reset the video preview context whenever switching screens via the sidebar/drawer across Desktop, Web, and Mobile so clips never bleed across pages.
- **mobile:** Fix Android Galaxy S20 FE non-fullscreen safe-area inset measurement in `DoClipActivity`, replace non-CP1252 UTF-8 glyphs with ASCII Unicode escapes for Windows `javac` compatibility, sync `android/res/drawable/doclip.png` automatically in `mobile/build-apk.bat`, and clean the Login screen logo/header.
- **login:** Remove password placeholder dots across Desktop, Web, and Mobile Login screens.

## [0.8.0] - 2026-12-16

### Changed

- **mobile:** Redesign all 10 mobile screens in `mobile/ui/app.slint` in DoClip's pure monochrome style with bottom navigation bar, full-height drawer, 5-platform downloader switcher, visual crop preview stage, structured 60s split plan rows, history filter chips, and modal sheets ([c01220b](https://github.com/AlexGalhardo/doclip/commit/c01220b5dc86c7199e308776d58b045774d2c159))
- **site:** Narrow the commercial landing page navbar and section containers by 20% (`960px`/`928px`), update the hero headline and subtitle copy for all 5 platforms, stack a second screenshot in the workflow section for visual symmetry, word-wrap the MCP terminal snippet to eliminate horizontal scrolling, replace technical jargon with everyday language (and add `.agents/rules/landing-page-copy.md`), and point the 4 hero OS buttons directly to the `v0.8.0` installer downloads (`.exe`, `.dmg`, `.deb`, `.apk`) ([4f447c8](https://github.com/AlexGalhardo/doclip/commit/4f447c86b156898aa174cdb7d811b3a26c6f49d0), [34ceea9](https://github.com/AlexGalhardo/doclip/commit/34ceea94aad5b87ff4be16485dee57bb58eb849d))

### Added

- **desktop:** Bind global `F11` keyboard shortcut to toggle fullscreen mode across both the Login screen and authenticated Workspace, and display the `F11` shortcut hint on the Settings screen in English, Portuguese, and Spanish ([6067d99](https://github.com/AlexGalhardo/doclip/commit/6067d99c58073f27ddf9de0ba5c6992d35f71cb1))

### Fixed

- **mobile:** Enforce non-fullscreen Android system bars and dynamically pass `WindowInsets` (`statusBars + displayCutout` top and `navigationBars` bottom) from `DoClipActivity` into Slint and the native `VideoView` player so headers, toasts, footers, and playback controls never overlap the punch-hole camera or 3-button native navigation bar on devices like Samsung Galaxy S20 FE ([c01220b](https://github.com/AlexGalhardo/doclip/commit/c01220b5dc86c7199e308776d58b045774d2c159))

## [0.7.0] - 2026-12-16

### Changed

- **release:** Bump Desktop, Web, and Mobile crate versions to `0.7.0` ([32113f9](https://github.com/AlexGalhardo/doclip/commit/32113f942fcaad8aabafef34db90a8b515d49483))
- **ui:** Redesign the `Download`, `Edit Video`, and `60 Seconds` screens in a unified monochrome Split Workbench layout across Desktop (`gpui-kit`) and Web (`React + Inertia`) while preserving all left-side sidebar icons ([d08f78d](https://github.com/AlexGalhardo/doclip/commit/d08f78df6aaf8ec6a5b6e3fa63bb47009b642609))
- **docs:** Streamline `README.md` by removing the redundant Quick Start section and updating the introduction positioning to Rust and GPUI ([388077d](https://github.com/AlexGalhardo/doclip/commit/388077d1079361427e7c78181f756b21384eae2a), [82315fe](https://github.com/AlexGalhardo/doclip/commit/82315fe56eb9e293532a1da87c3f8bbccb8998e2))

### Added

- **site:** Add a 100% static Astro 7.5 + Tailwind CSS v4 commercial landing page in `site/` with 4 distinct neon OS download buttons in the hero, interactive product-in-action visuals, light/dark theme toggle, navbar icons, official blue logo, scroll animations, zoom-in cursor with fullscreen lightbox modal, MCP terminal guide, `gemini-frontend-design` skill, and automated GitHub Pages deployment (`alexgalhardo.github.io/doclip`) ([8267621](https://github.com/AlexGalhardo/doclip/commit/82676214e26784ffdd6f3e4b7f843f19d7e0f7d5), [354e84b](https://github.com/AlexGalhardo/doclip/commit/354e84b63528c7f24fdc190b3589b3d3b9c25ed0), [1af0c2f](https://github.com/AlexGalhardo/doclip/commit/1af0c2f9bf869223a0f5152c71455163c991d03a), [ff67732](https://github.com/AlexGalhardo/doclip/commit/ff67732e6be8f8ca540e11635e3f5838fc00d596))
- **packaging:** Add native OS installers for Windows via Inno Setup 6 (`packaging/windows/doclip.iss`, `make-ico.ps1`, `build-installer.bat`), Debian/Ubuntu/Mint Linux via `.deb` (`packaging/linux/build-deb.sh`), universal Linux via `.AppImage` (`packaging/linux/build-appimage.sh`), and macOS via signed `DoClip.app` inside `.dmg` (`packaging/macos/build-dmg.sh`) ([f591e53](https://github.com/AlexGalhardo/doclip/commit/f591e53c71c2042fe10c4974e75ca54ec36ca66d), [672388c](https://github.com/AlexGalhardo/doclip/commit/672388c5e29b2a68e9603fc7f28621b7f9fd64fe))
- **ci:** Automate building all 4 native OS installers (Windows Inno Setup, Linux `.deb` + `.AppImage`, macOS `.dmg`) in `.github/workflows/release.yml` and add cross-platform packaging smoke tests to `.github/workflows/ci.yml` ([b0c94a9](https://github.com/AlexGalhardo/doclip/commit/b0c94a9b15b2661c712dcac3e89eb110e13872ff), [672388c](https://github.com/AlexGalhardo/doclip/commit/672388c5e29b2a68e9603fc7f28621b7f9fd64fe))

### Fixed

- **ci:** Upgrade `actions/checkout` to `v7`, `actions/upload-artifact` to `v7`, and `actions/download-artifact` to `v8` across all GitHub Actions workflows so every runner step runs natively on Node.js 24 without Node.js 20 deprecation warnings ([b732d1f](https://github.com/AlexGalhardo/doclip/commit/b732d1f3796b72b4c128115e391d1322c3ea433a))

## [0.6.0] - 2026-12-16

### Changed

- **brand:** Rename project, crates, binaries, SQLite database (`shared/doclip.sqlite`), Android package (`com.alexgalhardo.doclip`), migrations, scripts, and documentation from MemeVault to DoClip ([04f1196](https://github.com/AlexGalhardo/doclip/commit/04f119623c05be44475a8d6221e7268495189ffe))
- **theme:** Enforce a consistent pure Black & White monochrome palette (Dark = `#000000` background / `#ffffff` text; Light = `#ffffff` background / `#000000` text) across Desktop, Web, and Mobile ([b6c0d1e](https://github.com/AlexGalhardo/doclip/commit/b6c0d1ea1ea53ed1d5d70671e72ac45f7165bc0f))
- **home:** Implement the chosen Split Inspector (`home-v3-split-inspector`) Home UI layout with folder tabs, a high-density scannable asset table, and a sticky right-hand YouTube-style Inspector on Desktop and Web ([95c9890](https://github.com/AlexGalhardo/doclip/commit/95c98906ab2d793e644cf481bd4a0fabff6a787d))

### Added

- **player:** Synchronize live `.mp4` audio playback via FFmpeg PCM + Windows `winmm.dll` `waveOut` and move Play/Pause, seek, mute/volume, clickable timeline, speed cycle (`0.5x–2x`), MP3 extraction, and fullscreen/folder actions directly into a YouTube-style overlay inside the video frame ([4b7a79b](https://github.com/AlexGalhardo/doclip/commit/4b7a79b599be79fe877927c75a33935e6a25d58d))
- **ci:** Add automated GitHub Actions release pipeline (`.github/workflows/release.yml`) building Windows x64, Linux x64, and macOS arm64 binaries on `v*` tags plus 9-check CI/CD validation across Windows, Linux, macOS, Mobile, TypeScript, Conventional Commit PR titles, and security audits ([4c6dede](https://github.com/AlexGalhardo/doclip/commit/4c6dede6dc99f92650d498eea4a3ae64f8a4abe4), [30e214f](https://github.com/AlexGalhardo/doclip/commit/30e214fb489b8105da8ae299b770eebd27326e82))
- **docs:** Add CI & Tests, Security Audit, and Release Builds status badges to `README.md` ([adeb949](https://github.com/AlexGalhardo/doclip/commit/adeb949400dd136a473c8b285805c2ec80e7676f))
- **git:** Guard `main` against direct commits and pushes locally (`.githooks/pre-commit`, `.githooks/pre-push`) and via GitHub Branch Protection ([04f1196](https://github.com/AlexGalhardo/doclip/commit/04f119623c05be44475a8d6221e7268495189ffe))

### Removed

- **player:** Remove the bulky below-video button rows on Desktop and Web video previews in favor of direct YouTube-style overlay controls ([4b7a79b](https://github.com/AlexGalhardo/doclip/commit/4b7a79b599be79fe877927c75a33935e6a25d58d))

### Fixed

- **ci:** Eliminate Linux/macOS `-D warnings` unused-variable/unused-mut warnings in `shared/media.rs` and `desktop/src/services/updater.rs` and add `vite-env.d.ts` for strict `tsc --noEmit` ([6092eee](https://github.com/AlexGalhardo/doclip/commit/6092eeeb75fd0c9131a69419dd57721c26554b08))
- **tests:** Auto-select available FFmpeg H.264/MPEG-4 video encoders (`libx264` -> `libopenh264` -> `mpeg4`) in Desktop & E2E tests so Linux, macOS, and Windows runners all pass cleanly ([1b03cc8](https://github.com/AlexGalhardo/doclip/commit/1b03cc859e85431baf51f3b9bfcd41a4ba084a86))

## [0.5.0] - 2026-12-15

### Added

- **player:** Add inline Spotify-style `.mp3` audio player (native Windows `winmm.dll` `waveOut` + FFmpeg PCM on Desktop and custom HTML5 player on Web) ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))
- **vaults:** Support Level-2 subfolder creation inside `exports/` (e.g. `exports/games/gta6`) and an Activity History audit tab backed by SQLite migration `2026_12_15_000002_create_activity_history.rs` across Desktop, Web, and Mobile ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))
- **mcp:** Add built-in JSON-RPC 2.0 MCP server (stdio `--mcp` and local HTTP `127.0.0.1:7337/mcp`) with 11 tools, 2 live resources, copyable configs, and `docs/mcp-server.md` ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))

### Changed

- **filters:** Restrict Home search to asset name/description, replace category pills with Folder/Category/Format dropdowns, simplify destination label to `Destination Folder`, and add processing spinners on Edit Video and 60 Seconds ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))

### Fixed

- **desktop:** Move `rfd` file dialogs onto dedicated OS threads to fix Windows COM re-entrancy crashes on Upload and Select `cookies.txt` ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))
- **media:** Scope browser cookies to Reddit post URLs so Brave/Chrome/Edge Windows DPAPI locks never break YouTube, X.com, Instagram, or TikTok downloads ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))

## [0.4.0] - 2026-12-15

### Added

- **home:** Add 12 pre-seeded `snake_case` Vault folders, 1:1 linked UPPERCASE categories (max 20), collapsible sidebar, Reddit cookies authentication, official project icon across all targets, and MIT open-source English docs ([7f4e0c1](https://github.com/AlexGalhardo/doclip/commit/7f4e0c1dbe4a1f58034efc92110b0c6b518a079c))

### Changed

- **security:** Hide Delete buttons completely when the session deletion guard is disabled and enforce unified global asset naming (4–128 chars) ([7f4e0c1](https://github.com/AlexGalhardo/doclip/commit/7f4e0c1dbe4a1f58034efc92110b0c6b518a079c))

## [0.3.0] - 2026-12-15

### Added

- **ux:** Add floating top-right toast notifications, `snake_case` `exports/` vaults with `video/` and `audio/` subfolders, one-click MP4-to-MP3 audio extraction, clickable timeline scrubber, visual mouse-drag crop, full EN/PT/ES i18n, and real 5-platform E2E suite ([f1fa048](https://github.com/AlexGalhardo/doclip/commit/f1fa048728a0a070d6c4508869ded07feadd2439))

### Changed

- **deps:** Sync `Cargo.lock` versions for v0.3.0 ([9bd04fa](https://github.com/AlexGalhardo/doclip/commit/9bd04fabed05c067093ffe0b62464e4635e76b14))

## [0.2.0] - 2026-12-15

### Added

- **player:** Add live 2x inline video player, Settings screen with session delete guard, local auto-upgrade, zoom/fullscreen controls, confirmation modals, 2-stage download progress bar, and tracked `uploads/` + `exports/` directories ([d6f5aff](https://github.com/AlexGalhardo/doclip/commit/d6f5affe726eb4eff16a0209189eb41fa057315a))

### Changed

- **deps:** Sync `Cargo.lock` files for v0.2.0 ([c36884d](https://github.com/AlexGalhardo/doclip/commit/c36884d3f5a5870684b4c275fb5f173b8ed5ffad))

## [0.1.0] - 2026-12-15

### Added

- **scaffold:** Build initial DoClip tri-target monorepo (Desktop GPUI, Web Laravel Rust + React + Inertia, Mobile Android Slint) with PBKDF2 auth, SQLite Vault, 5-platform downloads, FFmpeg editor, and 60s Reels splitter ([b32b0c1](https://github.com/AlexGalhardo/doclip/commit/b32b0c184dc1c31a4fc7e62b49b673862a2f3979))

### Changed

- **mobile:** Clean unused Android import and publish initial release status ([d1e5f8a](https://github.com/AlexGalhardo/doclip/commit/d1e5f8a9eee027a70c1673b2fda1a88649498ede))

### Fixed

- **scripts:** Enforce CRLF line endings for Windows batch release scripts ([fa7bce7](https://github.com/AlexGalhardo/doclip/commit/fa7bce78d64c055aaa852d8a6a08fb721bf7c0b9))
