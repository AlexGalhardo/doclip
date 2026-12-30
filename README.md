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
<a href="LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>

### Save hours organizing, downloading, converting, transcribing, editing, and playing your short videos and audios in one place.

Free, private, and offline for **Windows, macOS, Linux, and Android**.

**[Website](https://alexgalhardo.github.io/doclip)**<br/>
**[Download Latest Release](https://github.com/AlexGalhardo/doclip/releases/latest)**<br/>
**[Changelog](CHANGELOG.md)**<br/>
**[Documentation](docs/)**

<br/>

</div>

## All your videos and audios organized like playlists

Find any clip in seconds. Browse your folders and artist collections like playlists, switch between videos and audios, watch right beside your list, export any playlist or artist folder to `.zip` or `.rar`, and keep files light automatically to save disk space.

<p align="center">
  <img src="site/public/images/doclip-library.png" alt="DoClip Library organizing short videos and audios as playlists with instant preview" width="100%">
</p>

## Watch, filter, and extract audio in one click

Stop hunting through messy folders. Search by name, folder, or category, play at up to 2x speed or on repeat, and turn any saved video into a standalone MP3 audio without leaving the screen.

<p align="center">
  <img src="site/public/images/doclip-home.png" alt="DoClip Home workspace with quick search and side-by-side media player" width="100%">
</p>

## Save clips from 31+ sites and any public video page

Paste a link from **YouTube, X.com, Reddit, Instagram, TikTok, Vimeo, Twitch, Facebook, Threads, Bluesky, SoundCloud, Bandcamp, Dailymotion, Bilibili, Kick, Rumble, Loom, TED, Internet Archive**, live **HLS/DASH** streams, or **any public video webpage** — preview it first, pick quality, video/audio format, subtitles, or exact sections, and save straight into the right folder with no ads and no wasted time.

<p align="center">
  <img src="site/public/images/doclip-download.png" alt="DoClip downloader saving videos and audios from five platforms" width="100%">
</p>

## Crop, trim, and export animated GIFs without a heavy editor

Drag directly on the video to reframe for vertical Reels or square posts, pick start and end times, turn short highlights into crisp looping GIFs, and export a ready-to-use clip in seconds.

<p align="center">
  <img src="site/public/images/doclip-editor.png" alt="DoClip visual crop and trim screen" width="100%">
</p>

## Split into 60-second Reels

Turn longer videos into numbered 60-second parts automatically, ready for Reels, Shorts, and TikTok.

<p align="center">
  <img src="site/public/images/doclip-reels-mobile.png" alt="DoClip splitting a video into numbered 60-second Reels parts" width="100%">
</p>

## Convert video, audio, animated GIFs, and compress recordings

Convert between **MP4, WebM, MKV, MOV, GIF, MP3, WAV, FLAC, Ogg, AAC, M4A, AIFF, AMR, and WMA**, balance audio loudness (`-16 LUFS`), generate 2-pass looping GIFs, and shrink large clips locally with FFmpeg.

<p align="center">
  <img src="site/public/images/doclip-convert.png" alt="DoClip Convert screen with Video, Audio, Video to GIF and Compress tabs" width="100%">
</p>

## Transcribe clips offline with local Whisper AI

Download verified speech models (`tiny` through `large-v3`) on demand, transcribe saved videos and audios in English, Portuguese, Spanish, or auto-detected language, copy or export **TXT, SRT, VTT, and JSON**, and attach sidecar subtitles directly beside your clip.

<p align="center">
  <img src="site/public/images/doclip-transcribe.png" alt="DoClip Transcribe screen running offline local Whisper AI speech-to-text" width="100%">
</p>

## Learn which format to pick

Video, audio and subtitle formats explained without jargon, with examples, size charts and a step-by-step tutorial to download videos with subtitles.

<p align="center">
  <img src="site/public/images/doclip-learn.png" alt="DoClip Learn screen explaining file formats as boxes holding picture, sound and subtitles" width="100%">
</p>

## Take your library on Android

Browse your playlists, watch at up to 2x speed, and trim clips on your phone, with everything stored on the device.

<p align="center">
  <img src="site/public/images/doclip-android.png" alt="DoClip on Android: playlist library, video player, and trim screen" width="100%">
</p>

<p align="center"><sub>Demo footage in the screenshots was generated with AI.</sub></p>

## Export your history and playlists anytime

Export your activity history with dates, filenames, and clickable links in **TXT, CSV, JSON, Excel (`.xlsx`), or PDF**, and package any single playlist or full artist collection into a portable **`.zip`** or **`.rar`** archive.

## Works with the `doclip` CLI and your AI assistant

Use the full **`doclip` command-line tool** (bundled in the Windows installer with optional `PATH` setup) to download, trim, split, make GIFs, manage playlists, and export from scripts, or connect Claude Code, Cursor, Gemini CLI, or Codex over MCP:

```bash
# Command-line tool
doclip get "https://vimeo.com/76979871" --playlist games
doclip history --export pdf -o history.pdf
doclip playlist export games --format zip -o games.zip

# AI assistant (MCP)
claude mcp add doclip -- doclip-desktop --mcp
```

## Documentation

- [Architecture](docs/architecture.md)
- [Database](docs/database-schema.md)
- [Domain Rules](docs/domain-doclip.md)
- [Media Tools](docs/media-tools.md)
- [MCP Server](docs/mcp-server.md)
- [Design System](design/)
- [Release Workflow](docs/release-workflow.md)
- [Testing](docs/testing-and-debugging.md)

## Contributing & License

Contributions are welcome. Start here:

- [Contributing guide](CONTRIBUTING.md)
- [Code of conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [MIT License](LICENSE.md)
