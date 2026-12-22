# Release Workflow

DoClip distributes compiled binaries (`.exe` and `.apk`) exclusively through **GitHub Releases** — never committed to Git. All three targets are compiled locally and tagged with the exact same `DOCLIP_BUILD_STAMP` (`dd-MM-yyyy_HH-mm`).

## Build & Publish Command

```powershell
# Build all 3 targets locally (Web + Desktop + Mobile APK)
cmd /c "C:\dev\vault\build-all-release.bat"

# Build all 3 targets and publish directly to GitHub Releases
cmd /c "C:\dev\vault\build-all-release.bat --publish"
```

Environment variables supported by `build-all-release.bat`:

- `DOCLIP_RELEASE_TAG`: GitHub tag (e.g., `v1.3.0`)
- `DOCLIP_BUILD_STAMP`: Optional override stamp (`dd-MM-yyyy_HH-mm`)
- `DOCLIP_RELEASE_TITLE`: Defaults to the tag
- `DOCLIP_RELEASE_NOTES_FILE`: Optional override; by default the notes are the tag's `CHANGELOG.md` section

## Release notes

`CHANGELOG.md` is the source of every release's notes: one line per commit, linked, grouped in Added, Changed, Removed, Fixed and Security. The format, the `scripts/changelog.py` commands and the merge-commit requirement are in `.agents/rules/changelog.md`. Both `release.yml` and `build-all-release.bat --publish` fail when the version has no section.

## Performance Tips on Windows (8 GB RAM)

- Keep `RUSTC_WRAPPER=sccache` enabled.
- Add `<rustc-sysroot>\lib\rustlib\x86_64-pc-windows-msvc\bin` (`rust-lld.exe`) to `PATH`.
- Never run `cargo` across targets in parallel; always build sequentially with `-j 1`.

## Produced Artifacts

- `desktop/doclip-desktop_<stamp>.exe` — Windows 10 GPUI Desktop app (embedded official `.ico` + version metadata)
- `web/doclip-web_<stamp>.exe` — Self-contained Laravel Rust + React Web server
- `mobile/doclip-mobile_<stamp>.apk` — Signed Android APK (Slint Kit + native `VideoView`/`MediaMuxer`)

## In-app update (Windows desktop)

`desktop/src/services/self_update.rs` installs a newer GitHub release from inside the app, so these rules are part of the release contract:

- The asset names `doclip-desktop-windows-x64.exe` (portable copy) and `doclip-setup-<version>-windows-x64.exe` (installed copy) must not change.
- Each asset needs the `digest` (`sha256:...`) and `size` that the GitHub releases API publishes. Without them the app refuses to install and offers the release page.
- The installed copy is recognised by the `AppId` of `packaging/windows/doclip.iss` in its uninstall log; changing it breaks that detection (a unit test compares the two).
- The portable copy is replaced in place: the running `.exe` is renamed to `.old` (deleted on the next start) and the verified download takes its path.
