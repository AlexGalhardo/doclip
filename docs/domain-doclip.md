# Domain Rules (`DoClip`)

All core business invariants live in `shared/domain.rs` and `shared/store.rs` and are enforced identically across Desktop, Web, and Mobile.

## 1. Vault Folders (`exports/`)
- All media is stored strictly inside `exports/<vault_name>/{video,audio}/`.
- Vault folder names are normalized to strict lowercase ASCII `snake_case` (no spaces or special characters).
- 12 default vaults are seeded automatically:
  `games`, `risadas`, `dancando`, `comemoracao`, `filmes`, `outros`, `nao_acredito`, `musicas`, `memes`, `tech`, `animais`, `engracado`.

## 2. Linked Categories (Max 20)
- Categories accept **only ASCII letters, digits, and single spaces**, saved and typed in **UPPERCASE** with zero special characters and case-insensitive uniqueness.
- Maximum **20** categories total (`MAX_CATEGORIES = 20`).
- Every Vault folder automatically creates/links its matching UPPERCASE category (e.g., creating `nao_acredito` ensures category `NAO ACREDITO`; `games` ensures `GAMES`).
- The exception is a playlist or channel download: its playlist subfolders get no category, only the parent folder does, so that they do not fill the 20. Starting the app gives a missing category back to root folders only.

## 3. Unified Asset Naming & Duplicate Prevention
- Every asset's `title` and physical filename stem on disk are always identical.
- Length must be between **4 and 128 characters** (`MIN_ASSET_NAME_LEN = 4`, `MAX_ASSET_NAME_LEN = 128`).
- **Global duplicate blocking:** Saving two assets with the same name is blocked across ALL vaults and ALL categories.
- **Duplicate audio blocking:** Extracting `.mp3` audio from the same video asset twice is blocked.

## 4. 2-Hour Maximum Duration
- Every download, local upload/import, edit, and 60-second split enforces `duration_secs <= 7200.0` (2 hours).

## 5. Session Delete Protection
- At startup of every session, item deletion is **disabled** (`session_delete_enabled = false`) and all Delete buttons remain completely hidden from the UI.
- Users must explicitly enable *"Allow deleting items in this session?"* in Settings to reveal Delete buttons, and every delete still requires modal confirmation.

## 6. Internationalization (i18n)
- Supported languages: **English (Default)**, **Português**, and **Español**, persisted in SQLite (`app_prefs.lang`).

## Display profile and accent color

- `DisplayProfile` (`shared/domain.rs`) gives each monitor the size of one design unit (`design_scale`), and the desktop lays its screens out in those units (`ViewLayout`: sidebar, playlists column, side panel). A window smaller than 1500x700 units shrinks them, never below 0.8, and below 1100 units wide the sidebar shows only icons. The web version has its own tiers in `web/resources/js/display.ts`. Android is not affected.
- `AccentColor` (`app_prefs.accent`) paints what used to be green: player controls, Library highlights and badges. The rest of the chrome stays monochrome. Black video surfaces always use the dark-theme tone.
