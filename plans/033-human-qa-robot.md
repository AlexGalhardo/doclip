# 033 — QA robot that uses DoClip like a person

- Priority: P1 (asked by the owner on 2026-12-27). Effort: L. Risk: LOW (a tool of its own; CI never builds or runs it).
- Depends on: 028 (new desktop screens), 018 and 032 (sign-in), 031 and 034 (what it downloads). Start it from the release branch
  after those are in.
- Model to follow: `rpa/` of the owner's project Stuarty (`C:/dev/stuarty/rpa`, public at
  `https://github.com/AlexGalhardo/stuarty/tree/main/rpa`). Read all of it first. Same structure, same commands, same report; copy what is generic
  (`driver.rs`, `win32.rs`, `report.rs`, `issues.rs`, `totp.rs`, `gui.rs`, `inspect.rs`, most of `runner.rs`) and write what is about DoClip.

## What it is

`rpa/`, a Windows program with a `[workspace]` of its own, that opens the desktop app, finds buttons and fields by what they say (UI
Automation), clicks with the real mouse, types with the real keyboard, and checks that the app answered. The proof of every change is read back
from outside the screen: through the MCP server of the app (`doclip-desktop.exe --mcp --db <run>`), from the file on disk, or with `ffprobe`.

```powershell
.\rpa\run.ps1                          # the window: pick the screens and press EXECUTAR
.\rpa\run.ps1 run                      # everything, real mouse and keyboard
.\rpa\run.ps1 run --only download,edit
.\rpa\run.ps1 run --background         # the mouse does not move
.\rpa\run.ps1 run --background --open-issues
.\rpa\run.ps1 report-issues rpa\logs\<run>
.\rpa\run.ps1 list
.\rpa\run.ps1 inspect page:settings
```

The dependencies of `rpa/Cargo.toml` are the ones of Stuarty, with the same exact versions (approved by the owner with this request). None goes into
`desktop/`, `web/` or `mobile/`.

## Sandbox

- Each run has its own folder under `%TEMP%\doclip-rpa\<stamp>` with a new database (`--db`), its own `exports/` and `uploads/`. Never the repository's
  `exports/`, `uploads/` or `shared/doclip.sqlite`, never `C:/DoClip`, never a DoClip that was already open.
- Test files are made with FFmpeg (test pattern and tone): a 20 s video, a 150 s video for 60 Seconds, a vertical one, an MP3, a square picture for a cover, a
  file that is not a video.
- Always `--no-auto-upgrade`; error reports go nowhere (no token).
- The robot refuses to click when another window covers the point, and stops with `PARAR`, `Ctrl+Shift+F` or the mouse in the top-left corner.

## Scenarios

| Id | What a person does | Proof |
| :--- | :--- | :--- |
| `first-run` | New database: creates the account, sees the password rules, copies the 5 codes, enters | `get_settings`; no `alex` account |
| `sign-in` | Wrong password, right password, remember, theme button, sign out from the sidebar | the screen; the wait after 5 failures |
| `recovery` | Forgot the password, one backup code, new password; the same code again is refused | signs in with the new one only |
| `two-factor` | Turns it on with a real TOTP code, signs in with it, turns it off | the screen |
| `sidebar` | Every entry, collapse and expand, theme on and off, version text | `get_settings` |
| `library` | Play, next, previous, volume, speed, full screen, search, the 3 filters, sorting, every "..." entry, pencil, copy source and path, Save MP3, Compress | `list_assets`, `ffprobe` |
| `playlists` | New, inside another, cover, rename, move all, delete with each choice; categories the same | `list_vaults`, `list_categories`, folders on disk |
| `delete` | Nothing can be deleted before the switch; then a clip and a playlist | files on disk |
| `send-file` | Imports a video, an MP3 and a file that is not media | `list_assets` |
| `download` | One short public link of each site (list below), MP4 and MP3; a bad link; Clear | file, `ffprobe`, `get_history` |
| `edit` | The 5 framings, drag the crop box and the handles, "Start here", "End here", preview, save, change video | size and length by `ffprobe` |
| `split60` | Uncheck parts, play one, base name, create | number and length of the files |
| `history` | Each filter, search, open the clip, "..." entries, an entry whose file is gone | the screen |
| `assistants` | Each assistant, each Copy, HTTP on and off | the clipboard is valid JSON; `GET /health` |
| `settings` | Every row: theme, 6 colours, text size, 3 languages, full screen, auto-logout, folders, tools, updates, reports | `get_settings`; the texts change language |
| `mini-player` | Keeps playing on other screens; Open, Full screen, close; the panels still scroll to the end | the screen |
| `sizes` | 1024x600, 1280x720, 1366x768, 1920x1080, both themes, 80 % and 120 %: no control outside the window | rectangles of the UIA tree |

And whole tasks, as a person does them: `mini-short` (download, cut 20 s in 9:16, save, find it in the library), `mini-reels` (long video into parts, rename one, move them),
`mini-music` (MP3 downloads into a playlist with a cover), `mini-assistant` (the same work through MCP while the window is open, and the window shows it).

Links: only films of the Blender Foundation (CC BY) and the list that plan 034 keeps for its site check. A site that refuses the connection is reported as "site
unavailable", apart from the failures of the app.

## Coverage

The report says which controls of each screen the robot saw and used, as in Stuarty, and lists the ones never used. Goal: every enabled control of every screen used at least once,
or listed in `rpa/README.md` under "Not covered" with the reason.

## Changes in the app

Only names: a control that has none gets `.accessibility_label(...)` or `.aria_label(...)`. A defect found by the robot is reported, not worked around in the scenario.

## Report

`rpa/logs/<run>/`: `report.html`, `report.md`, `report.json`, `issues.json` (without personal paths), `diagnostics.jsonl`, a picture of the window for each failure. `rpa/logs` and
`rpa/target` are ignored by git.

## STOP and report

- The UIA tree of the app lacks a whole kind of control and it cannot be named in one line.
- The run needs a personal account of any site.

## Done when

`run --background` and `run` end with every scenario passed or a reported defect; `cargo fmt --check` and `cargo clippy -- -D warnings` pass in `rpa/`; `rpa/README.md` follows the one of Stuarty; `AGENTS.md`
and `docs/testing-and-debugging.md` point to it.
