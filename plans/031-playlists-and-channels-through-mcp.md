# 031 — Download whole playlists and channels through MCP, in parallel

- Priority: P1 (asked by the owner on 2026-12-27, for v0.17.0). Effort: L. Risk: MED.
- Written against `advisor/core` at the commit that follows `1f77fcd`. Lane: `C:/dev/doclip-wt/core`.
- Surfaces: `shared/` and the desktop MCP server. The web app and Android have no MCP server; they only have to keep compiling.

## Why

An assistant can only download one link per call today, waits the whole download inside that call, and
cannot see what a playlist or a channel holds. The owner wants to say "download every playlist of this
channel" and get: one parent folder with the name of the channel, one subfolder per playlist, MP3 files
already compressed, downloaded in parallel with all the cores of the computer.

The practical test of the release is `https://www.youtube.com/@TwoStepsFromHell-Official/playlists`: 36
playlists. **The executor never downloads it**: the reviewer runs that test.

## What exists (read it before you start)

- `shared/media.rs`
  - `download_from_platform_with_progress(tools, req, prefetched_probe, on_progress)`: one clip. A
    `prefetched_probe` skips the metadata request, which a listing makes possible.
  - MP3 is encoded twice: `-x --audio-format mp3 --audio-quality 0`, then `compress_media_in_place` encodes
    it again with `-q:a 5`. Slower, and it loses quality twice.
  - `compress_media_in_place` names its temporary file with the clock in milliseconds only
    (`.doclip_cmp_{ts}.mp3`): **two jobs in one folder can write the same file**. `new_poster_path` in the
    same file shows the pattern that is safe (clock + process-wide counter).
  - `retry_on_http_403`, `format_ytdlp_error`, `new_hidden_command`, `YTDLP_UTF8_OUTPUT`, `apply_ytdlp_auth_args`.
- `shared/store.rs`: `create_vault_in_parent` (2 levels at most, `snake_case` names, and it creates a
  category for each folder), `ensure_category_for_vault` (at most `MAX_CATEGORIES` = 20 in the library),
  `first_free_asset_name(stem, dir, ext)`, `create_asset_with_compressed`. Asset names are unique in the
  whole library, 4 to 128 characters. `media::import_stem` repairs a title that is too short ("Sun").
- `desktop/src/services/backend.rs`: `download_media_with_progress` (one clip, blocking), `save_output`.
- `desktop/src/services/mcp.rs`: `tool_specs()`, `execute_tool()`, `refuse_unknown_arguments`, the stdio loop
  and `McpHttpServer`. A tool call blocks its connection, and clients give up on calls of a minute or more.

## Behaviour

### 1. One encoding for MP3 downloads
`--audio-quality 5` in the download itself and no second pass, with `compressed: true`. The exception: a
source that already is MP3 is not converted by yt-dlp, so when the file has more than 200 kbit/s on
average, compress it as today. Videos do not change. Same for the single download of the three apps.

### 2. Safe temporary names
`compress_media_in_place` gets clock + counter. Search `shared/` and `desktop/src/services` for other names made
of the clock alone that two parallel jobs could share, and correct those as well.

### 3. Listing: `media::list_collection(tools, url)`
Runs `yt-dlp --flat-playlist -J` and returns `{ title, owner, kind, items }`, where `kind` is `playlist` (its
items are videos: id, url, title, duration, whether it is live) or `playlists` (its items are playlists: title, url).
- Tell them apart by the entries, not by the address: entries of a `/playlists` page have
  `"ie_key": "YoutubeTab"`. A plain channel link (`/@name`) gives tabs (Videos, Shorts, Live): treat each tab
  as one playlist.
- Entries without a title, private (`[Private video]`) and deleted (`[Deleted video]`) are counted as unavailable.
- Only YouTube in this plan: validate the address with `MediaPlatform::YouTube.validate_url` and refuse others
  with a clear message. The address always goes after `--`.
- A listing has an upper limit of 5,000 videos in one job; above it, refuse and say to ask for fewer playlists.

### 4. The job: new `desktop/src/services/playlist_jobs.rs`
`start(backend, request) -> job id` returns at once and works in threads of its own.

