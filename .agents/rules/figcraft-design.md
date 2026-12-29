---
description: Rules for designing DoClip screens with the FigCraft MCP before implementing them.
---

# Rule: Design First with FigCraft (`design/`)

1. **Mockup before UI changes:** when a change moves or adds anything visible and a picture would make the target clearer, build it in FigCraft first and use it as the implementation guide. Always keep the files in `design/` as history, never delete earlier rounds.
2. **Approval:** wait for an explicit yes before coding whenever the user asked to approve those screens; other guide mockups do not block the work.
3. **Two folders, all versioned:** `design/v2/` is the current interface and `design/legacy/` keeps every earlier round. Both go to GitHub in full: the editable `.figcraft`, the renders and the scripts that generated them. Regenerate from the scripts; do not hand-edit the outputs. A new generation gets its own folder, and the one it replaces moves to `legacy/`.
4. **Target sizes:**
   - Desktop/Web: the user's monitor, `2560x1080` (21:9, work area `2560x1032`), with the ultrawide rules (sidebar +25%, 120% base font).
   - Android: `412x915` dp (Galaxy S20 FE).
5. **Tri-target:** every redesigned screen needs a desktop/web frame and a mobile frame.
6. **MCP scope:** run `figcraft-cli mcp --headless` with both automation roots set to `design/`. Do not widen the roots.
7. **Permissions belong to the user:** never turn on ArtCraft Launcher or FigCraft AI-agent switches, and never open `figcraft.exe --control <port>` without the user's explicit authorization for that session. The headless CLI MCP needs neither.
8. **Placeholder data only:** mockups use invented titles and gradient thumbnails, never the user's real media, URLs, or account data.
9. **Incremental sync of `design/v2/` only when undocumented UI changes occur:** update `design/v2/` via FigCraft **only** when a delivery adds or changes visible UI elements that are not yet documented in `design/v2/` (skip `design/` completely for backend, CLI, docs, test, or dependency-only changes). Update only the affected screen builders rather than rebuilding every screen from scratch, run `python build_screens.py check` plus the affected renders, inspect the updated PNGs, and note the delta in `design/v2/README.md`.
