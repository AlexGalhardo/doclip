# Release Workflow

DoClip distributes compiled binaries (`.exe` and `.apk`) exclusively through **GitHub Releases** — never committed to Git. All three targets are compiled locally and tagged with the exact same `DOCLIP_BUILD_STAMP` (`dd-MM-yyyy_HH-mm`).

## Build & Publish Command

From the root of the repository:

```powershell
# Build all 3 targets locally (Web + Desktop + Mobile APK)
cmd /c build-all-release.bat

# Build all 3 targets and publish directly to GitHub Releases
cmd /c "build-all-release.bat --publish"
```

Environment variables supported by `build-all-release.bat`:

- `DOCLIP_RELEASE_TAG`: GitHub tag (e.g., `v1.3.0`)
- `DOCLIP_BUILD_STAMP`: Optional override stamp (`dd-MM-yyyy_HH-mm`)
- `DOCLIP_RELEASE_TITLE`: Defaults to the tag
- `DOCLIP_RELEASE_NOTES_FILE`: Optional override; by default the notes are the tag's `CHANGELOG.md` section

## Android signing

`mobile/build-apk.bat` builds the APK with the `release` profile and `mobile/scripts/sign-apk.ps1` signs it. Without a key the build stops before compiling. Set these in the shell that runs the build, never in a file of this repository:

| Variable | Value |
| :--- | :--- |
| `DOCLIP_ANDROID_KEYSTORE` | Path of the keystore, outside the repository |
| `DOCLIP_ANDROID_KS_PASS` | Password of the keystore, as plain text (no `pass:` prefix) |
| `DOCLIP_ANDROID_KEY_ALIAS` | Name of the key inside the keystore |
| `DOCLIP_ANDROID_KEY_PASS` | Password of the key; only when it differs from the keystore's |

Every published APK carries the same certificate, the one of v0.16.0. The script compares it after signing and fails when it differs. Its SHA-256 is:

```text
e41990129c32f7b4ef49abb12ff9175703bfdca0e28c81d4ffedaf3d62efac5b
```

Android only installs an update signed with the certificate of the installed app. **If the key is lost, nobody can ever update again**: each user would have to uninstall, which deletes the library. The owner must keep a backup of the keystore and its passwords outside this computer.

For a local test, `DOCLIP_ALLOW_DEBUG_SIGNING=1` signs with this computer's debug key and skips the certificate check. That APK must not be published.

To read the certificate of an APK: `apksigner verify --print-certs <apk>`.

## Release notes

`CHANGELOG.md` is the source of every release's notes: one line per commit, linked, grouped in Added, Changed, Removed, Fixed and Security. The format, the `scripts/changelog.py` commands and the merge-commit requirement are in `.agents/rules/changelog.md`. Both `release.yml` and `build-all-release.bat --publish` fail when the version has no section.

## Performance Tips on Windows (8 GB RAM)

- Keep `RUSTC_WRAPPER=sccache` enabled.
- Add `<rustc-sysroot>\lib\rustlib\x86_64-pc-windows-msvc\bin` (`rust-lld.exe`) to `PATH`.
- Never run `cargo` across targets in parallel; always build sequentially with `-j 1`.

## Produced Artifacts

- `doclip-setup-<version>-windows-x64.exe` — Windows x64 installer built with **Inno Setup 7.1.1+** (`packaging/windows/doclip.iss`), bundling `doclip-desktop.exe`, `doclip.exe` (with optional user `PATH` task), and `doclip-web.exe`
- `desktop/doclip-desktop_<stamp>.exe` / `doclip-desktop-windows-x64.exe` — Portable Windows GPUI Desktop app (embedded official `.ico` + version metadata)
- `doclip-cli-windows-x64.exe` — Standalone `doclip` CLI binary
- `web/doclip-web_<stamp>.exe` / `doclip-web-windows-x64.exe` — Self-contained Laravel Rust + React Web server
- `mobile/doclip-mobile_<stamp>.apk` / `doclip-android-arm64.apk` — Signed Android APK (Slint Kit + native `VideoView`/`MediaMuxer`)

### Auditable Localhost Windows Installer Test

Before publishing a Windows release, run the isolated end-to-end Inno Setup 7.1.1+ audit script (never touches the user's real installation or `PATH`):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\packaging\windows\test-installer.ps1 -ReportPath .\dist\installer-audit.json
```

It compiles `packaging/windows/doclip.iss`, runs a silent isolated install, verifies SHA-256 parity of all 3 bundled executables, executes `doclip-desktop.exe --version` and `doclip.exe` (`version`, `sites`, `stats`, `history --export pdf`), runs silent uninstall, and asserts zero leftover files.

## In-app update (Windows desktop)

`desktop/src/services/self_update.rs` installs a newer GitHub release from inside the app, so these rules are part of the release contract:

- The asset names `doclip-desktop-windows-x64.exe` (portable copy) and `doclip-setup-<version>-windows-x64.exe` (installed copy) must not change.
- Each asset needs the `digest` (`sha256:...`) and `size` that the GitHub releases API publishes. Without them the app refuses to install and offers the release page.
- The installed copy is recognised by the `AppId` of `packaging/windows/doclip.iss` in its uninstall log; changing it breaks that detection (a unit test compares the two).
- The portable copy is replaced in place: the running `.exe` is renamed to `.old` (deleted on the next start) and the verified download takes its path.
