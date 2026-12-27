"""Builds the UI v2 mockups through the FigCraft MCP. See README.md in this folder.

python build_screens.py main        2560x1080, light theme, Android and the design system board
python build_screens.py monitors [n]  every desktop screen on the most used monitor sizes, or only on size n
python build_screens.py <text>      only the frames whose name contains <text>
"""

import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "tools"))

import board as system  # noqa: E402
import desktop  # noqa: E402
import ds  # noqa: E402
import mobile  # noqa: E402
from figcraft_mcp import FigCraft  # noqa: E402

# (rank, width, height, scale): the ten most used desktop sizes, StatCounter, November 2026. Ranks 11 and 12 are
# large screens kept from the previous list. The scale only sets how large the layout units are on that monitor.
MONITORS = [
    (1, 1920, 1080, 0.92), (2, 1536, 864, 0.85), (3, 1366, 768, 0.82), (4, 1280, 720, 0.8), (5, 1280, 1200, 0.82), (6, 2560, 1600, 1.1),
    (7, 2560, 1440, 1.08), (8, 1440, 900, 0.85), (9, 1280, 800, 0.8), (10, 1600, 900, 0.87), (11, 3440, 1440, 1.12), (12, 3840, 2160, 1.6),
]


def scaled(node: ds.Node, k: float) -> ds.Node:
    if k == 1:
        return node
    out = dict(node)
    for key in ("x", "y", "width", "height"):
        if key in out:
            out[key] = round(out[key] * k, 2)
    if "path" in out:
        out["path"] = ds._scale(out["path"], k)
    props = dict(out["props"])
    for key in ("fontSize", "strokeWeight", "lineHeight"):
        if key in props:
            props[key] = round(props[key] * k, 2)
    if isinstance(props.get("cornerRadius"), list):
        props["cornerRadius"] = [r * k for r in props["cornerRadius"]]
    elif "cornerRadius" in props:
        props["cornerRadius"] = props["cornerRadius"] * k
    out["props"] = props
    return out


def problems(name: str, nodes: list[ds.Node], w: float, h: float) -> list[str]:
    """Text or boxes outside the window, and texts that touch each other in the same layer order."""
    found, texts = [], []
    veil = max((i for i, n in enumerate(nodes) if n["type"] == "rectangle" and n["width"] >= w - 1 and n["height"] >= h - 1), default=0)
    for node in nodes[veil:]:
        if node["type"] == "text":
            size = node["props"]["fontSize"]
            tw = node.get("width") or ds.tw(node["text"], size, node["props"]["fontStyle"] != "Regular")
            box = (node["x"], node["y"] + size * 0.15, node["x"] + tw / 1.04, node["y"] + size * 1.05)
            texts.append((box, node["text"]))
        elif node["type"] == "rectangle":
            box = (node["x"], node["y"], node["x"] + node["width"], node["y"] + node["height"])
        else:
            box = (node["x"], node["y"], node["x"], node["y"])
        if box[0] < -1 or box[1] < -1 or box[2] > w + 1 or box[3] > h + 1:
            found.append(f"{name}: outside {node.get('text', node.get('name', node['type']))} {[round(b) for b in box]}")
        if node["type"] == "rectangle" and (node["width"] <= 1 or node["height"] <= 0.5) and node.get("name"):
            found.append(f"{name}: collapsed {node['name']}")
    for i, (a, ta) in enumerate(texts):
        for b, tb in texts[i + 1:]:
            if a[0] < b[2] and b[0] < a[2] and a[1] < b[3] and b[1] < a[3]:
                found.append(f"{name}: '{ta}' over '{tb}'")
    return found


class Board:
    def __init__(self) -> None:
        self.craft = FigCraft()
        self.x = self.y = self.row = 0.0

    def call(self, tool: str, args: dict) -> str:
        result = self.craft.call(tool, args)
        if result.startswith("ERROR"):
            raise SystemExit(f"{tool}: {result[:900]}")
        return result

    def frame(self, name: str, nodes: list[ds.Node], w: float, h: float, out: Path, scale: float = 1, wrap: float = 9000) -> None:
        if self.x and self.x + w > wrap:
            self.x, self.y, self.row = 0, self.y + self.row + 120, 0
        images = [(i, n["_img"]) for i, n in enumerate(nodes) if "_img" in n]
        children = [{k: v for k, v in n.items() if k != "_img"} for n in nodes]
        made = json.loads(self.call("create_node", {"type": "frame", "name": name, "x": self.x, "y": self.y, "width": w, "height": h,
                                                    "props": {"fill": ds.C["bg"], "clip": True}, "children": children, "fields": []}))
        for index, file in images:
            self.call("run_command", {"command": "image.place", "params": {"path": (HERE / "img" / file).as_posix(),
                                                                          "target": made["children"][index]["id"], "mode": "fill"}})
        out.parent.mkdir(parents=True, exist_ok=True)
        self.call("export", {"ids": [made["id"]], "format": out.suffix[1:], "path": out.as_posix(), "scale": scale,
                             **({"quality": 88} if out.suffix == ".jpg" else {})})
        self.x += w + 80
        self.row = max(self.row, h)

    def save(self, path: Path) -> None:
        self.call("save_file", {"path": path.as_posix()})
        self.craft.close()


