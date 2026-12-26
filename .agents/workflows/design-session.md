---
description: Workflow for designing DoClip screens in FigCraft and getting approval before implementing them.
---

# Workflow: Design Session (FigCraft)

1. **Activate:** read `.agents/rules/figcraft-design.md` and `.agents/skills/figcraft-mcp/SKILL.md`.
2. **Look at the current screen:** the renders in `design/v2/` and the UI code, so the mockup covers every existing action.
3. **Generate:** change the screen builders in `design/v2/` (`desktop.py`, `mobile.py`, tokens in `ds.py`), then run `build_screens.py check`, `main` and `monitors`.
4. **Review your own output:** open every PNG and fix overlaps, clipped text and missing states.
5. **Ask for approval:** give the user the absolute folder path, list what is new compared with the current app, and wait for an explicit yes.
6. **Implement:** `shared/` first, then desktop, web and mobile, keeping the approved layout.
7. **Record:** note the round in `design/README.md`.
