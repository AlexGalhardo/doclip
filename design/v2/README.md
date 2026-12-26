# UI v2 (approved on 2026-12-26)

Proposal of 2026-12-26 for every screen of DoClip, made with the FigCraft MCP (0.21.0). It goes into the app in v0.17.0 (plans 026 to 029).

| Path | Content |
| :--- | :--- |
| `00-design-system.png` | Colours, text, components, states, icons, words and measures |
| `desktop-2560x1080/` | The ten desktop and web screens, and the editable `.figcraft` with every frame, Android included |
| `android-412x915/` | The ten Android screens |
| `tema-claro/` | Light theme samples |
| `monitors/` | The same screens, in JPG, with an editable `.figcraft` for each size, on the ten most used desktop sizes (StatCounter, November 2026), plus 3440x1440 and 3840x2160 |
| `antes-e-depois/` | v0.16.0 and the proposal side by side, both at 1440x900 |

## Rebuild

```bash
python build_screens.py check         # looks for text outside the window or over other text, in every size
python build_screens.py main          # design system, 2560x1080, Android and light theme
python build_screens.py monitors [n]  # all the monitor sizes, or one
python overview.py                    # contact sheets
```

Needs Pillow, the Segoe UI font (only to estimate widths) and `web/node_modules` (Lucide icons).

The frames are from the open movies of the Blender Foundation (CC BY), the same ones used by the site. They replace the
gradient thumbnails of earlier rounds, and no personal video appears.
