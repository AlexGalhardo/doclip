# DoClip — Auditable Human-Like QA & Release Checklist (`rpa/CHECKLIST.md`)

Permanent, repeatable QA matrix mapping **every Desktop screen, interactive control, whole-task human workflow, all 31 official download sites (+ HLS/DASH + Web Page), all 29 MCP tools & 4 live resources, and every `doclip` CLI command** to its automated RPA or integration test proof.

Run the full QA audit on demand:

```powershell
# Full 22-scenario Human-Like RPA suite (background mode, fast 60 ms pace, 0 unused controls target)
.\rpa\target\release\doclip-rpa.exe --repo C:\dev\doclip run --background

# Audit only the 31 official sites + HLS/DASH + Web Page multi-link matrix
.\rpa\target\release\doclip-rpa.exe --repo C:\dev\doclip run --background --only download-all-sites

# Inspect the generated report and verify `coverage.unused_controls == []`
Get-Content (Get-ChildItem .\rpa\logs | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName\report.md
```

---

## 1. Desktop Screens & Interactive Controls (18 Screen Scenarios)

| # | Screen / Area | RPA Scenario ID | Interactive Controls & Behaviors Verified | External / Disk / MCP Proof |
| ---: | :--- | :--- | :--- | :--- |
| 1 | **First Run / Account Creation** | `first-run` | `Username`, `Password`, `Show password`/`Hide password`, `Create account`, `Copy the codes`, `Enter DoClip`, refusal of legacy `alex`/`alex123` | Clipboard 5× `XXXX-XXXX` backup codes; MCP `get_settings` (`setup_completed=true`) |
| 2 | **Sign In** | `sign-in` | `Logout`, `Light theme`/`Dark theme`, `Username`, `Password`, 5-failure backoff, `Remember username & password` checkbox, `Sign in`, remembered re-login | App remains blocked on wrong passwords; remembered sign-in restores session |
| 3 | **Backup Code Recovery** | `recovery` | `Forgot the password`, `Username`, `XXXX-XXXX` backup code, new `Password`, `Recover account`, `Back to sign in`, spent-code reuse rejection, old-password rejection | Session opens with new password; spent code & old password rejected |
| 4 | **Offline Two-Factor (TOTP 2FA)** | `two-factor` | Settings -> `Account and security`, `Turn on`, `Copy the key`, RFC 6238 6-digit code, `Verify & Enable 2FA`, `Verify & Sign In` (next step `> enabled_step` honoring replay protection), `Password or 6-digit code`, `Turn off` | Clipboard Base32 secret; live RFC 6238 TOTP login & disable |
| 5 | **Sidebar & Shell** | `sidebar` | Every sidebar entry (`Library`, `Download`, `Edit Video`, `60 Seconds`, `History`, `Agents`, `Settings`, `Changelog`, `Learn`), `Refresh` (Changelog), `Collapse the side bar`, `Expand the side bar`, `Light theme`/`Dark theme` | MCP `get_settings` confirms `side_min` and `theme` persistence |
| 6 | **Send File (Local Import)** | `send-file` | `Send file` button -> Windows Open file dialog (`#32770`) for `.mp4`, `.mp3`, and non-media `.txt` rejection | MCP `list_assets` + `ffprobe` (video/audio streams & duration); non-media count unchanged |
| 7 | **Library Workspace** | `library` | `Hide playlists`/`Show playlists`, `All`/`Videos`/`Audios` filters, `Search by name`, inline player (`Play`, `Pause`, timeline `Slider`, `Volume` `Slider`, `Repeat`, `Playback speed`, `Next`, `Previous`, `Fullscreen` + `Esc`), `Copy file path`, `Move to another playlist`, `Change category`, `Edit video`, `Clip actions` (`Save MP3`, `Rename or move`), `Category`, `Name`, `Save`, `More actions` (`New playlist` + `Cancel`, `New category` + `Cancel`, `Import files added to the folder`, `Compress`) | Clipboard file path; MCP `list_assets` + `ffprobe` on extracted `.mp3`; renamed stem on disk |
| 8 | **Playlists & Categories** | `playlists` | `New playlist`, `Artist / folder`, `Playlist inside artist`, `Artist / parent folder` (`None (create as Artist / folder)` + parent pick), `Description`, `Create artist`, `Create playlist`, `Playlist actions` (`Copy folder path`, `New playlist inside` + `Cancel`, `Change cover` via Open dialog, `Download as .zip` via Save dialog, `Edit playlist`, `Remove cover`), `New category`, `Create category`, `Rename or delete category`, `Category:` filter chip | Disk `exports/<parent>/<child>/{video,audio}`; ZIP `PK\x03\x04` signature; MCP `list_vaults` & `list_categories` (confirming playlists never auto-create categories; limit 100) |
| 9 | **Session Delete Guard** | `delete` | Confirms `Delete clip` hidden by default; Settings -> `Account and security` -> `Allow deleting clips`; `Delete clip` (with confirmation modal); `Playlist actions` -> `Delete playlist` + `Also delete the folder from the computer` checkbox; disables guard afterward | MCP `list_assets` (`count=0`) & `list_vaults`; physical file and folder deleted from disk |
| 10 | **Download Studio (Core)** | `download` | Bad/SSRF link (`http://127.0.0.1/...`) -> `Link not recognised` status -> `Clear`; all 11 format chips (`MP4`, `MKV`, `WEBM`, `MOV`, `MP3`, `M4A`, `AAC`, `FLAC`, `WAV`, `OGG`, `OPUS`); video quality chips (`Best available`, `360p`..`1080p`) with explicit size estimates; audio format size estimates; subtitle chips (`No subtitles`, probed tracks); `Download video` & `Download audio` across YouTube, X.com, Reddit, Instagram, TikTok | MCP `list_assets` + `get_history` (`download_completed`) + `ffprobe` video/audio validation |
| 11 | **Download 31 Official Sites Matrix** | `download-all-sites` | All **31 official named sites + HLS/DASH + Web Page (33 targets, 45 URL formats)** — verifies exact UI site recognition badge on every URL variant and executes real downloads + `ffprobe` on every reachable public link (external refusals/geo-blocks tracked under `Site unavailable`) | UI site recognition 45/45; `ffprobe` on every reachable download |
| 12 | **Edit Video Studio** | `edit` | `Recent`, `Search by name...`, video picker card, `Free` framing + canvas crop drag + `Back to the original`, `1:1`, `16:9`, `Original`, `9:16`, start/end timestamps (`00:00`, `00:30`), `Start here`, `End here`, `Watch only the part`, `Watch the whole video`, `Pause preview`, `Name`, `Save clip of <duration>`, `Change video` | MCP `list_assets` + `ffprobe` confirming vertical 9:16 (`width < height`) and trimmed duration (~8 s) |
| 13 | **60 Seconds Reels Splitter** | `split60` | Video picker (>1 min, <=3 h), `Uncheck all`, `Check all`, `Include part 1`/`2`/`3` checkboxes, `Part 1` tile preview, `Base name`, `Create 2 clips` | MCP `list_assets` (exact 2 clips) + `ffprobe` (each `<= 62 s`) |
| 14 | **Activity History & 5-Format Export** | `history` | All 7 filter chips (`Downloads`, `Edits`, `60 seconds`, `Audio`, `Sent files`, `Organisation`, `All`), `Refresh`, `Search history...`, `More actions for <clip>` (`Copy file path`, `Show in the library`), `Edit`, `60 s`/`Cut into 60 s`, deleted-clip row (`no longer in the library`), `Export` dropdown (`TXT`, `CSV`, `JSON`, `XLSX`, `PDF`) via Windows Save dialog | Disk magic bytes verified for all 5 formats (`DoClip`, UTF-8 BOM `Date/Time`, `{`, `PK\x03\x04`, `%PDF-1.4`) |
| 15 | **AI Agents & MCP Server** | `assistants` | All 5 assistant tabs (`Claude Desktop`, `Claude Code`, `Cursor`, `VS Code`, `Other`), `Copy`, `Copy this request`, `Show`/`Hide` tools reference, `Access over HTTP` switch, `Copy the address`, `Copy HTTP setup` | Validated JSON / CLI command on clipboard; live `GET http://127.0.0.1:7337/health` (`status=ok`, `server=doclip-mcp`) |
| 16 | **Settings (All Sections)** | `settings` | `Appearance & Display` (`Light`/`Dark`, all 6 accents `Blue`/`Red`/`Orange`/`Black/white`/`Purple`/`Green (default)`, `Text size` `80%`/`100%`/`120%`, `Full screen`, `Language` `English`/`Português`/`Español`), `Account and security` (`Auto-logout`: `5 minutes`/`15 minutes`/`30 minutes`/`1 hour`/`Never`), `Folders and tools` (`Check again`, `Copy file path`, `Account cookies`), `Updates` (`Automatic updates`, `Check now`), `Automatic error reports` toggle | MCP `get_settings` asserts every preference persists to SQLite; clipboard verified |
| 17 | **Floating Mini-Player** | `mini-player` | Start video in Library -> navigate to Settings & History -> verify floating `Open` and `Fullscreen` buttons + scroll clearance -> `Fullscreen` + `Esc` -> `Open` returns to Library -> navigate to Download -> `Close` mini-player | UIA verification across screens without crashing or blocking scrolling |
| 18 | **Responsive Window Sizes** | `sizes` | `1024x600`, `1280x720`, `1366x768`, `1920x1080` across both `Dark` & `Light` themes at `80%` and `120%` text zoom (16 viewport permutations) | Zero interactive controls clipped horizontally or above viewport |

