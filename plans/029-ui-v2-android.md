# Plan 029: The Android version uses the new interface

> **Executor instructions**: read this whole file, `design/v2/README.md`, `design/v2/ds.py` and every render named
> here before writing code. If a STOP condition occurs, stop and report. Your reviewer maintains `plans/README.md`;
> do not edit it.
>
> **Approved design**: the owner approved `design/v2/` on 2026-12-26 for v0.17.0. The renders and the layout numbers in
> `design/v2/*.py` are in `C:/dev/doclip/design/v2` (read only for you).

## Rules for every screen

- **Nothing that works today may disappear.** Before changing a screen, list its actions, shortcuts, filters, errors and
  empty states from the code. Each one must have a place in the new screen, in its `...` menu, or in your report.
- **Nothing invented.** When a render shows something the app cannot do or know (time left, a cancel button, a date),
  leave it out and report it. Do not add backend features.
- Names, numbers and texts in the renders are examples. Texts go through i18n in en, pt and es, in plain words: no
  `snake_case`, `SQLite`, `Vault`, `asset`, `JSON-RPC` or folder syntax shown to people.
- One primary button per screen, in the accent colour. Selection uses the soft accent and the handle at the left edge.
- Status colours have meaning in both themes: error, warning, done, information. Never colour alone: an icon and words too.
- No text under 12 px. Contrast at least 4.5:1 for text and 3:1 for control borders, in both themes and with all six accents.
- Keyboard: everything reachable, visible focus, Esc closes what opened, focus returns to the opener.
- Reduced motion is respected. No new dependency.

## Status

- **Priority**: P1
- **Effort**: L
- **Risk**: MED
- **Depends on**: 017, 026
- **Category**: direction

**Renders**: `android-412x915/*.png` and the Android files in `tema-claro/`.

## Steps, one commit or more for each

1. **Tokens** as a Slint global, with a test that compares them with `shared/design.rs`. Split `mobile/ui/app.slint` (5,400
   lines) into one file for each screen plus the components, without changing behaviour, as its own commit.
2. **Base components**: buttons, fields, chips, switch, clip row, bottom sheet, tab bar. Touch targets of 48 dp or more.
3. **Navigation**: five tabs, settings from the gear, no side menu. The system back key closes sheets first.
4. **Library** with playlist covers, one row for each clip and its actions in a bottom sheet instead of four buttons on every
   row; mini player above the tabs.
5. **Watch** (native player keeps working; restyle only what is ours), **Download** with progress and errors in place, **Edit**
   without the framing chips, because the export ignores them, **60 seconds**, **History**, **Settings**, **Sign in**.
6. Safe areas, keyboard open, rotation, font scale of 130% and the light theme on every screen.
7. Delete unused components and texts.

## Verification

- fmt, clippy and tests in `mobile/`; the Android target compiles; `javac` passes
- Render each screen in a hidden or preview window at 412x915 and compare it with its design. List the differences.
- The reviewer checks on the emulator.

## STOP conditions

- The split of `app.slint` changes how Slint builds for Android.
