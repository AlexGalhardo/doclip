---
description: Rules for designing DoClip screens with the FigCraft MCP before implementing them.
---

# Rule: Design First with FigCraft (`design/`)

1. **Mockup before UI changes:** when a change moves or adds anything visible and a picture would make the target clearer, build it in FigCraft first and use it as the implementation guide. Always keep the files in `design/` as history, never delete earlier rounds.
2. **Approval:** wait for an explicit yes before coding whenever the user asked to approve those screens; other guide mockups do not block the work.
3. **Versioned folder per design round:** `design/<topic-or-release>/` holds the editable `.figcraft`, one PNG per screen, and the script that generated them (`build_screens.py`). Regenerate from the script; do not hand-edit the outputs.
4. **Target sizes:**
   - Desktop/Web: the user's monitor, `2560x1080` (21:9, work area `2560x1032`), with the ultrawide rules (sidebar +25%, 120% base font).
   - Android: `412x915` dp (Galaxy S20 FE).
5. **Tri-target:** every redesigned screen needs a desktop/web frame and a mobile frame.
6. **MCP scope:** run `figcraft-cli mcp --headless` with both automation roots set to `design/`. Do not widen the roots.
7. **Permissions belong to the user:** never turn on ArtCraft Launcher or FigCraft AI-agent switches, and never open `figcraft.exe --control <port>` without the user's explicit authorization for that session. The headless CLI MCP needs neither.
8. **Placeholder data only:** mockups use invented titles and gradient thumbnails, never the user's real media, URLs, or account data.