---

## 2. Whole-Task Human Workflows (4 End-to-End Scenarios)

| # | Workflow ID | Human Story Verified | Proof |
| ---: | :--- | :--- | :--- |
| 19 | `mini-short` | Import/prepare 20 s clip -> Edit Video -> 9:16 vertical crop + trim -> save -> find in Library | MCP `list_assets` + `ffprobe` (`width < height`) + Library UI search |
| 20 | `mini-reels` | Split 150 s video into 3× 60 s Reels -> rename one part -> move to `mini_reels_dest` playlist | MCP `list_assets` confirms `title == mini_reel_hero` & `vault_name == mini_reels_dest` |
| 21 | `mini-music` | Create `mini_music_mix` artist folder -> set 512×512 PNG cover -> import MP3 via Send file | MCP `list_vaults` (`cover_image_path` set) + `list_assets` (`format == mp3`) |
| 22 | `mini-assistant` | Execute MCP `create_vault` + `upload_local_media` + `rename_or_move_asset` while Desktop window stays open -> confirm UI renders changes immediately | Live Desktop UI displays `mcp_assistant_box` and `mcp_vertical_live` |

---

## 3. All 31 Official Sites + HLS/DASH + Web Page Matrix (`download-all-sites`)

| # | Official Site | URL Formats Exercised in RPA |
| ---: | :--- | :--- |
| 1 | **YouTube** | `youtube.com/watch?v=...`, `youtu.be/...`, `youtube.com/shorts/...`, `music.youtube.com/watch?v=...` |
| 2 | **Instagram** | `instagram.com/p/...`, `instagram.com/reel/...` |
| 3 | **Facebook** | `facebook.com/watch/?v=...`, `fb.watch/...` |
| 4 | **X.com** | `x.com/.../status/...`, `twitter.com/.../status/...` |
| 5 | **Threads** | `threads.net/@.../post/...`, `threads.com/@.../post/...` |
| 6 | **Bluesky** | `bsky.app/profile/.../post/...` |
| 7 | **TikTok** | `tiktok.com/@.../video/...`, `vm.tiktok.com/...` |
| 8 | **Reddit** | `v.redd.it/.../HLSPlaylist.m3u8`, `reddit.com/r/.../comments/...` |
| 9 | **Tumblr** | `tumblr.com/...` |
| 10 | **Pinterest** | `pinterest.com/pin/...`, `pin.it/...` |
| 11 | **Imgur** | `imgur.com/gallery/...` |
| 12 | **Vimeo** | `vimeo.com/...` |
| 13 | **Dailymotion** | `dailymotion.com/video/...`, `dai.ly/...` |
| 14 | **Twitch** | `twitch.tv/videos/...` |
| 15 | **Kick** | `kick.com/.../clips/...` |
| 16 | **Rumble** | `rumble.com/v...` |
| 17 | **Odysee** | `odysee.com/@.../...` |
| 18 | **PeerTube** | `framatube.org/w/...` |
| 19 | **VK** | `vk.com/video...`, `vkvideo.ru/video...` |
| 20 | **Bilibili** | `bilibili.com/video/BV...` |
| 21 | **Douyin** | `douyin.com/video/...` |
| 22 | **Xiaohongshu** | `xiaohongshu.com/explore/...` |
| 23 | **Weibo** | `weibo.com/tv/show/...` |
| 24 | **Kuaishou** | `kuaishou.com/short-video/...` |
| 25 | **Loom** | `loom.com/share/...` |
| 26 | **TED** | `ted.com/talks/...` |
| 27 | **Internet Archive** | `archive.org/details/...` |
| 28 | **SoundCloud** | `soundcloud.com/...` |
| 29 | **Mixcloud** | `mixcloud.com/...` |
| 30 | **Bandcamp** | `*.bandcamp.com/track/...` |
| 31 | **Streamable** | `streamable.com/...` |
| 32 | **HLS / DASH** | `https://.../playlist.m3u8` |
| 33 | **Web Page** | Public `https://` video page / direct media page |

