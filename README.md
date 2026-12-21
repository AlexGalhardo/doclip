<div align="center">

<h1>
  <a href="https://alexgalhardo.github.io/doclip" target="_blank" rel="noopener noreferrer">
    <img src="assets/logo.png" alt="DoClip" width="140">
  </a>
</h1>

<a href="https://github.com/AlexGalhardo/doclip/actions/workflows/ci.yml"><img src="https://github.com/AlexGalhardo/doclip/actions/workflows/ci.yml/badge.svg" alt="CI & Tests"></a>
<a href="https://github.com/AlexGalhardo/doclip/actions/workflows/security.yml"><img src="https://github.com/AlexGalhardo/doclip/actions/workflows/security.yml/badge.svg" alt="Security Audit"></a>
<a href="https://github.com/AlexGalhardo/doclip/actions/workflows/release.yml"><img src="https://github.com/AlexGalhardo/doclip/actions/workflows/release.yml/badge.svg" alt="Release Builds"></a>
<a href="https://github.com/AlexGalhardo/doclip/releases"><img src="https://img.shields.io/github/v/release/AlexGalhardo/doclip?include_prereleases&label=version" alt="Version"></a>
<a href="desktop/Cargo.toml"><img src="https://img.shields.io/badge/rust-1.99%2B-orange?logo=rust&logoColor=white" alt="Rust 1.99+"></a>
<a href="LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>

### Download, save, edit, and play short videos clips from YouTube, TikTok, X.com, Instagram and Reddit on Windows, MacOS, Linux, and Android

