# DoClip Design

| Folder | Content |
| :--- | :--- |
| [`v2/`](./v2/README.md) | The new interface, proposed on 2026-12-26 and waiting for approval: design system, desktop, web, Android and the most used monitor sizes |
| [`legacy/`](./legacy/) | Every earlier round, kept as history |
| [`tools/`](./tools/) | FigCraft MCP client shared by both |

## Legacy: DoClip Design System & 10-Monitor Responsive FigCraft Library

This directory organizes all **FigCraft (`.figcraft`)** design sources and rendered **PNG** previews for DoClip across Desktop, Library, Mobile, and the **10 most used PC monitor resolutions worldwide**.

### Research: Top 10 Worldwide PC Monitor Resolutions (2025/2026)

Synthesized from **StatCounter Global Desktop Stats** and the **Steam Hardware Survey**, including the local development workstation's primary display (**`1366×768`**):

| # | Resolution | Aspect | Market Context | Auto Display Tier | Sidebar (-20%) | Base Font | Library Rail / Preview |
| :-: | :--- | :---: | :--- | :--- | :---: | :---: | :---: |
| 1 | **`1920×1080`** | 16:9 | #1 Global Desktop (~28% StatCounter / ~49% Steam) | `FullHd` | `190 px` | `15.0 px` | `228 px` / `392 px` |
| 2 | **`1536×864`** | 16:9 | #2 StatCounter (~9.0% — Windows 125% HiDPI laptops) | `Standard` | `182 px` | `14.0 px` | `208 px` / `348 px` |
| 3 | **`1366×768`** | 16:9 | #3 StatCounter (~7.5% — **Current Local Monitor**) | `Compact` | `172 px` | `13.0 px` | `192 px` / `316 px` |
| 4 | **`2560×1440`** | 16:9 | #2 Steam (~25% Gaming/Creator) / ~4% StatCounter | `Qhd` | `204 px` | `16.5 px` | `252 px` / `448 px` |
| 5 | **`1280×720`** | 16:9 | #4 StatCounter (~4.8% — HD / 150% scaled laptops) | `Compact` | `168 px` | `12.5 px` | `184 px` / `304 px` |
| 6 | **`1440×900`** | 16:10 | #5 StatCounter (~3.5% — Classic 16:10 displays) | `Standard` | `180 px` | `14.0 px` | `204 px` / `340 px` |
| 7 | **`1600×900`** | 16:9 | ~2.6% StatCounter Office Desktops | `Standard` | `184 px` | `14.5 px` | `212 px` / `356 px` |
| 8 | **`2560×1600`** | 16:10 | ~5.3% Steam Creator / High-DPI 16:10 laptops | `Qhd` | `204 px` | `16.5 px` | `256 px` / `456 px` |
| 9 | **`3840×2160`** | 16:9 | ~4.8% Steam 4K UHD Flagship Monitors | `UltraWide4k` | `216 px` | `18.0 px` | `276 px` / `520 px` |
| 10 | **`3440×1440`** | 21:9 | ~3.2% Steam Ultra-Wide Productivity Monitors | `UltraWide4k` | `212 px` | `17.0 px` | `272 px` / `500 px` |

### Design Standards Applied in `v0.13.0`

- **Subtle Corner Radii:** Cards use `6px` (`rounded-md`) and controls/chips use `4px` (`rounded-sm`) for a crisp, architectural look.
- **20% Slimmer Sidebar:** Expanded sidebar reduced by ~20% across all tiers (`168px`–`216px` vs. previous `236px`–`256px`), freeing horizontal workspace for content and tables.
- **Redesigned Library (`Biblioteca`):**
  - **Preview ALWAYS ON** by default in the dedicated right panel (with `<` / `>` playlist stepping in the preview header).
  - **Bottom Now Playing footer card removed** so the tracklist maximizes vertical scan density.
  - **Streamlined Hero Banner** (removed duplicate Upload / Compress / Manage buttons already present in the page topbar) so track titles remain fully readable even on `1366×768` and `1280×720`.
- **Automatic Background Display Detection:** Both Desktop (Win32 monitor work-area + viewport observer) and Web (`useDisplayProfile`) automatically detect the user's monitor resolution in the background and adjust base font size, sidebar width, panel widths, and stage heights harmoniously.

### Directory Structure

- `design/legacy/library/` — Updated `1366×768` Light & Dark Library showcase (`.figcraft` + `.png`) and Manage Modals.
- `design/legacy/monitors/<rank>-<width>x<height>-<slug>/` — All 10 monitor resolutions, each containing:
  - `doclip-<W>x<H>-all-screens.figcraft` — All 9 DoClip screens (`01-Login`, `02-Home-Vault`, `03-Library`, `04-Download`, `05-Edit-Video`, `06-Split-60s`, `07-History`, `08-MCP`, `09-Settings`) at exact `<W>×<H>` artboard dimensions.
  - `03-library-<W>x<H>.png` — Direct Library render at that resolution.
  - `overview-<W>x<H>.png` — Complete 3×3 overview board of all 9 screens.
  - In `03-1366x768-wxga-current/`, individual 1× PNGs for all 9 screens (`01-login.png` .. `09-settings.png`).
- `design/legacy/desktop/` — Core desktop exploration studies.
- `design/legacy/mobile/` — Android mobile screen designs.

### `legacy/screens-v0.15/` (approved 2026-12-21)

Redesign of **Edit Video**, **60 Seconds** and **History** at `2560×1080` (21:9) plus Android `412×915`: the library picker lives inside each screen, the timeline gets thumbnails, 60s parts can be unchecked, and History offers Edit / Cut 60s per item.

Regenerate with `python design/legacy/screens-v0.15/build_screens.py`. How the FigCraft MCP is used: [`.agents/skills/figcraft-mcp/SKILL.md`](../.agents/skills/figcraft-mcp/SKILL.md).
