---
description: Workflow for designing DoClip screens in FigCraft and keeping design/ permanently synchronized with every UI change.
---

# Workflow: Design Session (FigCraft)

**Mandatory Sync Rule:** **Changed visible UI that is not yet reflected in `design/v2/`? Update only the affected screens in `design/v2/` with FigCraft in the same delivery/PR.** Do **not** touch `design/` for non-UI changes, and do **not** recreate untouched screens from scratch.

1. **Activate:** read `.agents/rules/figcraft-design.md` and `.agents/skills/figcraft-mcp/SKILL.md`.
2. **Look at the current screen:** inspect the renders in `design/v2/` and the UI code across `desktop/`, `web/`, and `mobile/`, so the mockup covers every existing and new action.
3. **Generate:** update the screen builders in `design/v2/` (`desktop.py`, `mobile.py`, tokens in `ds.py`, etc.), then regenerate via headless FigCraft MCP:
   - `python design/v2/build_screens.py check`
   - `python design/v2/build_screens.py main`
   - `python design/v2/build_screens.py monitors`
   - `python design/v2/overview.py`
4. **Review your own output:** open every updated PNG and fix overlaps, clipped text, and missing states.
5. **Ask for approval (when required):** for redesigns or whenever the user asked for approval before coding, give the user the absolute folder path, list what is new compared with the current app, and wait for an explicit yes.
6. **Implement:** `shared/` first, then `desktop/`, `web/`, and `mobile/`, keeping the approved layout. If implementation introduces any additional UI adjustment, re-run step 3 so `design/v2/` matches the final shipped UI byte-for-byte.
7. **Record & Sync:** update `design/v2/README.md` (and `design/README.md` for new rounds/generations), and update `site/` screenshots/copy and `README.md` whenever user-facing screens or capabilities changed.
