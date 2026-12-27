# Plan 017: The APK is an optimized release build with one permanent signature

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- mobile/build-apk.bat mobile/scripts mobile/android/AndroidManifest.xml mobile/Cargo.toml build-all-release.bat docs/release-workflow.md`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: HIGH
- **Depends on**: 001, 002, 003, 021
- **Category**: security
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

The published APK is a debug build: larger, slower and open to anyone with a cable, who can
read the app's private files. Releases were also signed with two different certificates,
and Android refuses to update across them unless the user uninstalls, which deletes
their library.

## Current state

Decision (2026-12-26, delegated by the owner): **keep the certificate of v0.16.0** as the
permanent one, moved to its own keystore. Its SHA-256 is
`e41990129c32f7b4ef49abb12ff9175703bfdca0e28c81d4ffedaf3d62efac5b`, checked on the
published v0.16.0 APK. Whoever has v0.14.0 or v0.16.0 updates without uninstalling. The
app is not on Google Play, so the "Android Debug" name in the certificate is harmless.

- `mobile/android/AndroidManifest.xml:11` `android:debuggable="true"`; line 13
  `android:usesCleartextTraffic="true"`.
- `mobile/build-apk.bat`: `cargo apk2 build --target aarch64-linux-android --lib`, then
  copies `target\debug\apk\doclip-android.apk`.
- `mobile/scripts/bundle-ytdlp-apk.ps1:119-135` signs with `DOCLIP_ANDROID_KEYSTORE`,
  `_KS_PASS`, `_KEY_ALIAS`, `_KEY_PASS`, and silently falls back to the machine's debug keystore.
- `mobile/Cargo.toml` has no `[profile.release]`; `desktop/Cargo.toml` has one to copy.
- The optional LAN bridge uses plain HTTP; `docs/mobile-ytdlp-architecture.md` says the
  server refuses it today, so cleartext is not needed by anything that works.

Repo conventions that apply: Rust 2024, no `unwrap()` outside tests, errors are
`Result<_, String>` or `laravel::Result`, SQL only through `db::query!` with
captured binds, comments explain *why* and never restate code, 4-space
indentation, LF endings. Unexpected failures go through `shared/telemetry.rs`
(`watch`, `watch_media`, `capture`). `shared/*.rs` is compiled into `desktop`,
`web` and `mobile`, so a change there must build in all three.

## Commands you will need

| Purpose | Command (from the crate folder) | Expected |
| :--- | :--- | :--- |
| Android tests | `cargo test --locked -j 1` (in `mobile/`) | all pass |
| APK | `cmd /c mobile\\build-apk.bat` with `ANDROID_HOME` set to an SDK that has platform 35 | APK written |
| Certificate | `apksigner verify --print-certs <apk>` | the SHA-256 above |

Never run two cargo commands at once: the repo builds with `-j 1`, one crate at
a time.

## Scope

**In scope**: The files in the drift check, plus `mobile/tests/jni_contract_test.rs`.

**Out of scope**: Creating, copying, reading or printing any keystore or password: the reviewer does that. Publishing.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(mobile): sign every apk with the same certificate`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Sign or stop
Remove the silent fallback. Without `DOCLIP_ANDROID_KEYSTORE`, stop with a message that says
which variables are needed. `DOCLIP_ALLOW_DEBUG_SIGNING=1` allows a local test build and
prints that it must not be published. Pass passwords to `apksigner` as `env:NAME`, never on
the command line, and never print them.

### Step 2: Check the certificate
After signing, compare the certificate's SHA-256 with the constant above, kept in the script,
and fail if it differs, except in a local test build.

### Step 3: Build in release
Add `[profile.release]` like the desktop one and build with `--release`. Keep JNI symbols: the
native methods are looked up by name. A local test build may keep the debug profile.

### Step 4: Close the debug doors
`android:debuggable="false"` and `usesCleartextTraffic="false"`. If `cargo apk2` overrides either
for a profile, find where. Hide the LAN address field in Settings, since it cannot work.

### Step 5: Document
In `docs/release-workflow.md`: the variables, the fingerprint, that losing the key means users can
never update again, and that the owner must keep a backup outside this computer.

## Test plan

In `jni_contract_test.rs`: the manifest is not debuggable and has no cleartext; the signing script has no debug fallback outside the opt-in.

## Done criteria

- [ ] `cargo test` passes in `mobile/`
- [ ] A build without the variables stops before signing
- [ ] With `DOCLIP_ALLOW_DEBUG_SIGNING=1` an APK is produced and its size is reported next to the 134.9 MB of v0.16.0
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- The release profile drops the exported JNI functions.
- Something that works today needs cleartext HTTP.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

The reviewer creates the keystore, builds the real APK, installs it over v0.16.0 in the emulator and checks that the library is still there.
