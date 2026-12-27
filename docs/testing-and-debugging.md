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

Optional URL overrides for live E2E: `E2E_YOUTUBE_URL`, `E2E_X_URL`, `E2E_REDDIT_URL`, `E2E_INSTAGRAM_URL`, `E2E_TIKTOK_URL`, and `DOCLIP_COOKIES_FILE`.

## Auditable Live Site Check (Zero Cookies)

Run the manual multi-link audit across all 5 platforms without cookies (never executed by CI):

```powershell
cd C:\dev\doclip\desktop
cargo test --test live_sites_test -- --ignored --nocapture
```

It tests the public URLs in [`desktop/tests/live_sites.json`](../desktop/tests/live_sites.json) (MP4 + 1 MP3 per site, plus every Reddit link form: post, short link, `v.redd.it`, post with sound, post linking to YouTube, and post without a video) and writes full JSON + Markdown reports (timing, size, SHA-256, codecs, resolution, duration) to git-ignored `logs/site-check/<stamp>.{json,md}`.

### Latest Recorded Run (2026-12-27, DoClip `0.16.0`, `yt-dlp 2026.08.19`, no cookies)

| Site | MP4 Passed | MP3 Passed | Special Checks | Disappeared | Failed |
| :--- | ---: | ---: | :--- | ---: | ---: |
| YouTube | 4/4 | 1/1 | `watch?v=`, `youtu.be` | 0 | 0 |
| X.com | 4/4 | 1/1 | `x.com`, `twitter.com` | 0 | 0 |
| Reddit | 5/5 | 1/1 | post, `redd.it`, `v.redd.it`, audio, YouTube link, no-video (`ExpectedNoVideo`) | 0 | 0 |
| Instagram | 4/4 | 1/1 | `reel/`, `p/` | 0 | 0 |
| TikTok | 4/4 | 1/1 | 4 public clips | 0 | 0 |

## Debugging Tips

- **Desktop `--version` check:** Run `desktop\doclip-desktop_<stamp>.exe --version` to verify build stamp and version metadata.
- **Skip auto-upgrade check:** Launch Desktop with `--no-auto-upgrade` during local debugging.
- **Clean isolated tests:** Passing a `TempDir`-rooted `db_path` to `DesktopBackend::boot` automatically isolates `exports/`, `uploads/`, and `thumbnails/` inside the temporary workspace so repository folders stay clean.
