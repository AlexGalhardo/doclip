---
name: add-feature-tri-target
description: Implements new screens, filters, categories, actions, or SQLite migrations while keeping full parity across desktop/, web/, and mobile/.
---

# Skill: Add Feature with Tri-Target Parity

Follow this checklist whenever adding or updating a user-facing feature in MemeVault:

1. **Domain & Store (`shared/`):**
   - Add pure types, validation rules, and unit tests to `shared/domain.rs`.
   - Add or update translation keys in `shared/i18n.rs` (English default, Português, Español) and `web/resources/js/i18n.ts`.
   - Add SQLite queries or preference keys in `shared/store.rs`.
   - If a new SQLite migration is required, create it in `desktop/database/migrations/` and copy it byte-for-byte to `web/database/migrations/` and `mobile/database/migrations/`.
2. **Desktop (`desktop/`):**
   - Expose backend methods in `desktop/src/services/backend.rs`.
   - Wire GPUI Kit UI in `desktop/src/ui/`. Use top-right floating `Notification` toasts (never fixed inline alert banners), hide Delete controls unless `session_delete_enabled == true`, and keep Light theme text pure black.
3. **Web (`web/`):**
   - Expose REST API endpoints in `web/src/routes/api.rs` and `web/src/http/handlers/api.rs`.
   - Update React/TypeScript pages in `web/resources/js/Pages/` and `web/resources/js/components/`, then run `bun run build`.
4. **Mobile (`mobile/`):**
   - Update `mobile/ui/app.slint` and `mobile/src/mobile.rs` with matching controls, callbacks, and validations.
5. **Verify sequentially (`-j 1`, 0 warnings):**
   - Run `cargo fmt`, `cargo clippy -j 1 --all-targets -- -D warnings`, and `cargo test -j 1` across `web/` -> `desktop/` -> `mobile/`.
