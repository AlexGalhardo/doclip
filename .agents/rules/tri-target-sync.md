---
description: Tri-target parity rules across desktop/, web/, and mobile/.
---

# Rule: Tri-Target Parity (`desktop/`, `web/`, `mobile/`)

1. **Shared core first:** Implement domain logic, validation, auth, i18n, SQLite queries, and media pipelines once inside `shared/` and consume them from `desktop/`, `web/`, and `mobile/`.
2. **Synced migrations & branding:**
    - `desktop/database/migrations/*`, `web/database/migrations/*`, and `mobile/database/migrations/*` must stay byte-for-byte identical.
    - `desktop/assets/logo.png`, `mobile/assets/logo.png`, `mobile/android/res/drawable/doclip.png`, and `web/public/logo.png` must stay synchronized with `assets/logo.png`.
3. **Feature parity:** Any new page, filter, category/vault rule, setting, or modal must be reflected consistently across Desktop (GPUI Kit), Web (React + Inertia + Tailwind CSS v4), and Mobile (Slint Kit).
4. **Mandatory UI <-> FigCraft (`design/v2/`) sync:** Whenever any UI is added or modified across `desktop/`, `web/`, or `mobile/`, update the FigCraft generator scripts in `design/v2/` and regenerate `.figcraft` + PNG renders (`build_screens.py check`, `main`, `monitors`, `overview.py`, plus `design/v2/README.md`) in the **same delivery/PR** so `design/` is never stale (`.agents/rules/figcraft-design.md`).
5. **Synchronized releases:** Always compile and publish all 3 targets together using `build-all-release.bat --publish` so every artifact carries the same `DOCLIP_BUILD_STAMP`.
