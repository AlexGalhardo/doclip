---
description: Core product and domain invariants for DoClip.
---

# Rule: DoClip Domain Invariants

1. **Authentication:** No account comes with the app (PBKDF2-HMAC-SHA256 via `ring`). A new database asks to create the first one, which is an administrator. Never seed, delete or lock an account; databases from before 0.17 keep theirs, and `OLD_PUBLIC_PASSWORD` (`shared/auth.rs`) is refused from other computers.
2. **Shared SQLite Database:** Default database path is `<project>/shared/doclip.sqlite`, shared by Desktop, Web, and local Mobile previews.
3. **Vault Folders (`exports/`):**
    - All vaults live strictly under `exports/` with lowercase ASCII `snake_case` names and `video/` + `audio/` subfolders.
    - 12 pre-seeded defaults: `games`, `risadas`, `dancando`, `comemoracao`, `filmes`, `outros`, `nao_acredito`, `musicas`, `memes`, `tech`, `animais`, `engracado`.
4. **Linked Categories:**
    - Strictly UPPERCASE alphanumeric (`A-Z`, `0-9`, spaces only; no special characters; case-insensitive unique; maximum **20** categories).
    - Every created or renamed Vault folder automatically ensures its linked UPPERCASE category exists (e.g., `nao_acredito` -> `NAO ACREDITO`, `games` -> `GAMES`).
5. **Unified Asset Naming & Uniqueness:**
    - `title` and disk `file_stem` are ALWAYS identical (`4` to `128` characters).
    - Duplicate asset names are blocked globally across ALL folders and ALL categories.
    - Extracting `.mp3` audio from the same video twice is blocked.
6. **2-Hour Ceiling:** Strict maximum duration of **2 hours (`7200` seconds)** across downloads, uploads, edits, and 60-second splits.
7. **Session Delete Protection:** Deletion is disabled by default on startup; all Delete buttons stay completely hidden from the UI until explicitly enabled in Settings.
8. **i18n:** English (default), Português, and Español selectable in Settings.
