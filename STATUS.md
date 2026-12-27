# STATUS — DoClip

**Updated at:** 27/12/2026 14:40 BRT (`America/Sao_Paulo`)
**Version:** `v0.18.0` ready for merge in PR #19 (`release/v0.18.0` -> `main`; `v0.17.1` currently published)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Completed in `v0.18.0`

- **Learn screen across Desktop, Web, and Android (`8ff169a`, `8b310e9`, `6614727`, `6d08e59`, `1f5e8c4`):**
  - Shared educational guide (`shared/learn.rs`) explaining all supported video, audio, and subtitle formats with real measured sizes and a subtitle tutorial in English, Português, and Español.
  - Added **Learn** entry to the sidebar on Desktop and Web and inside Settings on Android.
- **Repeat button across Desktop, Web, and Android (`689f964`, `0c11593`, `3dfa42b`, `07b9e4f`):**
  - Persisted `repeat` preference across sessions and translated its label (`en`/`pt`/`es`).
  - Added Repeat toggle button to Desktop inline/mini players, Web player (respecting trim-range loops), and Android native players (`PlayerDialog`, `MiniVideoWindow`, and Slint `MiniAudioBar`, safely disabling looping during paused-frame priming).
- **Android Settings navigation fix (`3bd1eb7`):**
  - Fixed back-button navigation out of Settings after visiting the Changelog screen.
- **Refreshed design, commercial site, and README (`e2edb21`, `faced16`, `30560b5`, `0dab06d`, `1c2f87e`):**
  - Replaced demo film footage with AI-generated pictures across Learn, `design/`, `site/`, and `README.md`, updated screenshots and copy to showcase the Learn screen and Repeat button, and removed the example YouTube URL from the Agent section of the landing page.

## Quality & Tests Verified for `v0.18.0`

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `web/` frontend | `bun run typecheck`, `bun run test` (57 tests), `bun run build` | OK |
| `site/` | `bun run build` (Astro 7.5 + Tailwind v4) | OK |
| `mobile/` Java | `javac -Xlint:all,-deprecation` against `android-35/android.jar` | OK (0 errors) |
| `mobile/` Rust | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1` | OK (0 warnings) |
| `web/` Rust | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1` | OK (0 warnings) |
| `desktop/` Rust | `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, `cargo test --locked -j 1` (incl. FFmpeg E2E, MCP, store, playlist jobs) | OK (0 warnings) |
| `CHANGELOG.md` | `python scripts/changelog.py check 0.18.0` | OK |

## Next steps (owner)

1. Review and merge PR #19 (`chore(release): v0.18.0`, recommended: **Create a merge commit** to keep every commit link in `CHANGELOG.md` intact on `main`).
2. Tag and push `v0.18.0` on `main` to publish the Windows, Linux, and macOS release assets.
3. Optionally build and upload the signed Android APK (`doclip-android-arm64.apk`) and test on a physical Android device.