**[Website](https://alexgalhardo.github.io/doclip)** · **[Download Latest Release](https://github.com/AlexGalhardo/doclip/releases/latest)** · **[Changelog](CHANGELOG.md)** · **[Documentation](docs/)**

<br/>

</div>

## Spotify-Style Library (`Biblioteca`) & Playlist Manager

Organize `.mp4` videos and `.mp3` audios in a Spotify-inspired **Library** screen where every `exports/.../` folder appears as a playlist with cover tiles, format filters (`All`, `Videos .mp4`, `Audios .mp3`), category pills, a dedicated live **Video Preview (`.mp4`)** panel (so videos play with real visuals and synced audio instead of audio-only mode), `.mp3` playback controls, and an always-on preview (no bottom player card).

<p align="center">
  <img src="site/public/images/doclip-library.png" alt="DoClip Spotify-style Library screen displaying exports folders as playlists with a live MP4 Video Preview panel" width="100%">
</p>

- **Manage Playlists & Categories modal & Custom Playlist Covers:** rename any playlist (`exports/` folder) or `UPPERCASE` category, import custom square playlist cover/logo images (`PNG/JPG/WebP`, `256×256` to `4096×4096 px`, ideal `512×512` `1:1`, max `5 MB`, ratio `≤ 1.5:1`), bulk-move all items to another folder or category in one click, and safely transfer items out before deleting a folder or category (respecting the session delete guard).
- **Local Video/Audio Upload & Smart Compression:** upload `.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, `.mp3`, `.wav`, `.m4a`, `.ogg`, or `.flac` directly into any playlist (or without a playlist, saving to `exports/outros/`). Downloads and uploads are automatically compressed via FFmpeg to save disk space, and the **Compress Videos** button batch-compresses any remaining files while marking every optimized `.mp4` and `.mp3` with a green `✓` check badge so already-compressed items are skipped.
- **Adaptive UI for every monitor:** Desktop and Web automatically detect your screen resolution in the background and tune font size, sidebar width (about 20% slimmer than before), and panel widths for the 10 most used PC monitor sizes (`1920×1080`, `1536×864`, `1366×768`, `2560×1440`, `1280×720`, `1440×900`, `1600×900`, `2560×1600`, `3840×2160`, `3440×1440`). FigCraft designs for every screen at every size live in `design/monitors/`.
- **Automatic GitHub Releases (`latest`) update alerts:** when Auto-Upgrade is enabled in Settings, DoClip checks `AlexGalhardo/doclip` `/releases/latest` at session start and every 1 hour, surfacing a vibrant orange sidebar alert with an **Update** CTA button whenever a newer release is published.

<p align="center">
  <img src="design/library/library-manage-modal-dark.png" alt="DoClip Manage Playlists and Categories modal with rename, bulk-move, and transfer-before-delete controls" width="100%">
</p>

## Split Inspector & Synced-Audio Player

Browse your entire local library on the left while playing `.mp4` videos and `.mp3` tracks with synced audio, clickable timeline scrubbing, `0.5x` to `2x` speed controls, one-click `.mp3` audio extraction, live disk usage per folder, and session-guarded deletion on the right.

<p align="center">
  <img src="site/public/images/doclip-home.png" alt="DoClip Split Inspector Home Vault with YouTube-style overlay video player" width="100%">
</p>

- **Predictable local folder structure:** everything lives under `exports/` in lowercase `snake_case` vaults with `video/` and `audio/` subdirectories, level-2 nested collections (e.g. `exports/games/gta6`), and unified file naming (`title == file_stem`, globally unique across SQLite and disk).
- **Pure monochrome themes & full i18n:** instant switch between Light and Dark themes across Desktop, Web, and Mobile, with interface support in **English**, **Português**, and **Español**.

## Five-Platform Downloader

Paste links from **YouTube**, **X.com**, **Reddit** (with optional `cookies.txt` or browser cookie authentication), **Instagram**, or **TikTok**. Inspect metadata first, enforce the strict **10-minute (`600s`) ceiling**, pick `.mp4` or `.mp3`, and save directly to disk via `yt-dlp` and FFmpeg.

<p align="center">
  <img src="site/public/images/doclip-download.png" alt="DoClip five-platform downloader with live yt-dlp progress and recent saves" width="100%">
</p>

- **Two-stage live progress:** inspect source resolution and duration before downloading, with real-time progress bar and recent saves feed right beside the workbench.
- **One-click MP3 extraction:** pull standalone `.mp3` audio from any video directly into `<vault>/audio/` while automatically preventing duplicate extractions.

## FFmpeg Trim & Visual Crop Studio

Drag directly over the video preview frame to crop widescreen clips into vertical `9:16` Reels or `1:1` square cuts, pick exact start and end trim timestamps, inspect the live FFmpeg filter graph, and render locally without opening a heavy video editor.

<p align="center">
  <img src="site/public/images/doclip-editor.png" alt="DoClip visual crop and trim studio powered by FFmpeg" width="100%">
</p>

- **Interactive visual crop + presets:** freehand mouse-drag crop directly over the frame plus instant `16:9`, `9:16 Vertical`, and `1:1 Square` presets.
- **Visual Trim Range bar:** set start/end timestamps (`MM:SS`) with immediate window duration feedback and live local FFmpeg rendering.

## 60-Second Reels Splitter & Native Android App

Feed any video between 1 and 10 minutes into **60 Seconds** to automatically plan and export exact 60-second chunks ready for Instagram Reels, and carry the same SQLite library on **Android** with native `VideoView` playback and `MediaMuxer` splitting.

<p align="center">
  <img src="site/public/images/doclip-reels-mobile.png" alt="DoClip 60-second Reels splitter alongside the native Android app" width="100%">
</p>

- **Automatic chunk planning:** e.g. a `04:12` clip generates 5 numbered Reels (`60s + 60s + 60s + 60s + 12s`) saved directly to your chosen folder.
- **Native installers for every OS:** Windows Inno Setup (`.exe`), macOS Apple Silicon (`.dmg`), Debian/Ubuntu Linux (`.deb`), universal Linux (`.AppImage`), and Android (`.apk`).

## Local MCP Server for AI Agents

DoClip ships with a built-in JSON-RPC 2.0 **MCP server** over `stdio` (`doclip-desktop --mcp`) and localhost HTTP (`http://127.0.0.1:7337/mcp`) with **11 tools** and **2 live library resources** so Claude Code, Cursor, Gemini CLI, or Codex can manage your local clips directly.

```bash
claude mcp add doclip -- doclip-desktop --mcp
```

Read the full reference in [`docs/mcp-server.md`](docs/mcp-server.md).

## Monorepo Targets

| Target | Role | Stack |
| :--- | :--- | :--- |
| `shared/` | Shared domain rules, PBKDF2 authentication (`alex`/`alex123`), i18n, SQLite store, and `yt-dlp`/FFmpeg pipeline | Rust (`ring`, `serde`, `chrono`) |
| `desktop/` | Native desktop app for Windows, macOS, and Linux (Split Workbench UI, live synced audio/video player, visual crop, local auto-upgrade, MCP server) | Rust, GPUI Kit, Laravel Rust, SQLite |
| `web/` | Full-stack self-hosted web application with HTTP Range video streaming and REST API | Rust (`laravel-rust` + Inertia), React, TypeScript, Tailwind CSS v4, Vite, Bun |
| `mobile/` | Native Android APK (local SQLite library, Android `VideoView`, native `MediaMuxer` trim/60s split, share-sheet capture, optional LAN bridge) | Rust, Slint, Slint Kit, Laravel Rust, SQLite, `cargo apk2` |
| `site/` | Static commercial landing page deployed automatically to GitHub Pages (`alexgalhardo.github.io/doclip`) | Astro 7.5, Tailwind CSS v4, Bun |

## Docs

Read the technical documentation in [`docs/`](docs/):

- [Architecture](docs/architecture.md)
- [Design System & FigCraft Screens](design/) (`design/desktop/`, `design/mobile/`, `design/library/`, `design/monitors/`)
- [Database Schema](docs/database-schema.md)
- [Domain Rules](docs/domain-doclip.md)
- [Media Tools (`yt-dlp` & FFmpeg)](docs/media-tools.md)
- [MCP Server](docs/mcp-server.md)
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
