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

- `shared/auth.rs`: PBKDF2-HMAC-SHA256 (`ring`) hashing and verification (`alex` / `alex123` initial seed).
- `shared/domain.rs`: Pure domain types (`MediaPlatform`, `DownloadFormat`, `VaultFolder`, `Category`, `MediaAsset`, `AppPrefs`, `TrimRange`, `CropRect`, `SplitSegment`), `snake_case` Vault normalization, UPPERCASE alphanumeric category validation (max 20), 4–128 char unified asset naming, and the 10-minute (`600s`) duration ceiling.
- `shared/i18n.rs`: Tri-lingual UI dictionary (`en` default, `pt`, `es`).
- `shared/store.rs`: SQLite persistence via `laravel-rust`, auto-seeding 12 default vaults + 12 linked UPPERCASE categories, automatic Vault-to-Category linking, global asset name uniqueness, duplicate MP3 extraction blocking, and workspace-relative `exports/` / `uploads/` resolution.
- `shared/media.rs`: External tool discovery (`yt-dlp`, `ffmpeg`, `ffprobe`, plus `cookies.txt` / `--cookies-from-browser`), two-stage downloads with progress callbacks, FFmpeg trim & visual crop, MP4-to-MP3 extraction, and 60-second Reels splitting.

## Targets

1. **Desktop (`desktop/`):** Native GPUI Kit desktop application featuring a collapsible sidebar, 3-column Home workspace (Folders | Assets | Live Playable Preview), clickable YouTube-style timeline scrubber, visual mouse-drag crop, floating top-right Toast notifications, and local auto-upgrade (`services/updater.rs`).
2. **Web (`web/`):** Full-stack `laravel-rust` + Inertia.js server embedding the compiled React + Tailwind CSS v4 bundle (`include_bytes!`), serving `/media/{id}` with HTTP Range `206` support and a complete `/api/v1/*` JSON REST API.
3. **Mobile (`mobile/`):** Native Android APK built with Slint Kit and `cargo apk2`, using an in-process SQLite backend, native Android `VideoView` playback (with playback speed up to 2x), native `MediaMuxer` trim/60s split, a **standalone embedded `yt-dlp` + CPython 3.12 + QuickJS + FFmpeg ARM64 runtime** for zero-config on-device downloads (see [`docs/mobile-ytdlp-architecture.md`](./mobile-ytdlp-architecture.md)), and an optional PC LAN server override.
