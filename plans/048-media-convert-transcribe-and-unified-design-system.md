# 048 — Media Convert, Local Whisper Transcription & Unified Design System (v0.20.0)

- Priority: P1. Effort: L. Risk: MED.
- Branch: `release/v0.20.0` (started 2026-12-30).
- Depends on: `design/v2/` FigCraft mockups (DONE), `shared/{convert,transcribe,licenses}.rs` (DONE).
- Surfaces: `design/v2/`, `shared/`, `web/`, `desktop/`, `mobile/`, `.agents/`.

## Goal

Port the Video, Audio, GIF, Compression, and offline `whisper.cpp` Transcription capabilities removed from Toolsusy into DoClip in pure Rust (`shared/`), and unify DoClip's UI across Desktop (GPUI), Web (Axum + React/Inertia), and Android (Slint) with Toolsusy's design system:

1. **New Media Tools**:
   - **Video Convert**: MP4/WebM/MKV/MOV, H.264/H.265/VP9/AV1/Copy, CRF, max height, FPS, audio codec/mute, WebM codec guards.
   - **Audio Convert & Loudness**: MP3/WAV/FLAC/Opus/AAC + EBU R128 `-16 LUFS` 1-pass and 2-pass `loudnorm`.
   - **Video to GIF (2-pass)**: `palettegen` + `paletteuse` with FPS, width, start, duration, and dither selection.
   - **Video Compress**: `balanced`, `compact`, `high_quality` presets.
   - **Offline Transcription (`whisper.cpp`)**: `whisper-cli` discovery, 5 pinned GGML models with SHA-256 verification via `ring`, TXT/SRT/VTT/JSON export, and attach `.srt`/`.vtt` sidecar subtitle to a clip.
2. **Unified Navigation & Design System**:
   - Sidebar `<hr/>` Ecosystem section: **Toolsusy** (`https://alexgalhardo.github.io/toolsusy/`) and **Stuarty** (`https://stuarty.com/`).
   - Sidebar footer: **History** (moved from main nav to footer), **Learn**, **Agents/MCP**, **Changelog**, **Licenses** (new page matching Toolsusy), **Report Bug** (new exclusive page), **Settings**, Theme toggle.
   - **Go Back** (`ArrowLeft`) button on the left of every page title returning to the previous screen.
   - Remove Error Reports cards/forms from **Settings**; move automatic reporting toggle, optional GitHub PAT, view & copy all sanitized error logs, and direct **Open GitHub Issues** (`https://github.com/AlexGalhardo/doclip/issues`) link to the dedicated **Report Bug** page.

---

## Current Status Breakdown

### DONE
1. **FigCraft Mockups (`design/v2/`) — 100% DONE & VERIFIED**:
   - Updated `design/v2/desktop.py`, `design/v2/mobile.py`, `design/v2/README.md`.
   - Added 4 desktop screens (`04b-converter`, `04c-transcrever`, `07b-licencas`, `07c-reportar-bug`) + 4 Android screens (`android-08b-converter`, `android-08c-transcrever`, `android-11-licencas`, `android-12-reportar-bug`).
   - Re-rendered all PNGs & overviews (`python build_screens.py check` -> **0 layout problems** across all 13 monitor sizes, 15 Android screens, and light theme).
2. **Shared Rust Core (`shared/`) — 100% DONE & UNIT-TESTED**:
   - `shared/convert.rs` (5/5 tests pass)
   - `shared/transcribe.rs` (4/4 tests pass)
   - `shared/licenses.rs` (1/1 test pass — `COPYLEFT_NOTICE`, `LICENSES`, `ECOSYSTEM_LINKS`, `GITHUB_ISSUES_URL`, `TOOLSUSY_URL`, `STUARTY_URL`)
   - `shared/i18n.rs` (EN/PT/ES keys for `nav.convert`, `nav.transcribe`, `nav.licenses`, `nav.report_bug`, `nav.go_back`, `sub.*`, `bug.*`, `convert.*`, `transcribe.*`)
   - Wired into `desktop/src/lib.rs`, `web/src/lib.rs`, `mobile/src/lib.rs`.
   - Verified zero `tracing` imports inside `shared/` so `mobile` compiles cleanly.
