# DoClip QA robot (`rpa/`)

A Windows program that uses the DoClip desktop app like a person doing QA: it finds buttons and fields by what they
say (UI Automation), clicks them with the real mouse, types with the real keyboard, and checks that the app answered.
The proof of every change is read back from outside the screen: through the MCP server of the app
(`doclip-desktop.exe --mcp --db <run>`), from the files on disk, or with `ffprobe`. It is run by hand; CI never builds
or runs it.

## Run

```powershell
.\rpa\run.ps1                          # the window: pick the screens and press EXECUTAR
.\rpa\run.ps1 run                      # every scenario + whole-task workflows from the terminal
.\rpa\run.ps1 run --only download,edit # some of them (ids from `list`)
.\rpa\run.ps1 run --only mini-short,mini-reels,mini-music,mini-assistant
.\rpa\run.ps1 run --background         # the mouse does not move; you can keep working
.\rpa\run.ps1 run --background --open-issues  # file deduplicated GitHub issues for failures via `gh`
.\rpa\run.ps1 report-issues rpa\logs\<run>    # file GitHub issues from an existing run's issues.json
.\rpa\run.ps1 list
.\rpa\run.ps1 inspect page:settings
```

`run.ps1` builds a debug build of `desktop/` and a release build of the robot sequentially (`-j 1`). You need the Rust
toolchain of the repository and FFmpeg/FFprobe on `PATH` (and `yt-dlp` on `PATH` for live download links).

**Stop at any time** with `PARAR`, `Ctrl+Shift+F`, or the mouse in the top-left corner of the screen.

While the real mouse is in use, leave the computer alone and the screen unlocked. The robot refuses to click or type
when another window is in front of the app or covers the point it is about to click.

## What it does to your machine

- Every run creates its own sandbox under `%TEMP%\doclip-rpa\<stamp>\` with its own SQLite database (`--db`),
  `exports/`, and `uploads/`. The repository's `exports/`, `uploads/`, `shared/doclip.sqlite`, `C:\DoClip`, and any
  already open DoClip instance are never touched.
- Always launches DoClip with `--no-auto-upgrade` and without any error-report GitHub token.
- Synthetic test media is generated locally with FFmpeg: a 20 s video, a 150 s video for 60 Seconds, a vertical 9:16
  video, an MP3 audio file, a 512x512 square PNG cover, and a non-media text file.
- It overwrites the clipboard (backup codes, TOTP secret, copied paths, MCP configs) and opens Windows file dialogs.
- Reports stay in `rpa/logs/<run>/`: `report.html`, `report.md`, `report.json` (with UIA control coverage and separate
  tracking of unavailable remote sites), `issues.json` (sanitized, fingerprinted GitHub issue drafts), `app.log`,
  `diagnostics.jsonl`, and a `.bmp` picture of the window for each failure.

## Scenarios & Auditable Checklist

See [`CHECKLIST.md`](./CHECKLIST.md) for the complete auditable mapping of every screen, button, input, menu, workflow,
all 31 official download sites (+ HLS/DASH + Web Page), all 29 MCP tools & 4 live resources, and every `doclip` CLI
command to its automated QA proof.

- **18 screen scenarios** in `src/scenarios/`:
    - Auth (`auth.rs`): `first-run`, `sign-in`, `recovery`, `two-factor`
    - Navigation & layout (`navigation.rs`): `sidebar`, `mini-player`, `sizes`
    - Library & management (`library.rs`): `library`, `playlists`, `delete`, `send-file`
    - Media studio (`media.rs`): `download`, `download-all-sites` (31 official sites + HLS/DASH + Web Page + multi-link formats), `edit`, `split60`
    - System (`system.rs`): `history`, `assistants`, `settings`
- **4 whole-task human workflows** in `src/scenarios/workflows.rs`: `mini-short`, `mini-reels`, `mini-music`, and
  `mini-assistant`.

Remote download links use only CC BY Blender Foundation videos and short public links from Plan 034. When a remote site
refuses a connection or blocks the host IP, the report records it under **Site unavailable** separately from DoClip
failures.

## Not covered

- **In-app self-update install & restart**: runs always pass `--no-auto-upgrade` so the binary under test is never
  replaced mid-run.
- **Live GitHub error-report token submission**: runs never configure a GitHub token so no external issues are filed by
  the app itself during QA.
- **External OS player & Windows Explorer launch verification**: clicking "Open folder" or "Open in another player"
  spawns Windows Explorer or the default media app outside DoClip's window; those are excluded so they do not steal
  focus during a run.
- **Private or cookie-gated platform links**: the robot never uses personal accounts or browser cookies.

## When a screen changes

Print what the robot sees and repair the step:

```powershell
.\rpa\run.ps1 inspect page:settings "click:Check now"
```

A control with no accessible name cannot be found reliably. In `desktop/src/ui/`, give every interactive `div` a role
and label with `.role(Role::Button).aria_label(...)`, every button or icon button an `.accessibility_label(...)`, and
every `Input` a `.placeholder(...)` or `.accessibility_label(...)`.
