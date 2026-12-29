"""DoClip design system v2: tokens and components for the FigCraft mockups in this folder."""

import json
import re
from pathlib import Path
from typing import Any

from PIL import ImageFont

Node = dict[str, Any]
HERE = Path(__file__).resolve().parent
LUCIDE = HERE.parents[1] / "web/node_modules/lucide-react/dist/esm/icons"

DARK = {
    "bg": "#0b0d10",
    "side": "#101317",
    "card": "#14181d",
    "raised": "#1f252d",
    "line": "#272e37",
    "field": "#667080",
    "text": "#f4f6f8",
    "muted": "#a3adba",
    "dim": "#8590a0",
    "acc": "#1db954",
    "soft": "#123322",
    "onacc": "#04130a",
    "danger": "#ff7b7b",
    "dangersoft": "#331a1c",
    "warn": "#f5b942",
    "warnsoft": "#30260f",
    "ok": "#4ade80",
    "oksoft": "#12301f",
    "info": "#7ab8ff",
    "infosoft": "#14263a",
    "scrim": "#000000b3",
}
LIGHT = {
    "bg": "#f4f6f8",
    "side": "#ffffff",
    "card": "#ffffff",
    "raised": "#e9edf2",
    "line": "#dbe0e7",
    "field": "#848e9c",
    "text": "#14181d",
    "muted": "#525c6a",
    "dim": "#5f6a78",
    "acc": "#15803d",
    "soft": "#e3f3e8",
    "onacc": "#ffffff",
    "danger": "#c21c1c",
    "dangersoft": "#fdecec",
    "warn": "#8a5300",
    "warnsoft": "#fdf1d8",
    "ok": "#136c34",
    "oksoft": "#e3f3e8",
    "info": "#1d5fbf",
    "infosoft": "#e5effc",
    "scrim": "#14181d99",
}
ON_VIDEO = DARK["acc"]  # Over video the accent keeps its dark-theme tone.
C = dict(DARK)


def theme(light: bool) -> None:
    C.clear()
    C.update(LIGHT if light else DARK)


def is_light() -> bool:
    return C["bg"] == LIGHT["bg"]


FLOOR = [12.0]


def S(size: float) -> float:
    """No text on screen is smaller than 12 px, whatever the monitor."""
    return max(size, FLOOR[0])


def col(value: str) -> str:
    return C.get(value, value)


FONTS: dict[tuple[int, bool], Any] = {}


def tw(value: str, size: float, bold: bool = False) -> float:
    """Approximate width of `value` in Inter, measured with Segoe UI and widened."""
    size = S(size)
    key = (round(size * 4), bold)
    if key not in FONTS:
        FONTS[key] = ImageFont.truetype(
            "segoeuib.ttf" if bold else "segoeui.ttf", max(4, round(size * 4))
        )
    return FONTS[key].getlength(value) / 4 * (1.04 if bold else 1.08)


def fit(value: str, size: float, width: float, bold: bool = False) -> str:
    if tw(value, size, bold) <= width:
        return value
    while value and tw(value + "…", size, bold) > width:
        value = value[:-1]
    return value + "…"


def R(
    x: float,
    y: float,
    w: float,
    h: float,
    fill: str | None = None,
    r: float = 6,
    stroke: str | None = None,
    sw: float = 1,
    img: str | None = None,
    name: str | None = None,
) -> Node:
    props: Node = {"cornerRadius": r, "fills": [col(fill)] if fill else []}
    if stroke:
        props.update(
            {"stroke": col(stroke), "strokeWeight": sw, "strokeAlign": "inside"}
        )
    node: Node = {
        "type": "rectangle",
        "x": x,
        "y": y,
        "width": max(w, 0.5),
        "height": max(h, 0.5),
        "props": props,
    }
    if img:
        node["_img"] = img
    if name:
        node["name"] = name
    return node


def T(
    x: float,
    y: float,
    value: str,
    size: float = 17,
    color: str = "text",
    bold: int = 0,
    w: float | None = None,
    align: str = "left",
    cut: bool = True,
    lh: float | None = None,
) -> Node:
    """Text whose line box starts at `y`. `bold`: 0 regular, 1 semi bold, 2 bold."""
    size = S(size)
    if w and cut and lh is None:
        value = fit(value, size, w, bold > 0)
    props: Node = {
        "fill": col(color),
        "fontSize": size,
        "fontFamily": "Inter",
        "fontStyle": ["Regular", "Semi Bold", "Bold"][bold],
    }
    if w and align != "left":
        # Placed by measure: a fixed box would wrap when the estimate is short.
        free = w - tw(value, size, bold > 0) 
        x += free / 2 if align == "center" else free
    node: Node = {"type": "text", "x": x, "y": y, "text": value, "props": props}
    if lh:
        props["lineHeight"] = lh
        node["width"] = w
    return node


