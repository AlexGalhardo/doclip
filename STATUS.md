# STATUS — DoClip

**Updated at:** 21/12/2026 14:19 BRT (`America/Sao_Paulo`)
**Version:** `v0.13.0` (branch `release/v0.13.0` -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.13.0`)

- **Fix — `.mp3` playback (`waveOutOpen code 2`):** `desktop/src/services/audio_player.rs` now negotiates the Windows `waveOut` device across `WAVE_MAPPER` and every enumerated device (`44.1/48 kHz`, stereo/mono) and falls back to a silent real-time clock plus a non-fatal warning toast when no audio endpoint is active, instead of aborting playback.
- **Fix — Upload Video/Audio crash:** all 5 native file pickers on Desktop (`Upload Video/Audio`, `Import Cover`, `Cookies`, `Edit Video`, `60s Split`) now run on dedicated OS threads (eliminating the Win32 COM / GPUI main-thread crash) while import and FFmpeg compression run in the background executor.
- **Library preview always on:** the Video/Audio Preview panel is permanently active by default across Desktop, Web, and Mobile (removed `Preview: ON/OFF` toggle, `Hide` button, and the bottom Now Playing footer card); Prev/Next stepping lives cleanly in the preview header.
- **Sidebar ~20% slimmer & streamlined user card:** Desktop/Web expanded sidebar reduced to `168–240 px` by monitor tier (down from `236–256 px`); Mobile drawer tightened from `310 px` to `250 px`. Signed-in user card now displays only the user icon + username on the left and the Logout button on the right (removed `"User"` label and `"@"` prefix across Desktop, Web, and Mobile).
- **Clean fresh release installs (no personal pre-created `exports/` folders):** Removed personal `exports/*/*/.gitkeep` tracking from Git (retaining only `exports/.gitkeep`) and cleared `DEFAULT_VAULTS` / `DEFAULT_CATEGORIES` so fresh installations never pre-create personal folders; existing local libraries stay intact and playlist-less uploads lazily create `exports/outros/` on demand.
- **Subtle corner radii:** Desktop (`Theme.radius` + `rounded_sm`/`rounded_md`), Web (Tailwind `@theme` radius tokens), and Mobile (`app.slint`) now use lightly rounded `4–6 px` corners.
- **Redesigned Library + automatic background monitor detection:** new `DisplayTier`/`DisplayProfile` in `shared/domain.rs` (`Compact`, `Standard`, `FullHd`, `Qhd`, `UltraWide4k`) covering the top 10 worldwide PC resolutions (`1920×1080`, `1536×864`, `1366×768`, `2560×1440`, `1280×720`, `1440×900`, `1600×900`, `2560×1600`, `3840×2160`, `3440×1440`). Desktop (`desktop/src/services/display.rs`, Win32 work-area + live viewport observer across Home, Library, Download, Edit Video, 60 Seconds, Preview, Modals, Settings, and MCP) and Web (`web/resources/js/display.ts`, `useDisplayProfile`) detect the monitor in the background and automatically adapt base font size, sidebar width, panel widths, and stage heights. Displayed in **Settings → Auto Display Profile** (`en`/`pt`/`es`).
- **FigCraft designs (`design/`):** all 9 screens × 10 monitor resolutions in `design/monitors/<rank>-<WxH>-<slug>/`, refreshed `1366×768` Library (Light/Dark) in `design/library/`, and `design/README.md` with the research and tokens.
- **Streamlined Auth screens (`Login`, `Create Account`, `Recover Account`):** Compact form container (`292 px` Desktop / `300 px` Web), app icon + screen title only, single primary action button per screen, and clean text links for the remaining 2 flows across Desktop, Web, and Mobile.
- **Library polish & filter fix:** Removed the Library/Home header subtitle so all 5 top-right action buttons fit comfortably inside `1366×768`, expanded every Category row in the Library rail to full row width with item counts, and fixed playlist/category/format filtering so switching playlists clears stale category filters and immediately loads the first matching track into the Preview panel.
- **Site download links & release CI resilience:** updated `site/src/pages/index.astro` for `v0.13.0` with automatic client-side GitHub Releases asset resolution (preferring `v0.13.0` and falling back to the newest published installer per OS so none of the 4 buttons return 404), and hardened `.github/workflows/release.yml` so `publish` uploads all succeeded OS artifacts even if a single runner (e.g. macOS) times out.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` (Astro 7.5) | `bun run build` | OK (1 page built) |
| `web/` (frontend + Rust) | `bunx tsc --noEmit` + `bun run build` + `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 14 tests) |
| `desktop/` (Rust GPUI) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` (incl. display profile, audio device candidates, FFmpeg upload/compression) | OK (0 warnings, 29 tests, 1 ignored live E2E) |
| `mobile/` (Rust Slint) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 16 tests) |
| Hygiene | `.githooks/pre-commit` migration parity, `.bat` CRLF intact, zero binaries/media in Git | OK |
