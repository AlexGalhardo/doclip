# Plan 027: The web version uses the new interface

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
- **Depends on**: 026
- **Category**: direction

**Renders**: `desktop-2560x1080/*.png`, `monitors/*/*.jpg`, `tema-claro/*.png`, `00-design-system.png`.
Use the `modern-web-guidance` skill before each kind of UI you touch (dialogs, tables, forms, focus, container queries).

## Steps, one commit or more for each

1. **Base components** in `web/resources/js/components/ui/`: Button, IconButton (name required), Field, Select, Segmented,
   Chips, Switch, Checkbox, Tag, Panel, Menu, Dialog, StatusBar and Row with the handle. Native elements first.
2. **Shell** (`AppLayout`): five main entries plus Assistants and Settings; user menu with theme and sign out. Show
   Assistants only if the web has something to show there; today the MCP screen exists only on the desktop.
3. **Library**: Home and Library become one page at `/biblioteca`; `/vault` redirects and keeps its query. Playlists with
   covers, categories, search, format filter, list, player panel with the actions and details, link bar on top. Columns
   leave in the order of `clip_rows` in `design/v2/desktop.py`, and the clip name is never cut to a few letters.
4. **Edit playlist** dialog from the `...` of a playlist, instead of the numbered steps of the manage window. Categories
   get the same treatment. Keep the confirmations of plan 013.
5. **Download**: one page at `/download`; the platform comes from the link, with `detect_from_url` on the server and the
   same rule on the client. `/download/{platform}` redirects. The form appears after the link is recognised.
6. **Edit** and **60 seconds**: first the large picker, then the workspace. `Change video` returns to the picker.
7. **History**: filter chips, grouped by day, organisation events in one line.
8. **Settings**: index at the left, rows with the control at the right. Sections as in the render.
9. **Sign in**, create account, recover and two-factor, with the film stills beside the form. Bundle at most six WebP
   images, 150 KB in all, from `design/v2/img`, and credit them in Settings: "Stills: Blender Foundation, CC BY".
10. Delete the old overrides in `app.css`, unused components, styles and i18n keys.

## Verification

- `bunx tsc --noEmit`, `bun test`, `bun run build`; fmt, clippy and tests in `web/`
- Run the built app with a temporary copy of a demo library and take screenshots at 1280x720, 1366x768, 1536x864, 1920x1080,
  2560x1080 and 2560x1440, dark and light. Compare each with its render and list the differences.
- At every size: no sideways scroll, no clipped text, no text under 12 px, no control without a name.

## STOP conditions

- A route change would break a link saved in history or used by the desktop or Android app.
