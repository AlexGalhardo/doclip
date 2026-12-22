# Mobile Standalone `yt-dlp` Architecture (Android ARM64)

DoClip Mobile (`mobile/`) runs **`yt-dlp`**, **CPython 3.12**, **QuickJS**, and **FFmpeg/FFprobe** directly on the Android device (`aarch64-linux-android` / `arm64-v8a`), enabling zero-configuration downloads from all 5 supported platforms (YouTube, X.com, Reddit, Instagram, and TikTok) over Wi-Fi or mobile data (4G/5G) without requiring a PC LAN server.

**The PC LAN bridge does not work today.** The field is still in **Settings → Optional PC LAN Bridge (Override)**, but `doclip-web` refuses it: it listens on `127.0.0.1` by default, accepts only the `localhost` / `127.0.0.1` host names (so a request to the PC's LAN address gets `400`), and `/api/v1` requires a signed-in browser session, which the app does not have (`401`). Leave the field empty; downloads run on the device. Restoring the bridge needs a way to authenticate the phone, which does not exist yet.

---

## 1. High-Level Flow

```mermaid
flowchart TD
    UI["Slint UI (app.slint)<br/>Download Screen (5 Platforms)"] --> CTRL["Rust Controller (mobile/src/mobile.rs)<br/>on_start_download()"]
    CTRL -->|server_url empty (default)| JNI_LOCAL["JNI AndroidBridge::local_download()"]
    CTRL -->|server_url configured| JNI_LAN["JNI AndroidBridge::remote_download()<br/>(Optional PC LAN Override)"]
    JNI_LOCAL --> ENGINE["LocalYtDlpEngine.java<br/>ensureInitialized()"]
    ENGINE --> STAGE1["Stage 1: Probe Metadata<br/>libpython.so + yt-dlp --dump-json + libqjs.so<br/>Enforces 2-hour (7200s) ceiling"]
    STAGE1 --> STAGE2["Stage 2: Download & Mux<br/>libpython.so + yt-dlp + libqjs.so + libffmpeg.so<br/>Live 0..100% progress + MP4/MP3 output"]
    STAGE2 --> VAULT["Local Vault Disk + SQLite<br/>exports/<vault>/{video,audio}/ + activity_history"]
```

---

## 2. Android 10–15 (API 29–35) SELinux W^X Compliance

Starting with Android 10 (`targetSdkVersion >= 29`; DoClip targets **API 35**), Android's **W^X (Write XOR Execute)** SELinux policy blocks `execve()` on binaries written into writable app data directories (`getFilesDir()`, `getCacheDir()`, or `getNoBackupFilesDir()`).

To run native executables cleanly and officially on stock unrooted Android devices, DoClip uses the industry-standard `youtubedl-android` packaging pattern:

1. **Manifest Extraction Flag (`mobile/android/AndroidManifest.xml`):**
   - `android:extractNativeLibs="true"` instructs the Android package installer to extract all files in `lib/arm64-v8a/` into the read-only, executable `applicationInfo.nativeLibraryDir`.
2. **Immutable Executables Packaged as `lib*.so`:**
   - `lib/arm64-v8a/libpython.so` — ARM64 CPython 3.12 launcher executable (invoked via `ProcessBuilder` directly from `nativeLibraryDir`).
   - `lib/arm64-v8a/libqjs.so` — ARM64 QuickJS runtime passed via `--js-runtimes quickjs:<path>` for YouTube JavaScript `n-sig` challenge solving.
   - `lib/arm64-v8a/libffmpeg.so` and `lib/arm64-v8a/libffprobe.so` — ARM64 FFmpeg/FFprobe executables passed via `--ffmpeg-location` for DASH MP4 stream muxing and `.mp3` audio extraction.
3. **Runtime Libraries & Pure-Python Zipapp:**
   - `lib/arm64-v8a/libpython.zip.so` — ZIP archive containing Python 3.12 stdlib, OpenSSL shared libraries, and CA certificates (`usr/etc/tls/cert.pem`).
   - `lib/arm64-v8a/libffmpeg.zip.so` — ZIP archive containing FFmpeg shared libraries (`libavcodec`, `libavformat`, `libx264`, `libmp3lame`, etc.).
   - `assets/ytdlp` — Official pure-Python `yt-dlp` zipapp (~3.1 MB), executed as data input to `libpython.so` (never `execve()`'d directly, so it can be updated on disk without violating W^X).

---

## 3. First-Run Initialization & UNIX Symlink Extraction

On the first download or `yt-dlp` update, `LocalYtDlpEngine.ensureInitialized(Context)` unpacks the archives into `getNoBackupFilesDir()/doclip-ytdlp/` (excluded from Google Drive cloud backups):

```text
<noBackupFilesDir>/doclip-ytdlp/
├── packages/
│   ├── python/
│   │   ├── .doclip_stamp         # Matches libpython.zip.so length + mtime
│   │   └── usr/
│   │       ├── etc/tls/cert.pem  # SSL_CERT_FILE
│   │       └── lib/              # libpython3.12.so, libssl.so, stdlib + 49 symlinks
│   └── ffmpeg/
│       ├── .doclip_stamp         # Matches libffmpeg.zip.so length + mtime
│       └── usr/lib/              # libav*.so, libx264.so + 55 symlinks
└── yt-dlp/
    └── yt-dlp                    # Pure-Python zipapp (updatable OTA)
```

### Preserving UNIX Symlinks Without Third-Party JARs

Both `libpython.zip.so` (49 symlinks) and `libffmpeg.zip.so` (55 symlinks) rely on versioned ELF `.so` symlinks (e.g., `libz.so -> libz.so.1.3.1`, `libavformat.so -> libavformat.so.61.7.100`). Because `java.util.zip.ZipInputStream` does not expose ZIP Central Directory UNIX file mode attributes, `LocalYtDlpEngine.java` includes a zero-dependency ZIP Central Directory parser (`readZipCentralUnixModes`) that inspects `externalFileAttributes` (`((extAttr >>> 16) & 0xF000) == 0xA000`) and recreates every symlink via `android.system.Os.symlink`.

### Process Environment Variables

Every `libpython.so` invocation runs with:

| Variable | Value | Purpose |
| :--- | :--- | :--- |
| `LD_LIBRARY_PATH` | `<python>/usr/lib:<ffmpeg>/usr/lib` | Dynamic linker search path for Python, OpenSSL, and FFmpeg shared libraries |
| `PYTHONHOME` | `<python>/usr` | Locates Python 3.12 standard library |
| `HOME` | `<python>/usr` | Clean writable home directory for runtime tools |
| `SSL_CERT_FILE` | `<python>/usr/etc/tls/cert.pem` | Trusted CA bundle for HTTPS requests in embedded OpenSSL |
| `TMPDIR` | `context.getCacheDir()` | Temporary scratch directory for downloads and muxing |
| `XDG_CACHE_HOME` | `<cacheDir>/yt-dlp` | Local `yt-dlp` cache isolation |
| `PATH` | `<system PATH>:<nativeLibraryDir>` | Allows child lookups inside `nativeLibraryDir` |

---

## 4. Two-Stage Execution & Domain Invariants

1. **Stage 1 — Probe (`--dump-json --no-playlist --no-warnings`):**
   - Fetches remote video title, duration, width, and height.
   - Enforces DoClip's **2-hour (`7200s`) maximum duration ceiling** before downloading media bytes.
   - Both stages retry `HTTP 403 Forbidden` failures up to 5 times in total before reporting an error.
2. **Stage 2 — Download (`--newline --progress --progress-template download:DOCLIP_PCT:%(progress._percent_str)s`):**
   - Passes `--js-runtimes quickjs:<nativeLibraryDir>/libqjs.so` and `--ffmpeg-location <nativeLibraryDir>/libffmpeg.so`.
   - For **MP4:** selects up to 1080p MP4 (`bestvideo[height<=1080][ext=mp4]+bestaudio[ext=m4a]/best[height<=1080][ext=mp4]/best[ext=mp4]/best`) and muxes with `--merge-output-format mp4`.
   - For **MP3:** extracts audio (`-x --audio-format mp3 --audio-quality 0`).
   - Streams live `0..100%` progress back to Slint via JNI `onDownloadProgress`.
   - Falls back to Android's `MediaMetadataRetriever` if duration or frame dimensions are missing from remote metadata, re-checks the 7200s ceiling, and saves the asset + `source_url` into local SQLite (`assets` + `activity_history`).

---

## 5. Over-the-Air `yt-dlp` Self-Update (No APK Rebuild Needed)

In **Settings → Built-in yt-dlp Engine (On-Device) → Update Built-in yt-dlp**, the app calls `LocalYtDlpEngine.updateYtDlp(Context)`:

1. Downloads the latest pure-Python zipapp from `https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp` into a temporary file.
2. Validates file integrity/size (> 500 KB) and atomically replaces `<noBackupFilesDir>/doclip-ytdlp/yt-dlp/yt-dlp`.
3. Runs `libpython.so yt-dlp --version` and displays the updated version in a floating toast notification.

---

## 6. Build & APK Packaging Pipeline

No third-party binaries are committed to Git. Instead, `mobile/build-apk.bat` runs `mobile/scripts/bundle-ytdlp-apk.ps1` automatically after `cargo apk2 build --target aarch64-linux-android --lib`:

1. Downloads and caches upstream `io.github.junkfood02.youtubedl-android:library:0.18.1` and `ffmpeg:0.18.1` AARs into gitignored `mobile/.android-runtime-cache/`.
2. Extracts the 6 `arm64-v8a` `.so` files and `res/raw/ytdlp` into the cache.
3. Strips stale `META-INF/*` signature entries from the `cargo apk2` APK and injects `lib/arm64-v8a/*` + `assets/ytdlp`.
4. Aligns with Android SDK `zipalign -f -p 4` and re-signs with `apksigner sign` (using `%USERPROFILE%\.android\debug.keystore` by default, or `DOCLIP_ANDROID_KEYSTORE` when provided).
5. Produces a single standalone `arm64-v8a` APK (~60 MB) ready for installation or GitHub Releases distribution.

> **Tip:** Set `DOCLIP_SKIP_EMBED_YTDLP=1` before running `mobile/build-apk.bat` if you want a minimal dev APK without the embedded runtime.