def desktop_nodes(build, w: int, h: int, k: float) -> tuple[list[ds.Node], float, float]:
    ds.FLOOR[0] = 12 / k
    return build(desktop.View(w / k, h / k)), w / k, h / k


def phone(board: Board, pattern: re.Pattern | None) -> None:
    ds.FLOOR[0] = 12
    board.x, board.y = 0, board.y + board.row + 160
    for name, build in mobile.SCREENS:
        if not pattern or pattern.search(name):
            nodes = build()
            lint(name, nodes, mobile.W, mobile.H)
            board.frame(name, nodes, mobile.W, mobile.H, HERE / "android-412x915" / f"{name}.png", 2)


def extras(board: Board, pattern: re.Pattern | None) -> None:
    """The design system, and the light theme of key screens."""
    board.x, board.y = 0, board.y + board.row + 160
    ds.FLOOR[0] = 12
    if not pattern or pattern.search("design-system"):
        nodes = system.build()
        lint("design-system", nodes, system.W, system.H)
        board.frame("design-system", nodes, system.W, system.H, HERE / "00-design-system.png")
    ds.theme(True)
    for name, build in [s for s in desktop.SCREENS if s[0][:2] in ("01", "02", "03") or s[0] == "08-entrar"]:
        if not pattern or pattern.search(f"claro-{name}"):
            nodes, lw, lh = desktop_nodes(build, 2560, 1080, 1)
            lint(f"claro-{name}", nodes, lw, lh)
            board.frame(f"claro-{name}", nodes, 2560, 1080, HERE / "tema-claro" / f"{name}.png")
    for name, build in [s for s in mobile.SCREENS if s[0] in ("android-01-entrar", "android-02-biblioteca", "android-05-baixar")]:
        if not pattern or pattern.search(f"claro-{name}"):
            nodes = build()
            lint(f"claro-{name}", nodes, mobile.W, mobile.H)
            board.frame(f"claro-{name}", nodes, mobile.W, mobile.H, HERE / "tema-claro" / f"{name}.png", 2)
    ds.theme(False)


def lint(name: str, nodes: list[ds.Node], w: float, h: float) -> int:
    issues = problems(name, nodes, w, h)
    print("\n".join(issues[:12]) if issues else f"ok {name}")
    return len(issues)


def main(mode: str, only: int = 0) -> int:
    issues = 0
    sizes = [(0, 2560, 1080, 1.0)] if mode != "monitors" else [m for m in MONITORS if only in (0, m[0])]
    if mode == "check":
        for _rank, w, h, k in [(0, 2560, 1080, 1.0), *MONITORS]:
            for name, build in desktop.SCREENS:
                nodes, lw, lh = desktop_nodes(build, w, h, k)
                issues += lint(f"{w}x{h} {name}", nodes, lw, lh)
        ds.FLOOR[0] = 12
        for name, build in mobile.SCREENS:
            issues += lint(name, build(), mobile.W, mobile.H)
        issues += lint("design-system", system.build(), system.W, system.H)
        ds.theme(True)
        for name, build in [s for s in desktop.SCREENS if s[0][:2] in ("01", "02", "03") or s[0] == "08-entrar"]:
            nodes, lw, lh = desktop_nodes(build, 2560, 1080, 1)
            issues += lint(f"claro-{name}", nodes, lw, lh)
        for name, build in [s for s in mobile.SCREENS if s[0] in ("android-01-entrar", "android-02-biblioteca", "android-05-baixar")]:
            issues += lint(f"claro-{name}", build(), mobile.W, mobile.H)
        ds.theme(False)
        return issues
    pattern = None if mode in ("main", "monitors") else re.compile(mode)
    for rank, w, h, k in sizes:
        board = Board()
        folder = HERE / ("desktop-2560x1080" if not rank else f"monitors/{rank:02d}-{w}x{h}")
        for name, build in desktop.SCREENS:
            if pattern and not pattern.search(name):
                continue
            nodes, lw, lh = desktop_nodes(build, w, h, k)
            issues += lint(f"{w}x{h} {name}", nodes, lw, lh)
            board.frame(name, [scaled(n, k) for n in nodes], w, h, folder / f"{name}.{'jpg' if rank else 'png'}")
        if not rank:
            phone(board, pattern)
            extras(board, pattern)
        if not pattern:
            board.save(folder / f"doclip-{w}x{h}.figcraft")
        else:
            board.craft.close()
    return issues


if __name__ == "__main__":
    sys.exit(1 if main(sys.argv[1] if len(sys.argv) > 1 else "main", int(sys.argv[2]) if len(sys.argv) > 2 else 0) else 0)