def M(
    x: float,
    cy: float,
    value: str,
    size: float = 17,
    color: str = "text",
    bold: int = 0,
    w: float | None = None,
    align: str = "left",
) -> Node:
    """Text centred vertically on `cy`."""
    size = S(size)
    return T(x, cy - size * 0.605, value, size, color, bold, w, align)


NUM = re.compile(r"[-+]?(?:\d*\.\d+|\d+)(?:e[-+]?\d+)?")


def _scale(path: str, k: float) -> str:
    out = []
    for cmd, body in re.findall(r"([a-zA-Z])([^a-zA-Z]*)", path):
        if cmd in "aA":
            vals, i, n = [], 0, 0
            while i < len(body):
                if body[i] in " ,\n":
                    i += 1
                    continue
                if n % 7 in (3, 4):
                    vals.append(body[i])
                    i += 1
                else:
                    m = NUM.match(body, i)
                    number = float(m[0])
                    vals.append(f"{number if n % 7 == 2 else number * k:.3f}")
                    i = m.end()
                n += 1
            out.append(cmd + " ".join(vals))
        else:
            out.append(cmd + " ".join(f"{float(v) * k:.3f}" for v in NUM.findall(body)))
    return " ".join(out)


def _shape(kind: str, a: Node) -> str:
    f = {k: float(v) for k, v in a.items() if k not in ("key", "d", "points", "fill")}
    if kind == "path":
        # A leading "m" is absolute on its own, but relative once it follows another shape.
        return re.sub(r"^m\s*(-?[\d.]+)[ ,]*(-?[\d.]+)\s*(?=[-\d.])", r"M\1 \2l", a["d"]).replace("m", "M", 1) if a["d"][0] == "m" else a["d"]
    if kind == "line":
        return f"M{f['x1']} {f['y1']}L{f['x2']} {f['y2']}"
    if kind == "circle":
        r = f["r"]
        return (
            f"M{f['cx'] - r} {f['cy']}a{r} {r} 0 1 0 {2 * r} 0a{r} {r} 0 1 0 {-2 * r} 0"
        )
    if kind == "rect":
        x, y, w, h, r = (
            f["x"],
            f["y"],
            f["width"],
            f["height"],
            f.get("rx", f.get("ry", 0)),
        )
        return (
            f"M{x + r} {y}H{x + w - r}A{r} {r} 0 0 1 {x + w} {y + r}V{y + h - r}A{r} {r} 0 0 1 {x + w - r} {y + h}"
            f"H{x + r}A{r} {r} 0 0 1 {x} {y + h - r}V{y + r}A{r} {r} 0 0 1 {x + r} {y}"
        )
    points = a["points"].replace(",", " ").split()
    pairs = [f"{points[i]} {points[i + 1]}" for i in range(0, len(points), 2)]
    return "M" + "L".join(pairs) + ("Z" if kind == "polygon" else "")


CACHE: dict[str, str] = {}


def icon_path(name: str) -> str:
    if name not in CACHE:
        target = name
        for _ in range(4):
            mjs = LUCIDE / f"{target}.mjs"
            js = LUCIDE / f"{target}.js"
            src = (mjs if mjs.exists() else js).read_text(encoding="utf-8")
            alias = re.search(r"from\s+['\"]\./([a-z0-9-]+)\.m?js['\"]", src)
            if alias and "__iconNode = " not in src and "node: [" not in src:
                target = alias.group(1)
                continue
            break
        if "__iconNode = " in src:
            raw = src[src.index("__iconNode = ") + 13 : src.index("];\nconst") + 1]
        else:
            start = src.index("node: [") + 6
            depth = 0
            end = start
            for idx in range(start, len(src)):
                ch = src[idx]
                if ch == "[":
                    depth += 1
                elif ch == "]":
                    depth -= 1
                    if depth == 0:
                        end = idx + 1
                        break
            raw = src[start:end]
        raw = re.sub(r"([{,]\s*)([a-zA-Z0-9]+):", r'\1"\2":', raw)
        raw = re.sub(r",(\s*[\]}])", r"\1", raw)
        CACHE[name] = " ".join(_shape(kind, attrs) for kind, attrs in json.loads(raw))
    return CACHE[name]


def I(
    x: float,
    y: float,
    name: str,
    size: float = 22,
    color: str = "text",
    sw: float | None = None,
    solid: bool = False,
) -> Node:
    k = size / 24
    props: Node = {
        "stroke": col(color),
        "strokeWeight": sw or max(1.4, 1.9 * k),
        "strokeAlign": "center",
        "fills": [col(color)] if solid else [],
        "strokeCap": "round",
        "strokeJoin": "round",
    }
    return {
        "type": "vector",
        "x": x,
        "y": y,
        "path": _scale(icon_path(name), k),
        "closed": False,
        "props": props,
        "name": f"icon/{name}",
    }


