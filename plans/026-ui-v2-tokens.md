# Plan 026: One set of design tokens for the three versions

> **Executor instructions**: read this whole file, `design/v2/README.md`, `design/v2/ds.py` and every render named
> here before writing code. If a STOP condition occurs, stop and report. Your reviewer maintains `plans/README.md`;
> do not edit it.
>
> **Approved design**: the owner approved `design/v2/` on 2026-12-26 for v0.17.0. The renders and the layout numbers in
> `design/v2/*.py` are in `C:/dev/doclip/design/v2` (read only for you).

## Status

- **Priority**: P1
- **Effort**: S
- **Risk**: LOW
- **Depends on**: 015
- **Category**: direction
- **Planned at**: commit `da3df60`, 2026-12-26

## Why this matters

Colours live in three places with different values. In the web they are a list of `!important` overrides of Tailwind's
palette, and in the dark theme errors, warnings and success are all white.

## Steps

1. Create `shared/design.rs`: the neutral and status colours of `DARK` and `LIGHT` in `design/v2/ds.py`, the text sizes
   (28, 21, 17, 15, 14, floor 12), radii (6 and 8), spacing, and control heights. Plain constants and one struct, no
   dependency. The accent stays in `AccentColor`, which the user picks; `soft` comes from its tone.
2. Contrast tests over every pair used for text and borders, in both themes, with the six accents for the button text.
   When an accent fails on a surface, report the numbers; do not change the user's colours silently.
3. Web: declare the tokens as CSS variables in `web/resources/css/app.css` and expose them to Tailwind v4 with
   `@theme inline` (`bg-surface`, `text-muted`, `border-line`, `text-danger` and so on). Do not remove the old overrides
   yet: plan 027 deletes them when no screen uses them.
4. A test in `web/` reads `app.css` and compares each variable with `shared/design.rs`, so the two cannot drift.
5. Commit alone, as `feat(design): add one set of colors, sizes and spacing for the three apps`: the other lanes will
   cherry-pick it.

## Done criteria

- [ ] fmt, clippy and tests pass in `web/`; `tsc`, `bun test` and `bun run build` pass
- [ ] No screen changed

## STOP conditions

- A token pair fails contrast in the approved palette.
