# Implementation Plans

Written with the `improve` skill (`.agents/skills/improve`, mode `deep`) on 2026-12-26 against commit
`920554f`. Read a plan in full before starting it, honor its STOP conditions, and update its row here
when it is done. Problems found while executing become new plans, numbered from 036.

## Resume here (2026-12-27)

The state of every open plan and the next steps are in [`STATUS.md`](../STATUS.md). The way to work is in `.agents/workflows/orchestrated-session.md`.

## Execution order & status

| Plan | Title | Priority | Effort | Depends on | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| [001](001-android-ytdlp-runtime-crash.md) | On-device downloads start on Android (issue #12) | P1 | S | - | DONE (engine starts; a real download still needs an ARM phone) |
| [002](002-android-actions-crash-and-misfile.md) | Android library actions stop crashing and misfiling | P1 | M | - | DONE |
| [003](003-android-trim-rotation-and-imports.md) | Android cuts, rotation, imports and leftovers | P2 | M | 001, 002 | DONE |
| [004](004-downloads-survive-accents-and-live-streams.md) | Downloads with accents; live streams refused | P1 | S | - | DONE |
| [005](005-subfolders-survive-parent-changes.md) | Subfolders survive parent rename and delete | P1 | M | - | DONE |
| [006](006-names-checked-before-encoding.md) | Names checked before encoding; no orphans | P1 | M | 004, 005 | DONE |
| [007](007-mcp-strict-arguments-and-local-only.md) | Strict MCP arguments, local clients only | P1 | M | - | DONE |
| [008](008-run-only-trusted-programs.md) | Only trusted programs are run | P1 | M | 004 | DONE |
| [009](009-compression-never-risks-the-original.md) | Compression never risks the original | P2 | S | 006 | DONE |
| [010](010-data-in-a-writable-user-folder.md) | Data in a writable user folder; visible startup errors | P1 | M | 005 | DONE |
| [011](011-desktop-icons-freezes-and-posters.md) | Desktop icons, freezes and posters | P2 | M | 009 | DONE |
| [012](012-ci-is-a-real-gate.md) | CI is a real gate | P1 | M | - | DONE |
| [013](013-web-library-acts-on-the-right-item.md) | Web library acts on the right item | P1 | M | - | DONE |
| [014](014-web-media-jobs-are-consistent.md) | Web media jobs are consistent | P1 | M | 005, 006 | DONE |
| [015](015-web-shows-errors-and-exact-cuts.md) | Web shows errors and cuts exactly | P2 | M | 013, 014 | DONE |
| [016](016-docs-match-the-code.md) | Docs match the code | P3 | S | all above | TODO |
| [021](021-android-visual-defects.md) | Android icons, covers, posters and labels | P2 | S | 002 | DONE |
| [017](017-release-signed-apk.md) | Release-signed APK with the v0.16.0 certificate | P1 | M | 001-003, 021 | IN PROGRESS (updates over v0.16.0 on the emulator; real key and a phone still to test) |
| [018](018-change-password-and-recovery.md) | Change password, backup codes and sessions | P1 | L | all lanes merged | IN PROGRESS (shared code and web: `senior-d`; desktop and Android screens after 028 and 029) |
| [019](019-replace-chrono.md) | Dates from a maintained library | P3 | S | 011, 014 | TODO |
| [020](020-remember-only-the-username.md) | Remember the username, never the password | P2 | S | 018 | TODO |
| [023](023-mcp-and-web-follow-ups.md) | Unknown MCP arguments refused; web leftovers | P1 | S | 007, 013 | DONE |
| [024](024-library-deletions-lose-nothing.md) | Deleting a folder never takes other clips | P1 | S | 005, 006 | DONE |
| [025](025-android-honest-results.md) | Android tells the truth when something fails | P2 | S | 001-003, 021 | DONE |
| [026](026-ui-v2-tokens.md) | UI v2: one set of design tokens | P1 | S | 015 | DONE |
| [027](027-ui-v2-web.md) | UI v2: web | P1 | L | 026 | DONE |
| [028](028-ui-v2-desktop.md) | UI v2: desktop | P1 | L | 011, 026 | DONE |
| [029](029-ui-v2-android.md) | UI v2: Android | P1 | L | 017, 026 | DONE |
| [030](030-library-follows-its-folder.md) | A library that changes folder keeps its clips | P1 | M | 005, 010 | DONE |
| [022](022-ios-app.md) | iPhone app, developed from Windows | - | L | v0.17.0 released | STANDBY (owner decides) |
| [031](031-playlists-and-channels-through-mcp.md) | Whole playlists and channels through MCP, in parallel | P1 | L | 028 | DONE |
| [032](032-no-ready-made-account.md) | DoClip comes without a ready-made account | P1 | M | 018 | DONE |
| [033](033-human-qa-robot.md) | QA robot that uses DoClip like a person | P1 | L | 018, 028, 031, 032, 034 | DONE |
| [034](034-links-work-without-setup.md) | Reddit without cookies; a site check that can be audited | P1 | M | 031 | DONE |
| [035](035-design-files-match-the-app.md) | The design files match the app again | P2 | M | 028, 029, 031, 032 | DONE |
| [036](036-cancel-active-download.md) | Cancel an active download before it finishes | P1 | M | v0.17.0 | DONE |
| [037](037-video-quality-selector.md) | Video quality selector probed per video (360p to 2160p) | P1 | M | 036 | DONE |
| [038](038-formats-streaming-and-subtitles.md) | Expanded media formats, HLS/DASH streaming input, and subtitles | P1 | L | 034, 036, 037 | DONE |
| [039](039-expanded-sites-and-any-video-page.md) | Expanded multi-site support (31 named sites) and any video webpage | P1 | M | 038 | DONE |
| [040](040-advanced-download-and-gif-pipeline.md) | Advanced download pipeline (sections, SponsorBlock, rate/proxy, items, dedup) and Video-to-GIF | P1 | M | 039 | DONE |
| [041](041-complete-doclip-cli.md) | Complete `doclip` CLI for downloads, editing, crops, cuts, 60s split, GIF, playlists, and library management | P1 | L | 039, 040 | DONE |
| [042](042-channel-and-playlist-subscriptions.md) | Channel and playlist subscriptions with scheduled checks | P2 | L | 039, 041 | TODO |
| [043](043-browser-capture-and-bookmarklet.md) | Browser bookmarklet and authenticated stream-capture companion | P3 | M | 039, 041 | TODO |
| [044](044-innosetup-711-and-localhost-audit.md) | Inno Setup 7.1.1 Windows installer upgrade and auditable localhost installer test suite | P1 | M | 041 | DONE |
| [045](045-history-export-formats.md) | Export activity history to `.txt`, `.csv`, `.json`, `.xlsx`, and `.pdf` (Tri-target + CLI) | P1 | M | 039, 041 | DONE |
| [046](046-playlist-zip-rar-archive-export.md) | Export playlists and author collections as `.zip` and `.rar` archives (Tri-target + CLI) | P1 | M | 039, 041 | DONE |
| [047](047-google-drive-cloud-backup.md) | Google Drive cloud backup and folder sync (Feasibility study & tri-target architecture) | P2 | L | 046 | STANDBY (needs owner Google Cloud OAuth client + FigCraft UI approval) |
| [048](048-media-convert-transcribe-and-unified-design-system.md) | Port Video/Audio/GIF/Compress & local `whisper.cpp` Transcription from Toolsusy + unify Tri-Target Design System (`design/v2/`, Convert, Transcribe, Licenses, Report Bug, Go Back, Ecosystem links) | P1 | L | 046 | DONE |

Status values: TODO, IN PROGRESS, DONE, BLOCKED (with the reason), REJECTED (with the reason),
STANDBY (kept for later; starts only when the owner asks for that plan by name).

## Order

The fixes are merged and tested first: that is the safe point of v0.17.0. Then the approved interface of `design/v2/`: 026
(web lane), and 027, 028 and 029, one for each lane. After that, one executor at a time: 018 and 020 with the new
components, 019, then 016.

The owner delegated the decisions of 017 to 020 on 2026-12-26; each plan states the choice and the reason.

## Known, not planned

- No foreground service for long Android jobs; Android may stop them in the background.
- Home and Library on desktop rebuild every row on each video frame; needs list virtualization and
  profiling with a large library first.
- Saving preferences writes 18 rows one by one; low impact.
- Media workflows are written twice, in `web` and `desktop`; plans 006 and 014 share the parts that drifted.
- User-facing errors mix Portuguese and English; needs typed errors, one area at a time.
- MP3 and video sound do nothing on Linux and macOS (`desktop/src/services/audio_player.rs`), although the
  README advertises both systems.
- `site/` build tools have advisories through `svgo`; they only read the project's own files.

## Direction options for the owner

- **Phone to PC**: the Settings field is still there, but the server refuses it. Hide it, or pair devices with a QR code.
- **Library backup and restore**: nothing exists today; it would make plan 017 safe for current users.
- **Android updates**: the release check exists; download, verify and hand over to the system installer.
- **MCP**: let `split_video_60s` choose parts and review the protocol version.

## Considered and rejected

- SQL injection, path traversal, CSRF, session cookie flags: checked, already handled.
- HTTP Range edge cases: handled by `tower_http::ServeFile`.
- Self-update verification: exact URL, size, SHA-256, lock and rollback; solid.
- PBKDF2 on async threads: only at sign-in.
- Missing CSP: low value for a localhost app with no HTML sink.
- Seeded `alex` user, 2-hour limit, 20 categories, `-j 1` builds: decisions of the owner.
- Replacing `yt-dlp` and `FFmpeg` with a custom scratch-built extractor/muxer (as Downbit does in Go): `yt-dlp` + `FFmpeg` already power Desktop, Web, and Android (ARM64 ELF) with 1,000+ maintained extractors, 11 formats, subtitles, SponsorBlock, exact frame cutting, visual crop, and GIF palette optimization at minimal maintenance cost.