def handle(x: float, y: float, h: float) -> Node:
    """The signature mark: the grip of the trim timeline shows what is selected, everywhere."""
    return R(x, y, 5, h, "acc", 2.5, name="selection handle")


def button(
    x: float,
    y: float,
    label: str,
    icon: str | None = None,
    kind: str = "secondary",
    h: float = 44,
    size: float = 17,
    w: float | None = None,
) -> tuple[list[Node], float]:
    """Kinds: primary (one per screen), secondary, quiet, danger. Returns the layers and the width."""
    isz = size * 1.18
    content = tw(label, size, True) + (isz + 9 if icon else 0)
    width = w or round(content + h * 0.86)
    fill, stroke, color = {
        "primary": ("acc", None, "onacc"),
        "secondary": ("raised", None, "text"),
        "quiet": (None, None, "muted"),
        "danger": ("dangersoft", None, "danger"),
        "disabled": ("raised", None, "dim"),
    }[kind]
    out = [R(x, y, width, h, fill, 6, stroke, name=f"button/{kind}")] if fill else []
    cx = x + (width - content) / 2
    if icon:
        out.append(I(cx, y + (h - isz) / 2, icon, isz, color))
        cx += isz + 9
    return out + [M(cx, y + h / 2, label, size, color, 1)], width


def B(*args: Any, **kw: Any) -> list[Node]:
    return button(*args, **kw)[0]


def iconbtn(
    x: float,
    y: float,
    name: str,
    s: float = 44,
    color: str = "muted",
    fill: str | None = None,
) -> list[Node]:
    k = s * 0.5
    return ([R(x, y, s, s, fill, 6)] if fill else []) + [
        I(x + (s - k) / 2, y + (s - k) / 2, name, k, color)
    ]


def field(
    x: float,
    y: float,
    w: float,
    label: str | None,
    value: str,
    icon: str | None = None,
    h: float = 48,
    size: float = 17,
    placeholder: bool = False,
    select: bool = False,
    focus: bool = False,
    hint: str | None = None,
    tone: str = "dim",
) -> list[Node]:
    out = []
    if label:
        out.append(T(x, y, label, size * 0.88, "muted", 1))
        y += size * 0.88 + 13
    out.append(
        R(
            x,
            y,
            w,
            h,
            "bg",
            6,
            "acc" if focus else "field",
            2 if focus else 1,
            name="field",
        )
    )
    tx = x + 16
    if icon:
        out.append(I(tx, y + (h - size * 1.15) / 2, icon, size * 1.15, "dim"))
        tx += size * 1.15 + 11
    room = x + w - 16 - tx - (28 if select else 0)
    out.append(M(tx, y + h / 2, value, size, "dim" if placeholder else "text", 0, room))
    if select:
        out.append(
            I(
                x + w - 16 - size * 1.1,
                y + (h - size * 1.1) / 2,
                "chevron-down",
                size * 1.1,
                "muted",
            )
        )
    if hint:
        out.append(T(x, y + h + 8, hint, size * 0.84, tone, 0, w))
    return out


def segmented(
    x: float,
    y: float,
    items: list[str],
    active: int,
    h: float = 44,
    size: float = 16,
    w: float | None = None,
) -> tuple[list[Node], float]:
    widths = [round(tw(i, size, True) + 32) for i in items]
    if w:
        widths = [(w - 8) / len(items)] * len(items)
    total = sum(widths) + 8
    out, cx = [R(x, y, total, h, "bg", 6, "line", name="segmented")], x + 4
    for i, (label, iw) in enumerate(zip(items, widths)):
        if i == active:
            out.append(R(cx, y + 4, iw, h - 8, "raised", 4))
        out.append(
            M(
                cx,
                y + h / 2,
                label,
                size,
                "text" if i == active else "muted",
                1 if i == active else 0,
                iw,
                "center",
            )
        )
        cx += iw
    return out, total


def chips(
    x: float,
    y: float,
    items: list[str],
    active: int,
    h: float = 36,
    size: float = 15,
    gap: float = 8,
) -> list[Node]:
    out = []
    for i, label in enumerate(items):
        w = round(tw(label, size, i == active) + 28)
        out += [
            R(
                x,
                y,
                w,
                h,
                "soft" if i == active else None,
                h / 2,
                "acc" if i == active else "line",
                name="chip",
            ),
            M(
                x,
                y + h / 2,
                label,
                size,
                "acc" if i == active else "muted",
                1 if i == active else 0,
                w,
                "center",
            ),
        ]
        x += w + gap
    return out


