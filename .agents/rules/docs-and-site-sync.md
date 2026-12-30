---
description: Mandatory synchronization rule keeping design/ (FigCraft), docs/, .agents/skills/, .agents/rules/, site/, and README.md aligned with every feature, UI change, or release.
---

# Rule: Docs, Skills, Rules, Site & FigCraft Sync

Every feature, UI update, CLI/MCP addition, packaging change, or release must keep all product documentation and design sources in sync **in the same delivery/PR** — never leave stale docs, mockups, or landing-page copy behind.

1. **Undocumented UI changes -> Incremental FigCraft sync (`design/v2/`):**
   - Update `design/v2/` via FigCraft **only** when a delivery introduces or changes visible UI elements that are not yet reflected in `design/v2/` (do **not** touch `design/` for backend-only, CLI-only, docs, test, or dependency changes, and do **not** redraw untouched screens from scratch). Edit only the affected screen builders in `design/v2/` (`desktop.py`, `mobile.py`, `ds.py`, etc.), run `python design/v2/build_screens.py check` and regenerate the affected outputs, inspect the updated PNGs, and record the change in `design/v2/README.md` (see `.agents/rules/figcraft-design.md`).
2. **User-facing features -> Commercial Site (`site/`) & Root `README.md`:**
   - Whenever supported platforms, export options, editing tools, installers, CLI commands, MCP tools, or showcased UI change, update `site/src/pages/index.astro` and `site/src/components/` (strictly following `.agents/rules/landing-page-copy.md`: plain everyday language outside `#mcp`, zero horizontal overflow in terminal blocks) and verify `bun run build` in `site/`.
   - **Direct installer download buttons (never `/releases/latest`):** On every release, update `releaseVersion` in `site/src/pages/index.astro` so the Windows (`.exe`), macOS (`.dmg`), Linux (`.deb`), and Android (`.apk`) buttons link directly to `/releases/download/vX.Y.Z/<installer>` with the `download` attribute — never to the GitHub Releases overview page.
   - **Desktop-only screenshots:** Every desktop product screenshot published in `site/public/images/` and referenced in `README.md` MUST always be captured directly from the running native **Desktop app (`doclip-desktop.exe`)** against an isolated AI-generated demo sandbox (never from the web app, never from mockups, and never using the owner's personal library).
   - Keep the root `README.md` accurate on supported sites, headline workflows, CLI/MCP usage, screenshots, and documentation links.
3. **Architecture, pipeline, domain, CLI, MCP, packaging & tests -> `docs/`:**
   - Update the matching guide(s) under `docs/` (`architecture.md`, `database-schema.md`, `domain-doclip.md`, `media-tools.md`, `mcp-server.md`, `release-workflow.md`, `testing-and-debugging.md`, `error-reporting.md`, `mobile-ytdlp-architecture.md`) whenever behavior, schemas, flags, endpoints, or tooling change.
4. **Conventions, workflows & operational guides -> `.agents/rules/`, `.agents/skills/`, `.agents/workflows/`:**
   - Whenever a new recurring workflow, media pipeline capability, packaging requirement, or development invariant is introduced, update the corresponding files in `.agents/rules/`, `.agents/skills/`, and `.agents/workflows/` (plus `AGENTS.md` / `GEMINI.md` when canonical).
5. **Pre-PR gate:** Before opening or merging any `release/vX.Y.Z` PR, explicitly verify that `design/v2/`, `site/`, `README.md`, `docs/`, `.agents/rules/`, and `.agents/skills/` reflect every change introduced since the previous release.