3. **Web Target (`web/`) — IMPLEMENTATION DONE, FRONTEND GREEN (Rust clippy/test pending Step C)**:
   - Backend: `web/src/routes/web.rs` (`/convert`, `/transcribe`, `/licenses`, `/report-bug`), `web/src/routes/api.rs` (`/v1/convert/{video,audio,gif,compress}`, `/v1/transcribe/models`, `/v1/transcribe/models/{id}/download`, `DELETE /v1/transcribe/models/{id}`, `/v1/transcribe/run`, `/v1/licenses`), `web/src/http/handlers/{media_tools.rs,mod.rs,pages.rs}`.
   - Frontend: `web/resources/js/i18n.ts`, `AppLayout.tsx` (unified sidebar + `<hr/>` ecosystem + `sessionStorage` Go Back button), `ErrorReportsCard.tsx` (Copy all error logs), `Settings.tsx` (removed Error Reports), `Pages/{Convert,Transcribe,Licenses,ReportBug}.tsx`.
   - Verified: `bun run typecheck && bun run test && bun run build` -> **60/60 tests pass, Vite build exit 0**.
4. **Release Workflows & Rules**:
   - Updated `.agents/rules/docs-and-site-sync.md` and `.agents/skills/sync-release/SKILL.md` so landing page direct installer download links are always verified.

---

### TODO — Remaining Implementation Steps

#### Track A: Desktop UI (`desktop/src/ui/`)
Verified `gpui_kit::assets::IconName` variants available in `gpui-kit-assets-1.0.0`:
`ArrowLeft`, `Repeat`, `Captions`, `Scale`, `Bug`, `ExternalLink`, `Copy`, `Download`, `Film`, `Music`, `Mic`, `Sparkles`, `RefreshCw`, `ShieldCheck`, `FileText`, `Volume2`.

1. **`desktop/src/ui/common.rs`**:
   - Add `PageId::{Convert, Transcribe, Licenses, ReportBug}` with `label_for` and `subtitle_for` using keys already present in `shared/i18n.rs`.
   - Reminder: `common::tests::every_text_key_of_the_desktop_is_translated` scans EVERY `tr(lang, "...")` and `"ui...."` literal in `desktop/src` — add any new key to `shared/i18n.rs` (EN/PT/ES).
2. **`desktop/src/ui/sidebar.rs`**:
   - `MAIN_ITEMS` (6): `Library`, `Download`, `EditVideo`, `Split60`, `Convert` (`Repeat`), `Transcribe` (`Captions`).
   - Add 1px horizontal divider (`border_t_1` / `ui.line`) + Ecosystem rows (`Toolsusy`, `Stuarty`) with `ExternalLink` icon calling `cx.open_url(TOOLSUSY_URL)` / `cx.open_url(STUARTY_URL)`.
   - `FOOT_ITEMS` (7, matching Toolsusy order): `History` (moved to footer!), `Learn`, `Mcp`, `Changelog`, `Licenses` (`Scale`), `ReportBug` (`Bug`), `Configuracoes` (`Settings`), followed by Theme toggle row + User block.
   - **CRITICAL LAYOUT GATE**: `sidebar::tests::everything_fits_without_scrolling_on_any_window_and_zoom` asserts `fixed_height(true) + ROWS * row_height(view.height, true) <= view.height + 0.01` across 7 resolutions (`1280x720`..`3840x2160`) at `MIN_WINDOW_HEIGHT = 600` (`560` after title bar) and zoom `80%`/`100%`/`120%`. Adjust `HEADER_H`, `ROW_H`, `MIN_ROW_H`, `ROW_GAP`, `BLOCK_GAP`, `USER_H`, and `fixed_height()` so ALL 16 rows + dividers fit comfortably with zero overflow at every zoom!
3. **`desktop/src/ui/configuracoes.rs`**:
   - Remove `("report.title", LucideIcon::Bug)` from `SECTIONS` (`[..; 4]`, `anchors: [ScrollAnchor; 4]`) and remove `render_error_reports(app, cx)` and the `reports` section.
4. **`desktop/src/ui/error_reports.rs`**:
   - Update `start_report_monitor` to refresh `recent` when `app.active_page == PageId::ReportBug` (instead of `PageId::Configuracoes`).
   - Add `copy_all_error_logs(&self, window, cx)` copying all formatted sanitized logs via `cx.write_to_clipboard(ClipboardItem::new_string(...))` + toast `tr(lang, "bug.logs_copied")`.
   - Export `render_report_bug_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div` with: automatic error reporting toggle, **Open GitHub Issues** primary button (`cx.open_url(GITHUB_ISSUES_URL)`), **Copy all error logs** button, optional GitHub PAT form, and scrollable recent sanitized error logs list.