---

## 4. MCP Server Coverage (29 Tools & 4 Live Resources)

Verified by `desktop/tests/mcp_test.rs`, `desktop/tests/playlist_jobs_test.rs`, `desktop/tests/desktop_test.rs`, and live RPA (`mini-assistant` + `assistants`):

- **Resources (4/4):** `doclip://snapshot`, `doclip://history`, `doclip://settings`, `doclip://stats`.
- **Playlists / Vaults (7/7):** `list_vaults`, `create_vault`, `rename_vault`, `move_all_assets_between_vaults`, `delete_vault`, `set_playlist_cover`, `clear_playlist_cover`.
- **Categories (5/5):** `list_categories`, `create_category`, `rename_category`, `move_all_assets_between_categories`, `delete_category`.
- **Assets & Media Pipeline (10/10):** `list_assets`, `upload_local_media`, `compress_media`, `probe_media_url` (with `available_qualities` & `estimated_audio_sizes`), `download_media`, `extract_audio_mp3`, `edit_video`, `split_video_60s`, `rename_or_move_asset`, `delete_asset`.
- **Batch Playlists & Channels (4/4):** `list_playlist`, `download_playlist`, `get_download_job`, `cancel_download_job`.
- **History & Settings (3/3):** `get_history`, `get_settings`, `update_settings`.