def switch(x: float, y: float, on: bool, h: float = 28) -> list[Node]:
    w = h * 1.8
    return [
        R(x, y, w, h, "acc" if on else "bg", h / 2, None if on else "field"),
        R(
            x + (w - h + 4 if on else 4),
            y + 4,
            h - 8,
            h - 8,
            "onacc" if on else "muted",
            h / 2,
        ),
    ]


def check(x: float, y: float, on: bool, s: float = 24) -> list[Node]:
    out = [
        R(x, y, s, s, "acc" if on else "#0b0d10b3", 5, None if on else "#ffffff", 1.5)
    ]
    return out + (
        [I(x + s * 0.17, y + s * 0.17, "check", s * 0.66, "onacc", 2.6)] if on else []
    )


def tag(
    x: float,
    y: float,
    label: str,
    tone: str,
    icon: str | None = None,
    size: float = 14,
    h: float = 28,
) -> list[Node]:
    w = tw(label, size, True) + 20 + (size + 8 if icon else 0)
    out = [R(x, y, w, h, f"{tone}soft", 5)]
    tx = x + 10
    if icon:
        out.append(I(tx, y + (h - size * 1.1) / 2, icon, size * 1.1, tone))
        tx += size + 8
    return out + [M(tx, y + h / 2, label, size, tone, 1)]


def thumb(
    x: float,
    y: float,
    w: float,
    h: float,
    img: str,
    time: str | None = None,
    r: float = 5,
    size: float = 14,
) -> list[Node]:
    out = [R(x, y, w, h, "raised", r, img=img, name="thumb")]
    if time:
        tag_w = tw(time, size, True) + 12
        out += [
            R(x + w - tag_w - 5, y + h - size - 13, tag_w, size + 8, "#000000cc", 4),
            M(x + w - tag_w + 1, y + h - size / 2 - 9, time, size, "#ffffff", 1),
        ]
    return out


def audio(x: float, y: float, w: float, h: float, r: float = 5) -> list[Node]:
    s = h * 0.46
    return [
        R(x, y, w, h, "raised", r),
        I(x + (w - s) / 2, y + (h - s) / 2, "audio-lines", s, "muted"),
    ]


def player(
    x: float,
    y: float,
    w: float,
    h: float,
    img: str,
    now: str,
    total: str,
    part: float,
    size: float = 16,
    playing: bool = True,
) -> list[Node]:
    """Controls sit on the video, with real icons and names in a tooltip."""
    bar = size * 3.4
    k = size * 1.5
    cy = y + h - bar / 2 - 2
    out = [
        R(x, y, w, h, "#000000", 6, img=img, name="player"),
        {
            **R(x, y + h - bar * 2.1, w, bar * 2.1, "#000000", 0),
            "props": {
                "cornerRadius": [0, 0, 6, 6],
                "fills": [
                    {"type": "linearGradient", "stops": ["#00000000", "#000000e6"]}
                ],
            },
        },
    ]
    out += [
        R(x + 18, y + h - bar - 4, w - 36, 5, "#ffffff4d", 2.5),
        R(x + 18, y + h - bar - 4, (w - 36) * part, 5, ON_VIDEO, 2.5),
        R(x + 18 + (w - 36) * part - 3, y + h - bar - 11, 7, 19, ON_VIDEO, 3),
    ]
    cx = x + 18
    out.append(
        I(cx, cy - k / 2, "pause" if playing else "play", k, "#ffffff", solid=True)
    )
    cx += k + 16
    out.append(I(cx, cy - k / 2, "volume-2", k, "#ffffff"))
    cx += k + 10
    out += [
        R(cx, cy - 2, size * 5, 4, "#ffffff4d", 2),
        R(cx, cy - 2, size * 3.6, 4, "#ffffff", 2),
    ]
    out.append(M(cx + size * 5 + 18, cy, f"{now} / {total}", size, "#ffffff"))
    out.append(I(x + w - 18 - k, cy - k / 2, "maximize", k, "#ffffff"))
    out.append(
        M(x + w - 18 - k - 18 - tw("1x", size, True), cy, "1x", size, "#ffffff", 1)
    )
    # Repeat: starts the same video or audio again when it ends.
    out.append(I(x + w - 18 - 2 * k - 36 - tw("1x", size, True), cy - k / 2, "repeat", k, "#ffffff"))
    return out


def panel(x: float, y: float, w: float, h: float, fill: str = "card") -> Node:
    return R(x, y, w, h, fill, 8, "line", name="panel")


def hr(x: float, y: float, w: float) -> Node:
    return R(x, y, w, 1, "line", 0)
