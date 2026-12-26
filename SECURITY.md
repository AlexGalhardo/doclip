# Security Policy

DoClip handles user-provided URLs and local video/audio files and passes them to external media
tools (`yt-dlp`, `ffmpeg`, `ffprobe`) as well as a local SQLite database and embedded web server.
Security issues in URL validation, path sanitization, subprocess execution, authentication, or file
streaming are treated seriously.

## Supported Versions

| Version | Supported |
| :--- | :---: |
| Latest `1.x` minor | ✅ |
| Older `1.x` minors | ❌ |

Please upgrade to the latest release before reporting an issue.

## Reporting a Vulnerability

**Do not open a public GitHub issue for security vulnerabilities.**

Report vulnerabilities privately via GitHub Security Advisories:
<https://github.com/AlexGalhardo/doclip/security/advisories/new>

Please include:

- The affected version, target (`desktop`, `web`, or `mobile`), or commit hash
- Impact: what an attacker can read, overwrite, or execute
- Minimal reproduction steps (input URL, filename, or HTTP request)
- Whether authentication or local network access is required

This is an open-source personal project maintained on a best-effort basis with no bug bounty or SLA.

## In Scope

- Path traversal escaping `exports/` or `uploads/` via crafted Vault names, filenames, or API parameters
- Command injection into `yt-dlp`, `ffmpeg`, or `ffprobe` subprocess invocations
- Authentication bypass or PBKDF2 password verification flaws on the Web or Desktop interface
- Arbitrary file read through `/media/{id}` or `/thumb/{id}` streaming endpoints
- Unsafe handling of `cookies.txt` paths or credentials leakage in logs/UI

## Security Practices in DoClip

- Media tools, links and files are opened with separate arguments, never through a shell. The only scripts are the
  PowerShell helpers that replace the running executable during an update.
- Programs that come with Windows (`curl`, `powershell`, `explorer`) are started by their full path, so a file with the
  same name beside DoClip is never run. `gh` is searched in `PATH`, skipping the app folder and the current folder.
- `yt-dlp`, `ffmpeg` and `ffprobe` come from the path chosen in Settings, then `PATH`, then the folder DoClip manages
  and the usual install locations. The app folder is not searched.
- Updates and the `yt-dlp` installed from Settings are checked against the SHA-256 published with their release before
  they replace anything. Release binaries are not signed yet.
- Builds found on disk are only offered from `DOCLIP_UPDATE_DIR` or a source checkout, never from the folder of the app.
- Vault folder names are normalized strictly to lowercase ASCII `snake_case` inside `exports/`.
- Asset names are sanitized, restricted to 4–128 characters, and checked for global uniqueness.
- Passwords are stored using PBKDF2-HMAC-SHA256 (`ring`).
- Item deletion controls remain hidden and disabled by default at the start of every session until explicitly enabled in Settings.