---

## 5. `doclip` CLI Command Matrix

Verified by `desktop/tests/cli_test.rs`, `desktop/src/cli/args.rs` unit tests, and `packaging/windows/test-installer.ps1`:

- `doclip version` / `--version`, `doclip sites` (31 named / 33 remote targets), `doclip tools`, `doclip stats`
- `doclip info <url|file>` (including quality & audio size estimates), `doclip formats <url>`
- `doclip get <url>...` (video/audio/subtitles/section/SponsorBlock/rate/proxy/cookies), `doclip batch list` / `batch get`
- `doclip edit` (trim + crop), `doclip split60` (60-second Reels), `doclip audio` (honoring `--name`, `--playlist`, `--category`), `doclip gif` (GIF89a), `doclip compress`
- `doclip import`, `doclip list`, `doclip asset show|rename|move|delete`
- `doclip playlist list|create|rename|move-all|cover|export (.zip/.rar)|delete`
- `doclip category list|create|rename|move-all|delete` (max 100, never auto-created by playlists)
- `doclip history` (`--export txt|csv|json|xlsx|pdf`), `doclip settings`, `doclip mcp`

---

## 6. Documented Exclusions (Intentionally Not Triggered During Automated QA)

| Control / Feature | Reason Excluded |
| :--- | :--- |
| `Open folder`, `Open in another player`, `Open on GitHub` | Spawns external Windows Explorer / default OS player / web browser outside DoClip's window and steals desktop focus |
| `Paste the token`, `Test` (Error reports) | Never configures a live GitHub token during automated QA so no external issues are filed by the app |
| In-app self-upgrade install & restart | RPA launches with `--no-auto-upgrade` so the binary under test is never replaced mid-run |
| Private / login-gated platform links | Automated QA never uses personal accounts or browser cookies |
| `Copied all 5 codes` | Passive post-click disabled state of `Copy the codes` |
