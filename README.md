<div align="center">

<h1>
  <a href="https://github.com/AlexGalhardo/doclip" target="_blank" rel="noopener noreferrer">
    <img src="assets/logo.png" alt="DoClip" width="160">
  </a>
</h1>

<a href="https://github.com/AlexGalhardo/doclip/actions/workflows/ci.yml"><img src="https://github.com/AlexGalhardo/doclip/actions/workflows/ci.yml/badge.svg" alt="CI & Tests"></a>
<a href="https://github.com/AlexGalhardo/doclip/actions/workflows/security.yml"><img src="https://github.com/AlexGalhardo/doclip/actions/workflows/security.yml/badge.svg" alt="Security Audit"></a>
<a href="https://github.com/AlexGalhardo/doclip/actions/workflows/release.yml"><img src="https://github.com/AlexGalhardo/doclip/actions/workflows/release.yml/badge.svg" alt="Release Builds"></a>
<a href="https://github.com/AlexGalhardo/doclip/releases"><img src="https://img.shields.io/github/v/release/AlexGalhardo/doclip?include_prereleases&label=version" alt="Version"></a>
<a href="desktop/Cargo.toml"><img src="https://img.shields.io/badge/rust-1.99%2B-orange?logo=rust&logoColor=white" alt="Rust 1.99+"></a>
<a href="LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>

### Download, organize, trim, visually crop, and extract audio from short videos on your own machine

<br/>

</div>

<br/>

## Introduction

**Why scatter your memes, reaction clips, and Reels across random cloud websites when one local, cross-platform vault can download, organize, edit, and play everything offline?**

DoClip is an open-source (MIT), local-first short-video and meme vault built in **Rust** across three synchronized targets sharing a single SQLite database (`shared/doclip.sqlite`) and a unified domain core (`shared/`):

- **All your short videos and audio in one structured vault (`exports/`).**
  - Strict `snake_case` Vault folders inside `exports/` (12 pre-seeded defaults: `games`, `risadas`, `dancando`, `comemoracao`, `filmes`, `outros`, `nao_acredito`, `musicas`, `memes`, `tech`, `animais`, `engracado`), each organized into `video/` and `audio/`.
  - Categories stay automatically linked to Vault folder names (UPPERCASE alphanumeric, up to 20 categories), and every asset enforces a unified name (`title == file_stem` on disk, 4–128 characters, globally unique across all folders and categories).
  - Live disk usage in bytes per Vault folder and per individual clip, creation timestamps, one-click Copy Path, and session-scoped delete protection (hidden delete controls unless explicitly enabled in Settings).
- **Multi-platform downloads with two-stage preview & live progress.**
  - Dedicated screens for **YouTube**, **X.com**, **Reddit** (with optional `cookies.txt` or browser cookie support), **Instagram**, and **TikTok** powered by `yt-dlp` / `youtube-dl`.
  - Strict **10-minute (`600s`) ceiling**, `.mp4` and `.mp3` output formats, and one-click `.mp3` audio extraction directly from any video preview into `<vault>/audio/`.
- **Built-in video editor & 1-click 60-second Reels splitter.**
  - **Edit Video:** start/end trim timestamps + visual mouse-drag crop directly on the video preview powered by FFmpeg.
  - **60 Seconds:** automatically splits videos (> 1 min and <= 10 min) into 60-second chunks ready for Instagram Reels.
  - **Inline video playback:** clickable YouTube-style timeline scrubber, Play/Pause, seek, and playback speeds up to **2x** (`0.5x`, `1x`, `1.25x`, `1.5x`, `2x`).
- **Full i18n & three synchronized targets.**
  - English (default), Portuguese, and Spanish selectable in Settings, light/dark themes, collapsible sidebar, zoom (`80%`, `100%`, `120%`), fullscreen, and local auto-upgrade.

## Monorepo Targets

| Target | Role | Stack |
| :--- | :--- | :--- |
| `shared/` | Shared domain rules, PBKDF2 authentication (`alex`/`alex123`), i18n, SQLite store, and `yt-dlp`/FFmpeg pipeline | Rust (`ring`, `serde`, `chrono`) |
| `desktop/` | Native Windows 10 desktop application (3-column Home, live inline video player, visual crop, local auto-upgrade) | Rust, GPUI Kit, Laravel Rust, SQLite |
| `web/` | Full-stack self-hosted web application with HTTP Range video streaming and REST API | Rust (`laravel-rust` + Inertia), React, TypeScript, Tailwind CSS v4, Vite, Bun |
| `mobile/` | Native Android APK (local SQLite Vault, Android `VideoView`, native `MediaMuxer` trim/60s split, optional LAN bridge) | Rust, Slint, Slint Kit, Laravel Rust, SQLite, `cargo apk2` |

## Quick Start

### Pre-built Releases

Download the latest synchronized binaries (`doclip-desktop_*.exe`, `doclip-web_*.exe`, and `doclip-mobile_*.apk`) from [GitHub Releases](https://github.com/AlexGalhardo/doclip/releases).

Default initial credentials: **`alex`** / **`alex123`** (PBKDF2-HMAC-SHA256).

### Building from Source (Windows)

Requirements: **Rust 1.99+**, **[Bun](https://bun.sh)**, **FFmpeg / FFprobe**, and **yt-dlp** (can also be installed automatically from Settings).

```powershell
# Activate repository Git hooks
git config core.hooksPath .githooks

# Build Web frontend (React + Inertia + Tailwind CSS v4)
cmd /c "cd /d web && bun install && bun run build"

# Run tests sequentially with -j 1 (recommended on 8 GB RAM machines)
cmd /c "cd /d web && cargo test -j 1"
cmd /c "cd /d desktop && cargo test -j 1"
cmd /c "cd /d mobile && cargo test -j 1"

# Run full E2E suite (local FFmpeg pipeline + live downloads across all 5 platforms)
cmd /c "run-e2e-real.bat"

# Build synchronized release (Web + Desktop + Mobile APK)
cmd /c "build-all-release.bat"
```

Read the technical documentation in [`docs/`](docs/):

- [Architecture](docs/architecture.md)
- [Database Schema](docs/database-schema.md)
- [Domain Rules](docs/domain-doclip.md)
- [Media Tools (`yt-dlp` & FFmpeg)](docs/media-tools.md)
- [Release Workflow](docs/release-workflow.md)
- [Testing & Debugging](docs/testing-and-debugging.md)

## Stability

Versions follow [Semantic Versioning (SemVer)](https://semver.org/). See [`CHANGELOG.md`](CHANGELOG.md) and [GitHub Releases](https://github.com/AlexGalhardo/doclip/releases).

## Contributing

To build from source you need Rust (see `desktop/Cargo.toml`) and [Bun](https://bun.sh). Read [`CONTRIBUTING.md`](CONTRIBUTING.md) to get started and [`AGENTS.md`](AGENTS.md) for the monorepo conventions and agent workflows.

## Code of Conduct

To keep the community welcoming to everyone, please review and follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Security Vulnerabilities

If you discover a security vulnerability, please follow the [Security Policy](SECURITY.md) instead of opening a public issue.

## License

DoClip is open-source software licensed under the [MIT License](LICENSE.md).
