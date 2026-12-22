---
name: figcraft-mcp
description: Operational guide for creating DoClip mockups with the FigCraft MCP (figcraft-cli mcp), headless, confined to design/. Use for any screen design, redesign, wireframe or PNG export of the UI.
---

# Skill: FigCraft MCP

## Where it lives (Windows)

| Binary | Role |
| :--- | :--- |
| `C:\Program Files\ArtCraft\FigCraft\figcraft-cli.exe` | **Use this.** `mcp` serves MCP on stdio; `run <script.json>` runs commands headless. |
| `C:\Program Files\ArtCraft\FigCraft\figcraft.exe` | The GUI app. Not needed. |
| `%LOCALAPPDATA%\Programs\ArtCraft Launcher\craft-ai-mcp.exe` | Suite-wide MCP. Answers "AI agents are turned off" until the user enables the launcher switch (it did not take effect on 2026-12-21). |

FigCraft is not registered in Claude Code (`claude mcp list`), so drive it with `design/tools/figcraft_mcp.py`. `FIGCRAFT_CLI` overrides the binary path.

```bash
python design/tools/figcraft_mcp.py tools
echo '{"tool":"list_commands","args":{}}' | python design/tools/figcraft_mcp.py
python design/screens-v0.15/build_screens.py   # rebuild the v0.15 mockups
```

## Server invocation

```
figcraft-cli mcp --headless --automation-read-root <abs>/design --automation-write-root <abs>/design
```

Both roots are required and must exist. The session is **in memory, per process**: create, `export` and `save_file` in one run, or `open_file` the `.figcraft` again.

## Tools that matter (27 in total)

| Tool | Use |
| :--- | :--- |
| `create_node` | Builds a whole screen in one call via nested `children`. |
| `batch`, `run_command`, `list_commands` | Every menu command; `batch` is one undo step. |
| `set_properties` | Edit fills, strokes, radius, auto layout. |
| `inspect_document`, `get_node`, `design_context` | Read a design back before implementing it. |
| `screenshot`, `export` | PNG preview / file export. |
| `open_file`, `save_file` | `.figcraft` I/O, inside the roots only. |

## `create_node` shape

```json
{"type": "frame", "name": "edit-video", "x": 0, "y": 0, "width": 2560, "height": 1080,
 "props": {"fill": "#0b0d10", "clip": true},
 "children": [
   {"type": "rectangle", "x": 0, "y": 0, "width": 265, "height": 1080, "props": {"fill": "#101317", "cornerRadius": 6}},
   {"type": "text", "x": 28, "y": 86, "text": "Início", "props": {"fill": "#f4f6f8", "fontSize": 18, "fontFamily": "Inter", "fontStyle": "Semi Bold"}},
   {"type": "vector", "x": 40, "y": 40, "path": "M0 0 L20 10 L0 20 Z", "closed": true, "props": {"fill": "#ffffff"}}
 ]}
```

Child coordinates are relative to the parent frame.

## Gotchas

- Gradients go in `fills` (`[{"type":"linearGradient","stops":["#a","#b"]}]`); `fill` accepts only a colour.
- `outline: true` cannot be combined with `fields`.
- Text colour is the node's `fill`. Text hugs its content unless `width` is set.
- `export` takes `{"ids": [id], "format": "png", "path": "<abs path inside design/>"}`.
- Always open the exported PNGs and look at them before asking the user to approve.

## Design tokens used in v0.15

Background `#0b0d10`, sidebar `#101317`, card `#14181d`, raised `#1b2027`, line `#272e37`, text `#f4f6f8`, muted `#9aa4b2`, accent `#1db954` (user-selectable), accent soft `#123322`, font Inter, radius 6 px.