5. **Create 3 new Desktop screens**:
   - `desktop/src/ui/convert.rs`: `ConvertUiState` + `render_convert_page` (tabs: Video / Audio `-16 LUFS` / Video to GIF / Compress; clip selector from `app.snapshot.assets`; format/codec/loudness/preset pickers; runs `crate::convert::*` on background executor; registers or reveals output + `reload_snapshot()` + toast).
   - `desktop/src/ui/transcribe.rs`: `TranscribeUiState` + `render_transcribe_page` (clip selector; 5 `whisper.cpp` GGML models list with Installed/Download/Delete calling `ModelStore::in_data_dir(...)`; language selector `auto`/`en`/`pt`/`es`; optional attach `.srt`/`.vtt`; runs `crate::transcribe::transcribe_media` on background executor; displays segments + Copy TXT / Copy SRT / Copy VTT buttons).
   - `desktop/src/ui/licenses.rs`: `render_licenses_page` (`COPYLEFT_NOTICE` banner + scrollable 2-column grid of `crate::licenses::all_licenses()` with SPDX badges and `cx.open_url(entry.url)`).
6. **`desktop/src/ui/mod.rs` & `desktop/src/ui/library.rs`**:
   - Register modules `convert`, `transcribe`, `licenses`.
   - Add `nav_history: Vec<PageId>`, `convert_ui: ConvertUiState`, `transcribe_ui: TranscribeUiState` to `DoClipApp`.
   - In `navigate_to`: push previous `self.active_page` onto `self.nav_history` (cap at 50); add `go_back(&mut self, window, cx)` popping from `nav_history` without re-pushing.
   - Render Go Back `IconButton` (`LucideIcon::ArrowLeft`, tooltip `tr(lang, "nav.go_back")`, disabled/hidden when `nav_history.is_empty()`) to the **left of the page title** in BOTH `DoClipApp::render()` and `render_library_header()`.
   - Match `PageId::{Convert, Transcribe, Licenses, ReportBug}` in `DoClipApp::render()`.

#### Track B: Mobile UI (`mobile/ui/` & `mobile/src/`)
1. Inspect `mobile/ui/{icons,types,state,app}.slint`, `mobile/ui/screens/settings.slint`, `mobile/src/mobile.rs`, `mobile/src/mobile/{text,reports}.rs`.
2. Add tab IDs: `12` Convert, `13` Transcribe, `14` Licenses, `15` Report Bug.
3. Replace single `return-tab` with `nav_history: Vec<i32>` back stack + `can-go-back: bool` property in `AppState`, rendering a Go Back (`←`) button left of every screen title.
4. Update `mobile/ui/screens/settings.slint`:
   - Remove the inline Error Reports `<Card>`.
   - Add navigation rows for **Convert**, **Transcribe**, **Licenses**, **Report Bug**, plus a `<Divider />` + Ecosystem links (**Toolsusy**, **Stuarty** via `AppState.open-url(...)`).
5. Create `mobile/ui/screens/{convert,transcribe,licenses,report_bug}.slint` matching `design/v2/android-412x915/`:
   - `convert.slint`: mode chips (Video / Audio / GIF / Compress), selected clip, format/codec/loudness controls, Convert CTA.
   - `transcribe.slint`: selected clip, whisper model & language pickers, models install status, Transcribe CTA + transcript output + Copy.
   - `licenses.slint`: copyleft notice + open-source license cards.
   - `report_bug.slint`: automatic error reporting toggle, **Open GitHub Issues** CTA, **Copy all error logs** CTA, GitHub PAT controls, sanitized recent logs list, and Ecosystem links.
6. Wire callbacks and handlers in `mobile/src/mobile.rs` and `mobile/src/mobile/reports.rs`.

#### Track C: Sequential Tri-Target Verification (`-j 1`)
- **NEVER run `cargo` across targets in parallel on Windows.**
- **MSVC environment requirement (`aws-lc-sys`)**: initialize MSVC x64 first via `C:\Users\EMEIF\AppData\Local\rust-setup\msvc\setup_x64.bat` (or helper script `cargo_env.bat`) and ensure `%USERPROFILE%\.cargo\bin` is in `PATH`.
- Run strictly sequentially:
  1. **Web (`doclip/web`)**: `bun run typecheck && bun run test && bun run build`, then `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings -j 1`, `cargo test -j 1`.
  2. **Desktop (`doclip/desktop`)**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings -j 1`, `cargo test -j 1`.
  3. **Mobile (`doclip/mobile`)**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings -j 1`, `cargo test -j 1`.
- Verify `database/migrations/*` and `assets/logo.png` remain byte-for-byte identical across `desktop/`, `web/`, and `mobile/`.
- Do **NOT** touch or commit untracked `doclip/backup-codes.txt`.

## Verification

- `web/`: `bun run typecheck`, `bun run test` (60/60), `bun run build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings -j 1`, `cargo test -j 1`.
- `desktop/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings -j 1`, `cargo test -j 1` (including `sidebar::tests::everything_fits_without_scrolling_on_any_window_and_zoom` and `common::tests::every_text_key_of_the_desktop_is_translated`).
- `mobile/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings -j 1`, `cargo test -j 1`.
