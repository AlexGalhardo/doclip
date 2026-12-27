# Plan 001: On-device downloads start on Android instead of crashing

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving on. If a
> STOP condition occurs, stop and report. Your reviewer maintains
> `plans/README.md`; do not edit it.
>
> **Drift check (run first)**: `git diff --stat 920554f..HEAD -- mobile/android mobile/tests`
> Commits from other plans may already be there. Compare the "Current state"
> excerpts with the live code; if the described behaviour is gone, STOP.

## Status

- **Priority**: P1
- **Effort**: S
- **Risk**: LOW
- **Depends on**: none
- **Category**: bug
- **Planned at**: commit `920554f`, 2026-12-26

## Why this matters

Issue #12: the first download on Android dies with `OutOfMemoryError: Failed to
allocate a 2037408576 byte allocation`. The ZIP reader reads the wrong bytes and
takes a random number as a size. Every device whose heap cannot take 2 GB fails,
so the main Android feature is broken for them. `OutOfMemoryError` is an `Error`,
not an `Exception`, so the existing `catch` does not stop the crash either.

## Current state

`mobile/android/java/com/alexgalhardo/doclip/LocalYtDlpEngine.java`:

```java
// readZipCentralUnixModes, about line 637
ByteBuffer eocd = ByteBuffer.wrap(tail, eocdPos, 22).order(ByteOrder.LITTLE_ENDIAN);
int totalEntries = eocd.getShort(10) & 0xFFFF;
long cdSize = eocd.getInt(12) & 0xFFFFFFFFL;
long cdOffset = eocd.getInt(16) & 0xFFFFFFFFL;
byte[] cd = new byte[(int) cdSize];
```

`ByteBuffer.wrap(array, offset, length)` only sets the position; absolute reads
such as `getInt(12)` index from the start of the array, not from `eocdPos`.

```java
// ensureInitialized, about line 126: accepts any copy over 100 KB, even a truncated one,
// and never replaces it when a new APK bundles a newer yt-dlp
if (!ytdlp.isFile() || ytdlp.length() < 100_000L) { ... extractBundledYtDlp(context, ytdlp); }

// sanitizeStem, about line 503: replaces accents, although Rust already validated the name
.replaceAll("[^a-zA-Z0-9_\\-\\.\\s]", "_")

// download and updateYtDlp: catch (Exception ex)
```

Python and FFmpeg use a stamp file (`.doclip_stamp`, `readSmallFile`,
`writeSmallFile`); follow that pattern for yt-dlp. The Rust side
(`validate_asset_name` in `shared/domain.rs`) keeps accents and forbids path
separators. `mobile/tests/jni_contract_test.rs` checks Java sources as text with
`include_str!`; there is no JVM test yet. JDK 21 (`javac`, `java`) is on PATH.

Repo conventions that apply: Rust 2024, no `unwrap()` outside tests, errors are
`Result<_, String>` or `laravel::Result`, SQL only through `db::query!` with
captured binds, comments explain *why* and never restate code, 4-space
indentation, LF endings. Unexpected failures go through `shared/telemetry.rs`
(`watch`, `watch_media`, `capture`). `shared/*.rs` is compiled into `desktop`,
`web` and `mobile`, so a change there must build in all three.

## Commands you will need

| Purpose | Command (from the crate folder) | Expected |
| :--- | :--- | :--- |
| Format | `cargo fmt --check` | exit 0 |
| Lint | `cargo clippy --locked -j 1 --all-targets -- -D warnings` | exit 0 |
| Tests | `cargo test --locked -j 1` | all pass |

Never run two cargo commands at once: the repo builds with `-j 1`, one crate at
a time.

## Scope

**In scope**: `mobile/android/java/com/alexgalhardo/doclip/LocalYtDlpEngine.java`, a new `ZipModes.java` beside it, `mobile/android/tests/ZipModesTest.java` (create), `mobile/tests/jni_contract_test.rs`.

**Out of scope**: `DoClipActivity.java` (plans 002 and 003), the bundling script, anything in `shared/`.

## Git workflow

- Work on the branch you were given. One small commit per user-visible change,
  Conventional Commits, header up to 100 characters, lower-case first letter, no
  final period. Example from the log: `fix(mobile): start the bundled yt-dlp engine on phones with a small heap`. The subject of a `feat` or
  `fix` becomes a changelog line, so write what changes for the user.
- Do NOT push, open a PR, or edit `CHANGELOG.md`/`STATUS.md`.

## Steps

### Step 1: Move the central-directory parser to `ZipModes.java`
A package-private final class with no Android imports and one static method
`static Map<String, Integer> read(File file) throws IOException`. Fix the read by
slicing: `ByteBuffer.wrap(tail, eocdPos, 22).slice().order(LITTLE_ENDIAN)`. Before
allocating, reject a central directory that does not fit the file:
`cdOffset + cdSize > len` or `cdSize > 64 MiB` throws an `IOException` naming the
problem. Check each entry's name length against the buffer. Call it from
`LocalYtDlpEngine`.

### Step 2: Test it on the JVM
`mobile/android/tests/ZipModesTest.java`, package `com.alexgalhardo.doclip`, with a
`main` that builds ZIP files in a temp directory and throws `AssertionError` on a
wrong result. Cases: a ZIP with several entries returns the expected modes (write
the external attributes by patching the central directory bytes, since
`java.util.zip` does not set them); a ZIP with an archive comment; a corrupted
size gives `IOException` and not `OutOfMemoryError`; a file with no EOCD gives an
empty map.
**Verify** (from `mobile/android`): `javac -d <temp dir> java/com/alexgalhardo/doclip/ZipModes.java tests/ZipModesTest.java && java -cp <temp dir> com.alexgalhardo.doclip.ZipModesTest` prints `ok`.

### Step 3: Never let an `Error` kill the app
In the download and update entry points, handle `Throwable` for
`OutOfMemoryError`/`LinkageError` the same way as `Exception`: progress reset and
status message. Do not swallow `InterruptedException` differently from today.

### Step 4: Refresh the bundled yt-dlp safely
Extract to a temporary file and rename it. Write a stamp with the APK's version
code and the asset length. Re-extract when the stamp differs, except when an
over-the-air update (`updateYtDlp`) installed the current file: mark that in the
stamp and keep it unless the app version changed since.

### Step 5: Keep validated names
`sanitizeStem` keeps letters and digits of any script; it only strips the
extension and replaces path separators, control characters and `<>:"|?*`. Escape
`%` as `%%` where the stem goes into the yt-dlp output template.

## Test plan

The JVM test above. In `jni_contract_test.rs` add checks that the engine calls `ZipModes.read` and no longer declares `readZipCentralUnixModes`.

## Done criteria

- [ ] The JVM test prints `ok`; with the `.slice()` removed it fails
- [ ] `cargo test --locked -j 1` passes in `mobile/`
- [ ] `grep -n "a-zA-Z0-9_" mobile/android/java/com/alexgalhardo/doclip/LocalYtDlpEngine.java` finds no name filter
- [ ] `git status` shows no file outside the scope list

## STOP conditions

- The method is no longer in `LocalYtDlpEngine.java`.
- A verification fails twice after a reasonable fix attempt.
- The fix needs a file that is out of scope.

## Maintenance notes

No device was available when this was written: someone must confirm a first download on a real phone. CI should run the JVM test (plan 012 leaves a place for it).
