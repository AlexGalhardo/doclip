# Architecture

DoClip is a **Rust tri-target monorepo** designed around a shared domain and persistence core (`shared/`) consumed by three first-class frontends that operate on the same local SQLite database (`shared/doclip.sqlite`) and folder structure (`exports/` and `uploads/`).

## Directory Layout

```text
vault/
├── assets/               # Canonical official icon (`logo.png`)
├── exports/              # All managed Vault folders (<snake_case>/{video,audio})
├── uploads/              # Archived raw local video uploads
├── shared/               # Shared Rust modules (auth, domain, i18n, store, media) + default doclip.sqlite
├── desktop/              # Native Windows 10 app (GPUI Kit + Laravel Rust + live FFmpeg video player)
├── web/                  # Self-hosted Web app (Laravel Rust + Inertia.js + React + Tailwind CSS v4)
├── mobile/               # Native Android APK (Slint Kit + Laravel Rust + VideoView + MediaMuxer)
├── docs/                 # Technical documentation (English)
├── .agents/              # Rules, skills, and workflows for AI agents
└── .githooks/            # Pre-commit / pre-push quality & sync guards
```

## Shared Core (`shared/`)

Each target includes `shared/` modules via `#[path = "../../shared/..."]` inside its crate root (`src/lib.rs`):

- `shared/auth.rs`: PBKDF2-HMAC-SHA256 (`ring`) hashing and verification. No account is seeded.
- `shared/domain.rs`: Pure domain types (`MediaPlatform`, `DownloadFormat`, `VaultFolder`, `Category`, `MediaAsset`, `AppPrefs`, `TrimRange`, `CropRect`, `SplitSegment`), `snake_case` Vault normalization, UPPERCASE alphanumeric category validation (max 100), 4–128 char unified asset naming, and the 3-hour (`10800s`) duration ceiling.
- `shared/i18n.rs`: Tri-lingual UI dictionary (`en` default, `pt`, `es`).
- `shared/store.rs`: SQLite persistence via `laravel-rust`, user-created Vault folders and independent custom UPPERCASE categories (up to 100; playlists never auto-create categories), global asset name uniqueness, duplicate MP3 extraction blocking, and workspace-relative `exports/` / `uploads/` resolution.
- `shared/media.rs`: External tool discovery (`yt-dlp`, `ffmpeg`, `ffprobe`, plus `cookies.txt` / `--cookies-from-browser`), two-stage downloads with progress callbacks across 31+ sites + HLS/DASH + any public video webpage, section/SponsorBlock/rate/proxy controls, FFmpeg trim & visual crop, two-pass Video-to-GIF, MP4-to-MP3 extraction, and 60-second Reels splitting.
- `shared/history_export.rs`: Pure-Rust activity history export in `.txt`, `.csv` (UTF-8 BOM + formula guard), `.json`, `.xlsx` (OOXML), and `.pdf` (PDF 1.4 with clickable URI links).
- `shared/archive_export.rs`: Pure-Rust streaming `.zip` (ZIP64 + `manifest.json`) and native `.rar` (`rar`/WinRAR CLI) export for single playlists or entire artist parent folders.

## Targets

1. **Desktop & CLI (`desktop/`):** Native GPUI Kit desktop application featuring a collapsible sidebar, 3-column Home workspace (Folders | Assets | Live Playable Preview), clickable YouTube-style timeline scrubber, visual mouse-drag crop, 5-format history export, `.zip`/`.rar` playlist archive export, floating top-right Toast notifications, local auto-upgrade (`services/updater.rs`), in-app update to newer GitHub releases on Windows (`services/self_update.rs`), and the full `doclip` CLI binary (`desktop/src/bin/doclip.rs`, `desktop/src/cli/`, also dispatched when `doclip-desktop` is invoked with CLI arguments). The sidebar never scrolls: its rows shrink to the window height.
2. **Web (`web/`):** Full-stack `laravel-rust` + Inertia.js server embedding the compiled React + Tailwind CSS v4 bundle (`include_bytes!`), serving `/media/{id}` with HTTP Range `206` support and a complete `/api/v1/*` JSON REST API (including session-guarded `/api/v1/history/export` and `/api/v1/vaults/{id}/export`). Access rules are in [Web access control](#web-access-control).
3. **Mobile (`mobile/`):** Native Android APK built with Slint Kit and `cargo apk2`, using an in-process SQLite backend, native Android `VideoView` playback (with playback speed up to 2x), native `MediaMuxer` trim/60s split, and a **standalone embedded `yt-dlp` + CPython 3.12 + QuickJS + FFmpeg ARM64 runtime** for zero-config on-device downloads (see [`docs/mobile-ytdlp-architecture.md`](./mobile-ytdlp-architecture.md)).

## Web access control

- The server listens on `127.0.0.1:8080`. `--host` / `DOCLIP_HOST` and `--port` / `DOCLIP_PORT` override it; an address that cannot be bound stops the startup.
- Only the `localhost` and `127.0.0.1` host names are accepted, which also blocks DNS rebinding. The `Host` header is chosen by the client, so this is not what protects the data.
- `/api/v1/*`, `/media`, `/thumb`, `/filmstrip`, `/vault-cover` and `/telemetry` need a signed-in session (`401` without one). State-changing requests also need the same origin or the CSRF token (`403`); the frontend uses `apiFetch` (`web/resources/js/api.ts`).
- No account comes with the app. Creating one works only from the computer running the server, so the first account of a server has to be created there.
- Databases from before 0.17 may still use the public password those versions came with: it works only from the computer running the server.
- A password change, or a reset with a backup code, ends the sessions opened before (`session_version`, checked on every request); five wrong passwords or codes in a row make the account wait, up to a minute.
- The server never sends or stores a password for the "remember" option: the browser keeps the username in `localStorage` and its password manager keeps the password.
- Enabling 2FA needs the current password; an active secret can only be replaced after disabling it (enforced in `shared/store.rs` for all targets).
- A build with `AUTH_ENABLED=false` skips the session requirement. It shows the user as `local`, needs no account and hides the password, backup code and two-factor settings.
