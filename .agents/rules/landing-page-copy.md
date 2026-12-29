---
description: Plain-language copywriting rule for the commercial landing page in site/ — avoid technical jargon for general audiences.
---

# Rule: Landing Page Copywriting (`site/`)

1. **Write for everyday users, not developers:** Avoid internal engineering and toolchain jargon on the commercial landing page (`site/src/pages/`), because general non-technical visitors do not know or care about implementation details.
2. **Terms to avoid in user-facing headlines, tabs, captions, and feature cards:**
   - Do not expose tool/library/stack names such as `FFmpeg`, `yt-dlp`, `SQLite`, `Rust`, `GPUI Kit`, `Slint Kit`, `Laravel Rust`, `React`, `HTTP Range`, `Inno Setup`, `snake_case`, `NLE`, `timestamps`, `telemetry`, or `metadata` in general copy.
   - Use clear outcome-focused phrasing instead (e.g., **"Video Visual Crop & Trim"** instead of `"FFmpeg Visual Crop & Trim"`, **"simple, organized folders"** instead of `"snake_case exports/ subdirectories in SQLite"`, **"fast native app"** instead of `"Rust + GPUI Kit + Slint Kit"`).
3. **Scoped developer section exception:** Technical terms (such as MCP, JSON-RPC, CLI commands, and localhost URLs) are allowed **only** inside the dedicated AI-agent/developer `#mcp` section at the bottom of the page, where the audience is explicitly developers configuring AI coding agents.
4. **No horizontal overflow in code/terminal blocks:** Any terminal or command snippet on the landing page must use word wrapping (`whitespace-pre-wrap break-words`) so visitors never face awkward horizontal scrollbars.
5. **Stay in sync with every release:** Whenever supported sites, export formats, editing features, CLI/MCP commands, or showcased screens change, update `site/src/pages/index.astro`, `site/src/components/`, and `README.md` in the same PR and verify `bun run build` in `site/` (see `.agents/rules/docs-and-site-sync.md`).
6. **Product screenshots always from the native Desktop app:** All desktop screenshots in `site/public/images/` (and mirrored in `README.md`) MUST be captured directly from the current **Desktop app (`doclip-desktop.exe`)** running with AI-generated demo footage in an isolated sandbox — never from the web version and never exposing the owner's personal files.
