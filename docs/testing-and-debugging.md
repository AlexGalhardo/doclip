# Testing and Debugging

## Unit & Integration Tests (Sequential `-j 1`)

Always execute targets sequentially on 8 GB RAM Windows machines to prevent concurrent linkers from exhausting memory:

```powershell
# 1. Build Web frontend assets
cmd /c "set PATH=%USERPROFILE%\.bun\bin;%PATH% && cd /d C:\dev\vault\web && bun run build"

# 2. Web crate (fmt, clippy, unit + HTTP/API integration tests)
cmd /c "cd /d C:\dev\vault\web && cargo fmt --check && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1"

# 3. Desktop crate (fmt, clippy, unit + FFmpeg integration + offline E2E)
cmd /c "cd /d C:\dev\vault\desktop && cargo fmt --check && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1"

# 4. Mobile crate (fmt, clippy, unit + MobileBackend integration)
cmd /c "cd /d C:\dev\vault\mobile && cargo fmt --check && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1"
```

## Full End-to-End Suite (Local FFmpeg + 5 Live Platforms)

Run the complete E2E suite via [`run-e2e-real.bat`](../run-e2e-real.bat) (or directly with Cargo):

```powershell
# Offline E2E (isolated TempDir: 12 vaults, linked categories, upload archiving, trim+crop, MP4->MP3, 60s split, rename+move, i18n)
cmd /c "cd /d C:\dev\vault\desktop && cargo test -j 1 --test e2e_platforms_test -- --nocapture"

# Live E2E (real downloads on YouTube, X.com, Reddit, Instagram, TikTok + direct MP3 + extraction + edit + rename/move)
cmd /c "cd /d C:\dev\vault\desktop && cargo test -j 1 --test e2e_platforms_test -- --ignored --nocapture"
```

Optional URL overrides for live E2E: `E2E_YOUTUBE_URL`, `E2E_X_URL`, `E2E_REDDIT_URL`, `E2E_INSTAGRAM_URL`, `E2E_TIKTOK_URL`, and `MEMEVAULT_COOKIES_FILE`.

## Debugging Tips

- **Desktop `--version` check:** Run `desktop\memevault-desktop_<stamp>.exe --version` to verify build stamp and version metadata.
- **Skip auto-upgrade check:** Launch Desktop with `--no-auto-upgrade` during local debugging.
- **Clean isolated tests:** Passing a `TempDir`-rooted `db_path` to `DesktopBackend::boot` automatically isolates `exports/`, `uploads/`, and `thumbnails/` inside the temporary workspace so repository folders stay clean.
