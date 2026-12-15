# Release Workflow

MemeVault distributes compiled binaries (`.exe` and `.apk`) exclusively through **GitHub Releases** — never committed to Git. All three targets are compiled locally and tagged with the exact same `MEMEVAULT_BUILD_STAMP` (`dd-MM-yyyy_HH-mm`).

## Build & Publish Command

```powershell
# Build all 3 targets locally (Web + Desktop + Mobile APK)
cmd /c "C:\dev\vault\build-all-release.bat"

# Build all 3 targets and publish directly to GitHub Releases
cmd /c "C:\dev\vault\build-all-release.bat --publish"
```

Environment variables supported by `build-all-release.bat`:

- `MEMEVAULT_RELEASE_TAG`: GitHub tag (e.g., `v1.3.0`)
- `MEMEVAULT_BUILD_STAMP`: Optional override stamp (`dd-MM-yyyy_HH-mm`)
- `MEMEVAULT_RELEASE_TITLE`: Defaults automatically to `"Build DD-MM-YYYY HH:mm"`
- `MEMEVAULT_RELEASE_NOTES_FILE`: Optional Markdown file for release notes

## Performance Tips on Windows (8 GB RAM)

- Keep `RUSTC_WRAPPER=sccache` enabled.
- Add `<rustc-sysroot>\lib\rustlib\x86_64-pc-windows-msvc\bin` (`rust-lld.exe`) to `PATH`.
- Never run `cargo` across targets in parallel; always build sequentially with `-j 1`.

## Produced Artifacts

- `desktop/memevault-desktop_<stamp>.exe` — Windows 10 GPUI Desktop app (embedded official `.ico` + version metadata)
- `web/memevault-web_<stamp>.exe` — Self-contained Laravel Rust + React Web server
- `mobile/memevault-mobile_<stamp>.apk` — Signed Android APK (Slint Kit + native `VideoView`/`MediaMuxer`)
