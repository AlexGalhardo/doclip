# 047 — Google Drive cloud backup and folder sync (Feasibility study & tri-target architecture)

- Priority: P2 (feasibility study & design requested by the owner on 2026-12-29, ready for post-v0.19.0 execution once Google Cloud OAuth credentials & FigCraft UI mockups are approved). Effort: L. Risk: MED.
- Planned at: commit `f227ba4`, 2026-12-29.
- Depends on: 046 (playlist `.zip` export), Google Cloud OAuth 2.0 client setup by owner, FigCraft mockups in `design/v2/`.
- Surfaces: `shared/cloud.rs`, `shared/store.rs`, synchronized migration `000009_add_cloud_sync.rs`, `desktop/`, `web/`, `mobile/`.

## Technical Feasibility Verdict: **100% VIABLE across Desktop, Web, and Android**

Connecting DoClip directly to a user's Google Drive so they can grant scoped read/write access to a specific folder and back up clips, playlists, or `.zip` archives is completely feasible using Google Drive REST API v3 and standard OAuth 2.0 + PKCE — **without** needing restricted Drive scopes or paying for an annual CASA Tier-2 security audit, provided we use the `drive.file` scope!

---

## 1. Security & Google OAuth Scope Strategy (Critical)

| Scope | What it accesses | Google Verification Requirement | Verdict |
| :--- | :--- | :--- | :--- |
| `https://www.googleapis.com/auth/drive.file` | **Only** files and folders created by DoClip or explicitly opened/selected by the user via Google Picker. Cannot read or delete the user's other Drive files. | **Non-sensitive / Recommended** (standard OAuth consent screen, **NO** $15k+ CASA Tier-2 audit!). | **USE THIS** |
| `https://www.googleapis.com/auth/drive` | Full read/write to the entire Google Drive. | Restricted scope — requires annual paid CASA security assessment. | **AVOID** |

- **How the user picks or creates a specific folder safely under `drive.file`:**
  1. **Default zero-friction flow (all 3 targets):** On first connect, DoClip creates a dedicated folder in the user's Drive (default `DoClip Backup`, customizable name) via `POST /drive/v3/files` (`mimeType: application/vnd.google-apps.folder`). Because DoClip created it, `drive.file` grants full read/write inside that folder and all its subfolders (`artist/playlist/video`, `artist/playlist/audio`, `archives/`).
  2. **Existing folder selection (optional on Web):** Use Google Picker API (`DocsView().setSelectFolderEnabled(true)`) so the user can grant `drive.file` permission to an existing folder of their choice without ever escalating to full `drive` scope.

## 2. OAuth 2.0 + PKCE Flow per Target

1. **Desktop (`desktop/`, Windows / Linux / macOS):**
   - Follows RFC 8252 (OAuth 2.0 for Native Apps):
     - Generate `code_verifier` + SHA-256 `code_challenge` (using `ring::digest` + `ring::rand`, already in `Cargo.toml`!) and random `state`.
     - Bind an ephemeral loopback listener `127.0.0.1:0` (exact port passed as `redirect_uri=http://127.0.0.1:<port>/callback`).
     - Open the system browser (`xdg-open` / `open` / `cmd /c start`) to `https://accounts.google.com/o/oauth2/v2/auth`.
     - Capture `code` + verify `state`, exchange at `https://oauth2.googleapis.com/token`, display a clean "Connected — you can close this tab" page, and close the listener immediately.
2. **Web (`web/`, self-hosted):**
   - Endpoints inside `RequireSession`:
     - `POST /api/v1/cloud/gdrive/connect` — generates PKCE + CSRF `state`, returns Google authorize URL.
     - `GET /api/v1/cloud/gdrive/callback` — verifies `state`, exchanges `code` for access + refresh tokens, stores encrypted token record, redirects to `/settings#cloud`.
     - `POST /api/v1/cloud/gdrive/disconnect` — revokes token at `https://oauth2.googleapis.com/revoke` and wipes local record.
   - Note for self-hosters: allows setting a custom `client_id` / `client_secret` in Settings (or env vars `DOCLIP_GDRIVE_CLIENT_ID`) if running on a custom LAN/domain host instead of `127.0.0.1`.
3. **Android (`mobile/`):**
   - Launch Android **Chrome Custom Tabs** (`CustomTabsIntent`) with PKCE and registered custom redirect URI `com.alexgalhardo.doclip:/oauth2redirect` (or Android App Links) handled by `DoClipActivity.onNewIntent`, returning the authorization code via JNI to Rust (`shared/cloud.rs`) for token exchange.

## 3. Token Storage & Privacy (Rule 9 & Rule 11 Compliance)

- Never send OAuth access tokens, refresh tokens, or client secrets in Inertia page props before or after login (`Rule 11`), and never include tokens, Drive file IDs, or folder names in telemetry error reports (`Rule 9`).
- Encrypt `refresh_token` at rest in SQLite (`cloud_accounts` table) using the existing AES-256-GCM key mechanism (`.doclip_local.key` / Android Keystore / OS credential store).
- Only store short-lived `access_token` in memory, refreshing automatically when `expires_at < now + 60s`.

## 4. Upload Engine & Sync Semantics (`shared/cloud.rs`)

- **Drive API v3 Resumable Uploads (`uploadType=resumable`):**
  - Essential for large MP4/MKV videos (up to 2 hours / several GB): uploads in **8 MiB chunks** (`Content-Range: bytes start-end/total`), reports 0–100% progress, supports cancellation via `AtomicBool`, and retries transient `5xx`/`429` responses with exponential backoff.
- **Deduplication & Incremental Sync:**
  - Track `(asset_id, provider, remote_file_id, local_sha256, synced_at)` in a new synchronized SQLite table `cloud_sync_items`.
  - Skip files already uploaded with matching `sha256` + remote file still active (not trashed).
  - Support three user-friendly modes:
    1. **Upload single clip** (from Library clip menu -> "Send to Google Drive").
    2. **Upload playlist / artist folder** (either mirrored as Drive subfolders `<artist>/<playlist>/video|audio/` OR as a single `.zip` archive from Plan 046!).
    3. **Sync entire library / CLI**: `doclip cloud connect gdrive`, `doclip cloud status`, `doclip cloud push [--playlist <id|name>] [--zip]`.

## 5. Prerequisites Before Implementation

1. **Owner decision:** Register an OAuth 2.0 Client in Google Cloud Console (Desktop + Web + Android clients) under the `AlexGalhardo` Google Cloud project, OR ship Bring-Your-Own-Client-ID first for immediate self-hosted testing.
2. **Design first (`Rule 10`):** Create FigCraft mockups in `design/v2/` for Settings -> Cloud Backup (Connect/Disconnect Google Drive, destination folder picker, last sync status, progress bar) and Library -> Send to Drive action before building the UI.
3. **Synchronized SQLite migration:** Add `cloud_accounts` and `cloud_sync_items` tables byte-for-byte across `desktop/`, `web/`, and `mobile/`.
4. **HTTP client choice:** Add lightweight `ureq` (blocking, rustls, tiny compile footprint) or reuse `reqwest` (check `deny.toml` license audit first).

## Done when (when scheduled)

- User connects Google Drive via OAuth 2.0 + PKCE (`drive.file` scope) on Desktop, Web, and Android without exposing tokens.
- Resumable upload successfully uploads a clip, a playlist folder, and a `.zip` archive into the chosen Drive folder with live progress, cancellation, and incremental dedup.
- Disconnect cleanly revokes the token and wipes encrypted credentials.
