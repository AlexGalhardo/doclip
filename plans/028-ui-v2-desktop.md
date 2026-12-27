# Plan 028: The desktop version uses the new interface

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
- **Depends on**: 011, 026
- **Category**: direction

**Renders**: `desktop-2560x1080/*.png`, `monitors/*/*.jpg`, `tema-claro/*.png`, `00-design-system.png`.
Follow the GPUI Kit components already used; extend `desktop/src/ui/common.rs` instead of styling in each screen.

## Steps, one commit or more for each

1. **Theme**: `apply_theme_and_zoom` reads `shared/design.rs`. Remove the helpers that turn status colours white. Embed Inter
   if its licence file ships with it and the binary grows by less than 2 MB; otherwise keep the system font and say so.
2. **Base components** in `desktop/src/ui/`: the same set as the web, with the same names. Every icon is served by the mechanism of
   plan 011, and its test covers the new ones.
3. **Sizes**: `DisplayProfile` gives the widths and text sizes of `View` and `MONITORS` in `design/v2`. Keep the zoom setting
   and the 21:9 rules. Update its tests.
4. **Shell**: seven entries, user menu, collapse still available.
5. **Library** replaces Home and Library. Keep the MP3 queue, the mini player, previous and next, F11 and every shortcut.
6. **Edit playlist** dialog; **Download** as one page; **Edit** and **60 seconds** with the picker first; **History**;
   **Assistants** (the MCP screen, with the same server controls and every setup option that exists); **Settings**; **Sign in**.
7. Delete unused screens, helpers and i18n keys.

## Verification

- fmt, clippy and tests in `desktop/`
- Do not open the app yourself. Build it, and list for the reviewer what to click and compare on each screen.
- Rebuilding all rows on each video frame is a known cost: the new list must not be slower. Say how you checked.

## STOP conditions

- A GPUI Kit component cannot do what the design needs without a fork.
