---
description: Tri-target parity rules across desktop/, web/, and mobile/.
---

# Rule: Tri-Target Parity (`desktop/`, `web/`, `mobile/`)

1. **Shared core first:** Implement domain logic, validation, auth, i18n, SQLite queries, and media pipelines once inside `shared/` and consume them from `desktop/`, `web/`, and `mobile/`.
2. **Synced migrations & branding:**
    - `desktop/database/migrations/*`, `web/database/migrations/*`, and `mobile/database/migrations/*` must stay byte-for-byte identical.
    - `desktop/assets/logo.png`, `mobile/assets/logo.png`, `mobile/android/res/drawable/memevault.png`, and `web/public/logo.png` must stay synchronized with `assets/logo.png`.
3. **Feature parity:** Any new page, filter, category/vault rule, setting, or modal must be reflected consistently across Desktop (GPUI Kit), Web (React + Inertia + Tailwind CSS v4), and Mobile (Slint Kit).
4. **Synchronized releases:** Always compile and publish all 3 targets together using `build-all-release.bat --publish` so every artifact carries the same `MEMEVAULT_BUILD_STAMP`.
