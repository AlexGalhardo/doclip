# Plan 022: DoClip runs on the iPhone, developed from Windows

> **STANDBY. Do not start this plan.** The owner asked on 2026-12-26 to keep it for a possible
> future decision. It starts only when the owner asks for plan 022 by name. "Execute the plans" or
> "do the next one" does not include it.
>
> **Executor instructions, once it is started**: only stage 1 is ready to execute. Stages 2 and 3
> are outlines and need their own plans, written with what stage 1 taught. Do "Before starting"
> first. If a STOP condition occurs, stop and report. Your reviewer maintains `plans/README.md`.
>
> **Drift check (run first)**: `git diff --stat ee6664f..HEAD -- mobile/src mobile/ui mobile/Cargo.toml mobile/build.rs docs/mobile-ytdlp-architecture.md`
> Plans 001, 002, 003, 017, 018, 020 and 021 change these files, so differences are expected.
> Compare the "Current state" excerpts with the live code; if the described design is gone, STOP.

## Status

- **State**: STANDBY (waits for the owner's decision)
- **Priority**: none while in standby
- **Effort**: stage 1 M, stage 2 L, stage 3 M
- **Risk**: HIGH (the download engine must be rebuilt, and Apple can refuse the app)
- **Depends on**: v0.17.0 released
- **Category**: direction
- **Planned at**: commit `ee6664f`, 2026-12-26

## Why this matters

DoClip runs on Windows, Linux, macOS, the browser and Android, but not on the iPhone. Most of the
Android app is Rust and Slint, which also run on iOS, and since June 2026 an app of this kind has a
way to reach iPhones in Brazil without the App Store.

Two things can make the project not worth doing: the download engine may not work inside an iOS app,
and Apple may refuse the app. Stage 1 tests the first one without spending money.

## What the owner decides

1. Whether to start at all.
2. After stage 1: whether to go on to stage 2.
3. After stage 2: whether to pay the Apple Developer Program and submit the app.

## Current state

### What can be reused

`mobile/` holds about 20,000 lines of Rust and Slint, counting `shared/`: screens, database, sign-in,
rules and translations. The mobile screens already open in a window on Windows, through `app::preview`
in `mobile/src/lib.rs`, so daily work on screens needs neither a Mac nor a phone.

All the platform work goes through one trait, `PlatformBridge` in `mobile/src/mobile.rs:34`:

```rust
pub trait PlatformBridge {
    fn play_video(&self, path_or_url: &str, title: &str, options: &str) -> Result<(), String>;
    fn pick_video(&self, purpose: &str) -> Result<(), String>;
    fn trim_video(&self, input_path: &str, output_path: &str, start_secs: f64, end_secs: f64)
        -> Result<(), String>;
    fn local_download(&self, request_json: &str, output_dir: &str) -> Result<(), String>;
    fn update_ytdlp(&self) -> Result<(), String>;
    // also: configure, pick_image, split_video_60, player_command, request_thumbnail,
    // remote_download, check_pending_share, query_safe_insets, copy_to_clipboard,
    // check_github_release, open_url
}
```

Android implements it in `mobile/src/android.rs`; `PreviewBridge` is the implementation without a
phone. iOS would be a third implementation. The functions that receive results (`handle_video_picked`,
`handle_media_job_finished`, `handle_image_picked`, `handle_shared_link`, `handle_player_state`,
`handle_thumbnail` and others) are plain Rust, but they are compiled only for Android
(`#[cfg(target_os = "android")]` in `mobile/src/mobile.rs` and `mobile/src/mobile/screens.rs`).

### What must be rebuilt

About 2,900 lines of Java in `mobile/android/java/`, plus the 499 lines of `mobile/src/android.rs`:

| Android today | iOS equivalent to evaluate |
| :--- | :--- |
| `LocalYtDlpEngine.java`: Python, `yt-dlp`, QuickJS and FFmpeg as separate programs | The same tools as libraries inside the app |
| `PlayerDialog`, `PlayerSession`, `MiniVideoWindow`, `AspectSurfaceView` | `AVPlayer` |
| `Thumbnails.java` | `AVAssetImageGenerator` |
| Trim, split and file picker in `DoClipActivity.java` | `AVAssetExportSession`, `PHPickerViewController`, `UIDocumentPickerViewController` |
| Share to DoClip | Share extension |

`mobile/Cargo.toml` has two groups: Android, and everything else with `renderer-femtovg`. iOS falls into
the second one today; Slint documents iOS with the Winit backend and the Skia renderer.

## Facts found on 2026-12-26

They change often. "Before starting" says to check them again.

**Building**

- Slint builds iOS apps from Rust and requires macOS, Xcode and XcodeGen. The guide has the full
  `project.yml` and build script, including the scene delegate that iOS 27 requires.
  <https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/ios/>
- The Apple agreement, section 2.6, forbids using Apple SDKs on a computer that is not Apple's. `xtool`
  can build from WSL, but it needs the SDK taken from Xcode, so this plan does not use it.
  <https://developer.apple.com/support/terms/apple-developer-program-license-agreement/>
- GitHub's standard macOS runners are free for public repositories. The labels `macos-26` (Xcode 26) and
  `xcode-27` (Xcode 27) exist.
  <https://docs.github.com/en/billing/managing-billing-for-github-actions/about-billing-for-github-actions>,
  <https://github.com/actions/runner-images/tree/main/images/macos>
- App Store Connect accepts only builds made with Xcode 26 and the iOS 26 SDK, or newer.
  <https://developer.apple.com/news/upcoming-requirements/>
- The owner also has a Mac M1 with 8 GB. Keep it for debugging with a cable; Apple publishes no minimum
  memory for Xcode.

**Running and testing**

- There is no iOS simulator for Windows. The runner has one, and can take screenshots.
- Sideloadly and AltStore install an `.ipa` from Windows with a free Apple ID. The app expires after 7 days,
  and only a few apps are allowed at a time. <https://sideloadly.io/faq>

**Download engine**

- An iOS app cannot start other programs. <https://developer.apple.com/forums/thread/706855>
- CPython supports iOS (PEP 730, tier 3); BeeWare publishes builds.
  <https://peps.python.org/pep-0730/>, <https://github.com/beeware/Python-Apple-support>
- YouTube needs a JavaScript engine in `yt-dlp`. Existing iOS projects use JavaScriptCore or QuickJS inside
  the app, through a `yt-dlp` plugin. <https://github.com/yt-dlp/yt-dlp/wiki/EJS>
- `ffmpeg-kit` was retired. `FFmpegKitNext` continues it as source code only, LGPL 3.0 by default.
  <https://github.com/arthenica/ffmpeg-kit-next>
- Palladium is an iOS downloader made with `yt-dlp`, Python and FFmpeg, and its README lists it on AltStore PAL.
  It shows the idea is possible. It is GPL-3.0 and DoClip is MIT: study it, never copy its code.
  <https://github.com/openapphub/Palladium>

**Distribution**

- App Store rule 5.2.3 forbids apps that download media from YouTube and similar services without permission.
  Expect a refusal there. <https://developer.apple.com/app-store/review/guidelines/>
- Since June 2026 Apple allows other marketplaces in Brazil, on iOS 26.5 or newer, with a smaller review called
  Notarization. A 5% commission applies only to sales.
  <https://www.apple.com/newsroom/2026/06/apple-announces-changes-to-ios-in-brazil/>
- AltStore PAL works in Brazil, the EU and Japan, and accepts developers from anywhere with a paid Apple
  Developer account (99 US dollars a year). The files are hosted by the developer.
  <https://faq.altstore.io/developers/distribute-with-altstore-pal>
- In Apple's page, rule 5.2.3 is **not** marked as part of Notarization. Rule 2.5.2 **is**: an app may not download
  code that changes its features. Assume that `yt-dlp` cannot be updated from inside the app.

**Not confirmed**

- That Notarization accepts DoClip. Palladium is a precedent, not a guarantee.
- That `slint-kit` 0.9.0 compiles for iOS.
- How uploads to App Store Connect work without a Mac. The plan uploads from the macOS runner.

## Before starting

1. The owner asked for this plan by name, has an iPhone for the tests, and v0.17.0 is out.
2. Read again the pages for rules 5.2.3 and 2.5.2, the AltStore PAL guide, the Slint iOS guide and the Xcode
   requirement. Report what changed. If AltStore PAL left Brazil, or 5.2.3 became part of Notarization, STOP.

## Commands you will need

| Purpose | Command | Expected on success |
| :--- | :--- | :--- |
| Screens on Windows | `cargo run` (in `mobile/`) | the app opens in a window |
| Checks | `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, `cargo test -j 1` (in `mobile/`) | exit 0 |
| iOS compile (runner only) | `cargo check --target aarch64-apple-ios-sim --lib` | exit 0 |
| Runner result | `gh run list --branch spike/ios` then `gh run view <id>` | success |

## Stage 1: proof of concept (free)

**Question to answer**: do the current screens open on iOS, and can an iPhone download a video without
starting another program?

Work on the branch `spike/ios`. It is a test: nothing from it goes to `main`. The repository is public, so
the branch and its files are public too: no certificate, Apple ID, password or personal video in it.

**In scope**: `mobile/ios/` (create), `mobile/src/ios.rs` (create), the `cfg` lines in `mobile/src/lib.rs`,
`main.rs`, `mobile.rs` and `mobile/screens.rs`, `mobile/Cargo.toml`, `.github/workflows/ios-spike.yml` (create).

**Out of scope**: Android behaviour, `shared/`, `desktop/`, `web/`, the release workflows, any Apple account,
player, trim, compression and the share extension.

### Step 1: Compile for iOS

Create `.github/workflows/ios-spike.yml` on a macOS runner, started by a push to `spike/ios` (a manual trigger
only works when the file is already on `main`). Give iOS its own dependency group with `backend-winit` and
`renderer-skia`, and run the iOS compile command.

**Verify**: the job passes. If only `slint-kit` fails, report which part and STOP.

### Step 2: Open the screens in the simulator

Add an `IosBridge` that starts as a copy of `PreviewBridge`, with the database in the app's own folder. Follow
the Slint guide for `project.yml` and the build script. In the runner, start a simulator, open the app and save
screenshots as an artifact.

**Verify**: screenshots show the sign-in screen and the library, with text, icons and safe areas correct.

### Step 3: Run Python and `yt-dlp` inside the app

Embed CPython for iOS and the pure-Python `yt-dlp`. Call it as a library on a worker thread and send progress to
the existing handlers, now also compiled for iOS. Keep the limits of
`docs/mobile-ytdlp-architecture.md`: 2 hours at most, checked before the download. Start with a direct link to a
Blender open movie, which needs no JavaScript.

**Verify**: in the simulator, the file is saved and appears in the library.

### Step 4: YouTube on a real iPhone

Add a JavaScript engine through a `yt-dlp` plugin; try JavaScriptCore first, since iOS already has it. Join audio
and video with AVFoundation or an LGPL build of FFmpeg. Do not use x264, which is GPL. Produce an unsigned
`.ipa` as an artifact; the owner installs it from Windows. Do not use the runner to judge YouTube, because it often
refuses data centers.

**Verify**: on the iPhone, three public videos of Blender open movies download with sound, one of them in 1080p.

### Step 5: Report

Write the result in the pull request or in this plan: what worked, size of the `.ipa`, memory used, time of each
download compared with Android, what broke, and a recommendation to go on or stop.

## Stage 2: a complete app (outline)

Only after the owner approves. Write one plan for each item:

- player with mini player and volume; thumbnails and timeline; import from Photos and Files
- trim, split and compression, keeping the rule that the original is never at risk (plan 009)
- downloads that continue in the background (`BGContinuedProcessingTask`, iOS 26 or newer)
- MP3 output; the share extension; Settings without the options that do not exist on iOS
- iOS checks in CI, and iOS in `AGENTS.md` as a fourth target, which changes its three-target rule

## Stage 3: distribution (outline)

Only after the owner approves the yearly cost:

- the owner creates the Apple Developer account and the keys; keys live in GitHub secrets, never in the repository
- signing and upload from the macOS runner
- Notarization, then AltStore PAL, with the files hosted by the project
- a routine for `yt-dlp` fixes, since each one is a new app version
- site, README, privacy text and release notes

## Done criteria

Stage 1 is done when:

- [ ] The workflow compiles the app for iOS and publishes the simulator screenshots
- [ ] A direct link downloads in the simulator, and three YouTube videos download on a real iPhone
- [ ] `cargo fmt`, `clippy` and `test` still pass in `mobile/`, and the Android APK still builds
- [ ] The report has a clear recommendation, and nothing was merged into `main`

## STOP conditions

- The owner did not ask for this plan by name.
- `slint-kit` or another main dependency does not compile for iOS without a fork.
- `yt-dlp` cannot run inside the app, or YouTube still fails after JavaScriptCore and QuickJS were tried.
- A step needs a paid account, an Apple SDK on Windows, or GPL code in the app.

## Maintenance notes

- Each plan that touches `PlatformBridge` changes the work described here. Update the trait excerpt when the plan
  leaves standby.
- YouTube changes often. On Android `yt-dlp` updates itself; on iOS a new version of the app may be needed each time.
  That is the largest recurring cost of this target.