- Folders: parent = `parent_name` or the owner of the listing; one subfolder per playlist, with the original
  title in the description. Reuse folders that already exist, so that a repeated request continues instead of failing.
  A single playlist also goes in `<owner>/<playlist>`.
- Categories: **no category per playlist** (36 playlists would fill the 20 of the library). One for the parent, given
  to every clip, or the `category_id` of the request. When the library has 20 already, go on without one.
  Folder creation needs a way to skip the automatic category; do not change it for the other callers.
- Parallelism: `std::thread::available_parallelism()` workers for MP3 (each is one download and one single-threaded
  encoding); a quarter of that, at least 1, for MP4, whose encoder already uses many threads. `parallel` in the request may
  lower or raise it, between 1 and that maximum. Workers take the next video from one shared queue
  of all playlists, so no core waits for the end of a playlist.
- When the site refuses for too many requests (HTTP 429, "Sign in to confirm you're not a bot", and the 403 that
  already has retries), halve the number of active workers, down to 1, wait 30 s, 60 s, 120 s, and try that video again at
  most 3 times. Raise it again by one after 20 successes. Never stop the whole job for one video.
- Names: `import_stem` of the title, then `first_free_asset_name`. Two workers must not get the same name: reserve
  it under one lock held only while choosing, never while downloading.
- Continue: a video already in that folder in that format (same video id in `source_url`) is skipped. Compare ids,
  not whole addresses (`youtu.be/ID`, `watch?v=ID&list=...`).
- A video that is in two playlists is downloaded once and copied into the second folder (its name gets `_2`). The same
  when another folder of the library already has it in that format and its file exists.
- `cancel` stops taking new videos and lets the ones in progress finish. The end of stdin in the stdio server does the same
  and waits for them, so that no half file stays behind.
- One job at a time per process; a second `start` is refused with the id of the running one. Keep the last 20 finished.

### 5. Tools
| Tool | Arguments | Result |
| :--- | :--- | :--- |
| `list_playlist` | `url` | title, owner, kind, items (at most 200 in the reply, with the real count) |
| `download_playlist` | `url`, `format` (`mp3` default, `mp4`), `parent_name`?, `category_id`?, `parallel`? | job id, parent folder name, workers |
| `get_download_job` | `job_id`? (the latest), `wait_secs`? (0–50) | state, playlists and videos: total, done, skipped, copied, failed, unavailable; current names; each failure with title, address and reason (at most 50); bytes; seconds elapsed |
| `cancel_download_job` | `job_id`? | state |

`wait_secs` returns early when the job ends. The descriptions must tell an assistant the whole path in one
reading: start, then call `get_download_job` with `wait_secs: 45` until `state` is `finished`, then report the failures; and that repeating
the same request continues what is missing.

### 6. Texts and docs
- `docs/mcp-server.md`: the four tools, one example conversation, what continues and what does not.
- Every place that says how many tools there are (search the repository for the current number next to "tools"/"ferramentas").
- Assistants screen of the desktop: one more request to copy, in the three languages: "Download every playlist of this channel as MP3".

## Tests
Look at how the tests of `shared/` and `desktop/tests` stand in for `yt-dlp` and `ffmpeg` and do the same; no test uses the network. Cover:
the three listing shapes (channel page, playlist, channel tabs) from small JSON fixtures, private and deleted entries; two compressions at the same instant get
two names; folders reused; no category per playlist, and a library with 20 categories; a repeated job skips; the same video in two playlists is downloaded
once; one failing video does not stop the job; the reduction after a 429; cancel; the four tools through `handle_jsonrpc_request`, including unknown arguments; an MP3
download encodes once.

## Real check by the executor
With the debug build, over stdio JSON-RPC, in a new folder under the scratchpad (never `C:/DoClip`, never the repository's `exports/` or `shared/`): one small public
playlist of the Blender Foundation (CC BY), MP3, at most 5 videos. Then the same request again: everything skipped. Report times and sizes.

## STOP and report
- A new dependency looks necessary.
- The store cannot take writes from many threads without errors (`database is locked`) after a busy timeout.
- Something needs a change of the database schema.

## Done when
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass in `desktop/`, `web/` and `mobile/` (the last two compile `shared/`), and the real check worked.

## Left out
A playlist link in the Download screens of the three apps, automatic covers for the playlists, other sites. After this plan the pieces in `shared/` allow them.
