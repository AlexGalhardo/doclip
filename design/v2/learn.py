"""Proposal for v0.17.2: the "Learn" screen, which explains video and audio formats to anyone.

python learn.py          renders learn/*.png and learn/doclip-learn.figcraft
python learn.py check    only looks for text outside the window or over other text

Waiting for approval: the screens of `desktop.py` and `mobile.py` are not changed.
"""

import json
import sys
from pathlib import Path

from PIL import Image

import desktop
import mobile
from build_screens import Board, lint
from ds import (
    B,
    I,
    M,
    Node,
    R,
    T,
    chips,
    handle,
    hr,
    iconbtn,
    panel,
    segmented,
    tag,
    thumb,
    tw,
)

HERE = Path(__file__).resolve().parent
OUT = HERE / "learn"
VERSION = "0.17.2"
W, H = 2560, 1080
# `content.json` is `shared/learn.rs` in Portuguese, so the mockups say what the app says.
APP = json.loads((OUT / "content.json").read_text(encoding="utf-8"))
TABS = [t["label"] for t in APP["tabs"]]
MOBILE_TABS = [t["short"] for t in APP["tabs"]]
VIDEO = [
    (f["ext"].upper(), f["headline"], f["body"], f["uses"], f["caution"], f["opens"], f["recommended"])
    for f in APP["video"]["formats"]
]
AUDIO = [(f["ext"].upper(), f["what"], f["when"], f["lossless"]) for f in APP["audio"]["formats"]]
AUDIO_MB = [(b["label"], b["mb"]) for b in APP["audio"]["sizes"]]
VIDEO_MB = [(b["label"], b["mb"], b["shown"]) for b in APP["video"]["sizes"]]
WISHES = [(w["icon"], w["text"], w["format"], w["reason"]) for w in APP["choose"]["wishes"]]
TABLE = [(r["ext"].upper(), r["opens"], r["size"], r["quality"]) for r in APP["choose"]["rows"]]


def make_images() -> None:
    """The same frame kept whole and compressed harder each time, exaggerated so it can be seen."""
    source = Image.open(HERE / "img" / "astronaut.jpg").convert("RGB")
    size = source.size
    for name, shrink, quality in [
        ("learn_copy1", 3, 40),
        ("learn_copy3", 6, 20),
        ("learn_copy10", 11, 8),
    ]:
        small = source.resize((size[0] // shrink, size[1] // shrink), Image.BILINEAR)
        rough = HERE / "img" / f"{name}.jpg"
        small.save(rough, quality=quality)
        Image.open(rough).resize(size, Image.NEAREST).save(rough, quality=90)


def wrap(value: str, size: float, width: float, bold: bool = False) -> list[str]:
    lines, line = [], ""
    for word in value.split():
        candidate = f"{line} {word}".strip()
        if line and tw(candidate, size, bold) > width:
            lines.append(line)
            line = word
        else:
            line = candidate
    return lines + [line]


def para(
    x: float,
    y: float,
    value: str,
    size: float,
    width: float,
    color: str = "muted",
    bold: int = 0,
) -> tuple[list[Node], float]:
    """Wrapped text. Returns the layers and the y right under the last line."""
    step = round(size * 1.45)
    lines = wrap(value, size, width, bold > 0)
    return [
        T(x, y + i * step, line, size, color, bold) for i, line in enumerate(lines)
    ], y + len(lines) * step


def callout(
    x: float,
    y: float,
    w: float,
    title: str,
    body: str,
    tone: str,
    icon: str,
    size: float = 16,
) -> tuple[list[Node], float]:
    text, end = para(x + 56, y + 46, body, size, w - 76, "text")
    h = end - y + 14
    return [
        R(x, y, w, h, f"{tone}soft", 8),
        I(x + 20, y + 17, icon, 22, tone),
        M(x + 56, y + 28, title, size + 1, tone, 2),
        *text,
    ], y + h


def bars(
    x: float,
    y: float,
    w: float,
    rows: list[tuple[str, float, str]],
    label_w: float,
    step: float,
    size: float = 15,
) -> list[Node]:
    """One series, one hue, every bar labelled at its end."""
    top = max(v for _, v, _ in rows)
    room = w - label_w - 90
    out: list[Node] = []
    for i, (label, value, shown) in enumerate(rows):
        cy = y + i * step + step / 2
        length = max(8, room * value / top)
        out += [
            M(x, cy, label, size, "muted"),
            R(x + label_w, cy - 9, length, 18, "acc", 4),
            M(x + label_w + length + 10, cy, shown, size, "text", 1),
        ]
    return out


def wave(x: float, y: float, w: float, h: float) -> list[Node]:
    heights = [
        0.3,
        0.5,
        0.8,
        0.55,
        0.35,
        0.65,
        1,
        0.7,
        0.4,
        0.25,
        0.6,
        0.9,
        0.75,
        0.45,
        0.3,
        0.5,
        0.85,
        0.6,
        0.35,
        0.55,
    ]
    count = int(w // 11)
    return [
        R(
            x + i * 11,
            y + h * (1 - heights[i % len(heights)]) / 2,
            5,
            h * heights[i % len(heights)],
            "acc",
            2.5,
        )
        for i in range(count)
    ]


def box(
    x: float, y: float, w: float, row_h: float, label_size: float = 16
) -> tuple[list[Node], float]:
    """The drawing of a file as a box holding pictures, sound and subtitles."""
    label_w = 110 if w > 500 else 76
    h = 64 + row_h * 3 + 24
    out = [
        R(x, y, w, h, "bg", 10, "acc", 2),
        I(x + 20, y + 20, "package", 24, "acc"),
        M(x + 54, y + 32, "astronaut_bloom.mp4", label_size + 2, "text", 2),
    ]
    inner = x + label_w + 16
    room = w - label_w - 36
    ry = y + 62
    for i, (name, icon) in enumerate(
        [("Imagem", "film"), ("Som", "audio-lines"), ("Legenda", "captions")]
    ):
        out += [
            R(x + 12, ry, w - 24, row_h - 10, "card", 6),
            M(x + 24, ry + (row_h - 10) / 2, name, label_size, "muted", 1),
        ]
        if i == 0:
            th = row_h - 26
            tww = th * 16 / 9
            for k, img in enumerate(
                ["astronaut", "helmet", "astronaut_big", "ridge", "surf"]
            ):
                if (k + 1) * (tww + 8) <= room:
                    out += thumb(
                        inner + k * (tww + 8), ry + 8, tww, th, f"{img}.jpg", r=4
                    )
        elif i == 1:
            out += wave(inner, ry + 12, room, row_h - 34)
        else:
            out += [
                R(inner, ry + 12, room * 0.66, row_h - 34, "raised", 4),
                M(
                    inner + 12,
                    ry + (row_h - 10) / 2,
                    APP["basics"]["subtitle_sample"],
                    label_size,
                    "text",
                ),
            ]
        ry += row_h
    return out, y + h


def side(v: desktop.View, sub: str, tab: int) -> list[Node]:
    """The sidebar of the app today, with the new Learn entry under Changelog."""
    out = [
        R(0, 0, v.w, v.h, "bg", 0),
        R(0, 0, v.side, v.h, "side", 0),
        R(v.side, 0, 1, v.h, "line", 0),
        R(20, 20, 36, 36, None, 0, img="logo.png"),
        M(66, 38, "DoClip", 21, "text", 2),
        *iconbtn(v.side - 48, 20, "panel-left-close", 36, "muted"),
    ]

    def item(y: float, label: str, icon: str) -> None:
        on = label == "Learn"
        if on:
            out.extend([R(12, y, v.side - 24, 46, "soft", 6), handle(12, y + 8, 30)])
        out.extend(
            [
                I(28, y + 12, icon, 22, "acc" if on else "muted"),
                M(
                    62,
                    y + 23,
                    label,
                    17,
                    "text" if on else "muted",
                    1 if on else 0,
                    v.side - 76,
                ),
            ]
        )

    for i, (label, icon) in enumerate(desktop.NAV):
        item(84 + i * 50, label, icon)
    foot = [
        ("Agentes", "bot"),
        ("Configurações", "settings"),
        ("Changelog", "info"),
        ("Learn", "graduation-cap"),
        ("Tema claro", "sun"),
    ]
    for i, (label, icon) in enumerate(foot):
        item(v.h - 84 - (len(foot) - i) * 50 + 4, label, icon)
    out += [
        hr(12, v.h - 76, v.side - 24),
        R(20, v.h - 56, 36, 36, "raised", 18),
        M(20, v.h - 38, "D", 16, "text", 1, 36, "center"),
        T(66, v.h - 57, "demo", 16, "text", 1, v.side - 114),
        T(66, v.h - 35, f"v{VERSION}", 13, "dim", 0, v.side - 114),
        I(v.side - 40, v.h - 49, "log-out", 20, "muted"),
    ]
    out += [T(v.x, 20, "Learn", 27, "text", 2), T(v.x, 55, sub, 15, "muted")]
    seg, _ = segmented(v.right - 960, 26, TABS, tab, 44, 16, 960)
    return out + seg


def basics() -> list[Node]:
    v = desktop.View(W, H)
    out = side(v, "Entenda os formatos de vídeo e áudio sem complicação.", 0)
    x, y, lw = v.x, v.top, 1340
    h = v.bottom - y
    out += [
        panel(x, y, lw, h),
        T(x + 32, y + 26, "Um arquivo é como uma caixa", 26, "text", 2),
    ]
    text, end = para(
        x + 32,
        y + 68,
        "A extensão, o final do nome (.mp4, .mp3), diz que tipo de caixa é. Dentro dela vão a imagem, o som "
        "e, às vezes, as legendas.",
        18,
        lw - 64,
    )
    out += text
    drawing, end = box(x + 32, end + 18, 800, 104)
    out += drawing
    cx, cw = x + 864, lw - 896
    cy = drawing[0]["y"]
    for title, body, icon in [
        (
            "Extensão = a caixa",
            "Define quais programas e aparelhos conseguem abrir o arquivo.",
            "package",
        ),
        (
            "Codec = como foi dobrado",
            "O método que encolhe imagem e som para caber, como dobrar roupa na mala.",
            "minimize-2",
        ),
        (
            "Resolução = a nitidez",
            "720p, 1080p, 4K: mais pontos na tela, mais espaço no disco.",
            "monitor",
        ),
    ]:
        text, bottom = para(cx + 52, cy + 34, body, 16, cw - 66)
        out += [
            R(cx, cy, cw, bottom - cy + 12, "bg", 8, "line"),
            I(cx + 16, cy + 14, icon, 22, "acc"),
            T(cx + 52, cy + 10, title, 17, "text", 1),
            *text,
        ]
        cy = bottom + 26
    ey = max(end, cy) + 26
    out.append(T(x + 32, ey, "Duas caixas diferentes", 18, "text", 1))
    half = (lw - 64 - 20) / 2
    for i, (name, holds, icons) in enumerate(
        [
            ("musica.mp3", "Só o som. Por isso é pequeno.", ["audio-lines"]),
            (
                "filme.mkv",
                "Imagem, áudio em 2 idiomas e 3 legendas.",
                ["film", "audio-lines", "audio-lines", "captions"],
            ),
        ]
    ):
        bx = x + 32 + i * (half + 20)
        out += [
            R(bx, ey + 36, half, 112, "bg", 8, "line"),
            T(bx + 20, ey + 50, name, 18, "text", 2),
            T(bx + 20, ey + 78, holds, 16, "muted"),
        ]
        out += [
            I(bx + 20 + k * 36, ey + 110, icon, 24, "acc")
            for k, icon in enumerate(icons)
        ]

    rx = x + lw + v.pad
    rw = v.right - rx
    out += [
        panel(rx, y, rw, h),
        T(rx + 28, y + 26, "Com perdas ou sem perdas?", 26, "text", 2),
    ]
    text, end = para(
        rx + 28,
        y + 68,
        "Para ficar menor, a maioria dos formatos joga fora detalhes que quase ninguém nota. "
        "Sem perdas, nada é jogado fora, e o arquivo fica bem maior.",
        17,
        rw - 56,
    )
    out += text + [
        T(
            rx + 28,
            end + 14,
            "Cópia da cópia: cada nova compressão perde um pouco mais",
            17,
            "text",
            1,
        )
    ]
    iw = (rw - 56 - 3 * 12) / 4
    iy = end + 48
    for i, (img, label) in enumerate(
        [
            ("astronaut", "Original"),
            ("learn_copy1", "1ª vez"),
            ("learn_copy3", "3ª vez"),
            ("learn_copy10", "10ª vez"),
        ]
    ):
        ix = rx + 28 + i * (iw + 12)
        out += thumb(ix, iy, iw, iw * 9 / 16, f"{img}.jpg")
        out.append(M(ix, iy + iw * 9 / 16 + 18, label, 15, "muted", 0, iw, "center"))
    ny = iy + iw * 9 / 16 + 34
    out.append(
        M(
            rx + 28,
            ny + 10,
            "Simulação exagerada, para dar para ver a diferença.",
            14,
            "dim",
        )
    )
    ny += 40
    half = (rw - 56 - 16) / 2
    for i, (title, list_, tone, note) in enumerate(
        [
            (
                "Com perdas",
                "MP3, M4A, AAC, OGG, OPUS e quase todo vídeo",
                "info",
                "Pequeno e ótimo para o dia a dia",
            ),
            ("Sem perdas", "FLAC e WAV", "ok", "Grande, ideal para editar e arquivar"),
        ]
    ):
        bx = rx + 28 + i * (half + 16)
        text, _ = para(bx + 18, ny + 46, list_, 16, half - 36, "text")
        small, _ = para(bx + 18, ny + 100, note, 14, half - 36)
        out += [
            R(bx, ny, half, 150, f"{tone}soft", 8),
            T(bx + 18, ny + 14, title, 18, tone, 2),
            *text,
            *small,
        ]
    warn, _ = callout(
        rx + 28,
        ny + 170,
        rw - 56,
        "O erro mais comum",
        "Baixar do YouTube em FLAC ou WAV não melhora o som: o site já entrega com perdas. "
        "O arquivo só fica bem maior.",
        "warn",
        "triangle-alert",
    )
    return out + warn


def video() -> list[Node]:
    v = desktop.View(W, H)
    out = side(v, "Os 4 formatos de vídeo do DoClip. Na dúvida, escolha MP4.", 1)
    y = v.top
    cw = (v.right - v.x - 3 * v.pad) / 4
    ch = 560
    for i, (name, headline, body, uses, caution, opens, best) in enumerate(VIDEO):
        x = v.x + i * (cw + v.pad)
        out += [
            panel(x, y, cw, ch),
            *([R(x, y, cw, ch, None, 8, "acc", 2)] if best else []),
            T(x + 24, y + 22, f".{name.lower()}", 34, "acc" if best else "text", 2),
        ]
        if best:
            out += tag(
                x + cw - 164, y + 28, "Recomendado", "ok", "circle-check", 14, 30
            )
        out.append(T(x + 24, y + 78, headline, 19, "text", 1, cw - 48))
        text, _ = para(x + 24, y + 116, body, 16, cw - 48)
        out += text + [T(x + 24, y + 210, "Use para", 15, "muted", 1)]
        uy = y + 242
        for use in uses:
            text, uy2 = para(x + 56, uy, use, 16, cw - 80, "text")
            out += [I(x + 24, uy + 1, "check", 20, "acc"), *text]
            uy = uy2 + 8
        out += [
            hr(x + 24, y + 372, cw - 48),
            I(x + 24, y + 394, "triangle-alert", 20, "warn"),
        ]
        text, _ = para(x + 56, y + 392, caution, 16, cw - 80)
        out += text + [
            R(x + 24, y + 478, cw - 48, 58, "bg", 6, "line"),
            I(x + 40, y + 496, "monitor-smartphone", 22, "muted"),
            M(x + 74, y + 507, opens, 15, "text", 1, cw - 110),
        ]

    by = y + ch + v.pad
    bh = v.bottom - by
    lw = 1340
    out += [
        panel(v.x, by, lw, bh),
        T(
            v.x + 28,
            by + 20,
            "O que mais pesa é a resolução, não a extensão",
            20,
            "text",
            2,
        ),
        T(
            v.x + 28,
            by + 52,
            "Tamanho aproximado de 10 minutos de vídeo. Muda conforme o site e o que aparece na imagem.",
            15,
            "muted",
        ),
    ]
    out += bars(
        v.x + 28, by + 90, lw - 56, VIDEO_MB, 170, (bh - 110) / len(VIDEO_MB), 16
    )
    rx = v.x + lw + v.pad
    rw = v.right - rx
    tip, end = callout(
        rx,
        by,
        rw,
        "Cortar e dividir sempre gera MP4",
        "Qualquer que seja o formato de origem, os cortes e as partes de 60 segundos saem em MP4, prontos para postar.",
        "info",
        "scissors",
    )
    top = end + v.pad
    text, _ = para(
        rx + 60,
        top + 22,
        "Renomear video.webm para video.mp4 não converte nada: é como trocar a etiqueta da caixa. "
        "Escolha o formato na hora de baixar.",
        16,
        rw - 84,
        "text",
    )
    return (
        out
        + tip
        + [
            panel(rx, top, rw, v.bottom - top),
            I(rx + 24, top + 22, "lightbulb", 22, "warn"),
            *text,
        ]
    )


def audio_screen() -> list[Node]:
    v = desktop.View(W, H)
    out = side(v, "Os 7 formatos de áudio do DoClip. Na dúvida, escolha MP3.", 2)
    y, h = v.top, v.bottom - v.top
    lw = 1420
    out += [
        panel(v.x, y, lw, h),
        M(v.x + 28, y + 30, "Formato", 14, "dim", 1),
        M(v.x + 170, y + 30, "O que é", 14, "dim", 1),
        M(v.x + 660, y + 30, "Escolha quando quiser", 14, "dim", 1),
        M(v.x + lw - 150, y + 30, "Qualidade", 14, "dim", 1),
    ]
    row_h = (h - 56) / len(AUDIO)
    for i, (name, what, when, lossless) in enumerate(AUDIO):
        ry = y + 56 + i * row_h
        cy = ry + row_h / 2
        out += [
            hr(v.x + 20, ry, lw - 40),
            R(v.x + 28, cy - 24, 112, 48, "bg", 6, "line"),
            M(v.x + 28, cy, f".{name.lower()}", 19, "text", 2, 112, "center"),
        ]
        first, _ = para(v.x + 170, cy - 12, what, 17, 470, "text")
        second, _ = para(v.x + 660, cy - 12, when, 16, 520)
        out += first + second
        out += tag(
            v.x + lw - 150,
            cy - 14,
            "Sem perdas" if lossless else "Com perdas",
            "ok" if lossless else "info",
            None,
            14,
            28,
        )

    rx = v.x + lw + v.pad
    rw = v.right - rx
    out += [
        panel(rx, y, rw, 600),
        T(rx + 28, y + 24, "Quanto pesa uma música de 3 minutos", 20, "text", 2),
        T(
            rx + 28,
            y + 58,
            "Em MB, valores aproximados. Barra menor, arquivo menor.",
            15,
            "muted",
        ),
    ]
    out += bars(
        rx + 28,
        y + 100,
        rw - 56,
        [(n, mb, f"{mb} MB") for n, mb in AUDIO_MB],
        80,
        68,
        16,
    )
    tip, end = callout(
        rx,
        y + 600 + v.pad,
        rw,
        "Mais MB não é sempre som melhor",
        "Se o original já tem perdas, como o áudio do YouTube, converter para FLAC ou WAV não traz nada de volta.",
        "warn",
        "triangle-alert",
    )
    top = end + v.pad
    text, _ = para(
        rx + 60,
        top + 22,
        "Para ouvir no dia a dia, MP3 resolve. Se o espaço é curto, OPUS soa melhor com o mesmo tamanho.",
        16,
        rw - 84,
        "text",
    )
    return (
        out
        + tip
        + [
            panel(rx, top, rw, v.bottom - top),
            I(rx + 24, top + 22, "lightbulb", 22, "warn"),
            *text,
        ]
    )


def choose() -> list[Node]:
    v = desktop.View(W, H)
    out = side(v, "Diga o que você quer fazer e veja o formato certo.", 3)
    y, h = v.top, v.bottom - v.top
    lw = 1260
    out += [panel(v.x, y, lw, h), T(v.x + 28, y + 22, "Eu quero...", 24, "text", 2)]
    row_h = (h - 148) / len(WISHES)
    for i, (icon, wish, fmt, why) in enumerate(WISHES):
        ry = y + 66 + i * row_h
        cy = ry + row_h / 2
        out += [
            R(v.x + 20, ry + 5, lw - 40, row_h - 10, "bg", 8, "line"),
            I(v.x + 42, cy - 13, icon, 26, "acc"),
            M(v.x + 88, cy, wish, 18, "text", 1),
            I(v.x + 700, cy - 11, "arrow-right", 22, "dim"),
            R(v.x + 744, cy - 22, 104, 44, "soft", 22, "acc"),
            M(v.x + 744, cy, fmt, 17, "acc", 2, 104, "center"),
            M(v.x + 876, cy, why, 16, "muted", 0, lw - 900),
        ]
    out += B(
        v.x + 20, y + h - 68, "Ir para Baixar", "download", "primary", 52, 17, lw - 40
    )

    rx = v.x + lw + v.pad
    rw = v.right - rx
    cols = [28, 170, 540, 780]
    out += [panel(rx, y, rw, h), T(rx + 28, y + 22, "Comparação rápida", 24, "text", 2)]
    out += [
        M(rx + c, y + 82, t, 14, "dim", 1)
        for c, t in zip(cols, ["Formato", "Onde abre", "Tamanho", "Qualidade"])
    ]
    row_h = (h - 108) / len(TABLE)
    for i, (name, opens, size, quality) in enumerate(TABLE):
        ry = y + 100 + i * row_h
        cy = ry + row_h / 2
        out += [
            hr(rx + 20, ry, rw - 40),
            M(rx + cols[0], cy, f".{name.lower()}", 17, "text", 2),
            M(rx + cols[1], cy, opens, 16, "text", 0, 350),
            M(rx + cols[2], cy, size, 16, "muted"),
        ]
        tone = "ok" if quality == "Sem perdas" else "info"
        out += tag(rx + cols[3], cy - 14, quality, tone, None, 14, 28)
    return out


def phone_page(tab: int) -> list[Node]:
    out = mobile.base(None, "Learn", None, None, back=True)
    return out + chips(16, 100, MOBILE_TABS[max(0, tab - 3):][:4], min(tab, 3), 40, 14, 8)


def m_basics() -> list[Node]:
    out = phone_page(0)
    out.append(T(16, 156, "Um arquivo é como uma caixa", 19, "text", 2))
    text, end = para(
        16,
        188,
        "A extensão (.mp4, .mp3) diz o tipo da caixa. Dentro vão a imagem, o som e, às vezes, as legendas.",
        14,
        380,
    )
    drawing, end = box(16, end + 10, 380, 70, 13)
    out += text + drawing
    out.append(T(16, end + 16, "Cópia da cópia perde qualidade", 16, "text", 1))
    iw = (380 - 2 * 8) / 3
    iy = end + 46
    for i, (img, label) in enumerate(
        [("astronaut", "Original"), ("learn_copy3", "3ª vez"), ("learn_copy10", "10ª vez")]
    ):
        ix = 16 + i * (iw + 8)
        out += thumb(ix, iy, iw, iw * 9 / 16, f"{img}.jpg")
        out.append(M(ix, iy + iw * 9 / 16 + 14, label, 12, "muted", 0, iw, "center"))
    tip, _ = callout(
        16,
        iy + iw * 9 / 16 + 34,
        380,
        "O erro mais comum",
        "Baixar do YouTube em FLAC ou WAV não melhora o som. O arquivo só fica maior.",
        "warn",
        "triangle-alert",
        14,
    )
    return out + tip


def m_video() -> list[Node]:
    out = phone_page(1)
    y = 154
    for name, headline, _, uses, caution, _, best in VIDEO:
        out += [
            panel(16, y, 380, 138),
            *([R(16, y, 380, 138, None, 8, "acc", 2)] if best else []),
            T(32, y + 12, f".{name.lower()}", 22, "acc" if best else "text", 2),
            M(116, y + 27, headline, 14, "text", 1, 264),
            I(32, y + 50, "check", 16, "acc"),
            M(56, y + 58, uses[0], 14, "text", 0, 328),
            I(32, y + 74, "check", 16, "acc"),
            M(56, y + 82, uses[1], 14, "text", 0, 328),
            I(32, y + 100, "triangle-alert", 16, "warn"),
        ]
        out += para(56, y + 98, caution, 12, 328)[0]
        y += 146
    out += para(
        16,
        y + 8,
        "Na dúvida, escolha MP4. Cortes e partes de 60 s sempre saem em MP4.",
        14,
        380,
        "text",
        1,
    )[0]
    return out


def m_audio() -> list[Node]:
    out = phone_page(2)
    out += [T(16, 152, "Música de 3 minutos, em MB (aproximado)", 14, "muted", 1)]
    y = 180
    sizes = dict(AUDIO_MB)
    for name, what, _, lossless in AUDIO:
        length = max(8, 230 * sizes[name] / 34)
        out += [
            panel(16, y, 380, 86),
            T(30, y + 10, f".{name.lower()}", 17, "text", 2),
            M(
                96,
                y + 22,
                "sem perdas" if lossless else "com perdas",
                12,
                "ok" if lossless else "info",
                1,
            ),
            M(30, y + 46, what, 13, "muted", 0, 352),
            R(30, y + 64, length, 10, "acc", 4),
            M(30 + length + 8, y + 69, f"{sizes[name]} MB", 12, "text", 1),
        ]
        y += 94
    return out


def m_choose() -> list[Node]:
    out = phone_page(3)
    out.append(T(16, 154, "Eu quero...", 19, "text", 2))
    y = 188
    for icon, wish, fmt, _ in WISHES:
        lines = wrap(wish, 14, 232, True)
        out += [panel(16, y, 380, 62), I(30, y + 20, icon, 22, "acc")]
        out += [
            T(64, y + (21 if len(lines) == 1 else 11) + k * 20, line, 14, "text", 1)
            for k, line in enumerate(lines)
        ]
        out += [
            R(312, y + 13, 70, 36, "soft", 18, "acc"),
            M(312, y + 31, fmt, 14, "acc", 2, 70, "center"),
        ]
        y += 70
    return out + B(16, y + 10, "Ir para Baixar", "download", "primary", 52, 16, 380)


def m_entry() -> list[Node]:
    """Android has no sidebar: Learn is one more row of Settings, in the Programa card."""
    out = []
    for node in mobile.settings():
        if (
            node["type"] == "rectangle"
            and node.get("name") == "panel"
            and node["y"] == 704
        ):
            node = {**node, "height": 168}
        if node["type"] == "text" and "0.16.0" in node["text"]:
            node = {**node, "text": node["text"].replace("0.16.0", VERSION)}
        out.append(node)
    return out + [
        hr(32, 816, 348),
        T(32, 825, "Learn", 15, "text", 1),
        T(32, 847, "Entenda os formatos de vídeo e áudio", 13, "muted"),
        I(360, 834, "chevron-right", 20, "muted"),
    ]


def subtitles() -> list[Node]:
    v = desktop.View(W, H)
    c = APP["subtitles"]
    out = side(v, APP["tabs"][4]["subtitle"], 4)
    y, h = v.top, v.bottom - v.top
    lw = 1340
    out += [panel(v.x, y, lw, h), T(v.x + 28, y + 24, c["heading"], 24, "text", 2)]
    text, end = para(v.x + 28, y + 62, c["intro"], 17, lw - 56)
    out += [*text, T(v.x + 28, end + 14, c["sample_title"], 15, "muted", 1)]
    top = end + 42
    out.append(R(v.x + 28, top, lw - 56, 7 * 24 + 24, "bg", 6, "line"))
    out += [T(v.x + 48, top + 12 + i * 24, line, 15, "text") for i, line in enumerate(c["sample"]) if line]
    top += 7 * 24 + 48
    out.append(T(v.x + 28, top, c["formats_heading"], 18, "text", 1))
    half = (lw - 56 - 16) / 2
    ch = (v.bottom - top - 36 - 36) / 2
    for i, f in enumerate(c["formats"]):
        x = v.x + 28 + (i % 2) * (half + 16)
        cy = top + 36 + (i // 2) * (ch + 16)
        out += [R(x, cy, half, ch, "bg", 8, "acc" if f["recommended"] else "line"),
                T(x + 20, cy + 14, "." + f["ext"], 24, "acc" if f["recommended"] else "text", 2),
                T(x + 110, cy + 22, f["name"], 15, "muted")]
        if f["recommended"]:
            out += tag(x + half - 160, cy + 14, c["recommended"], "ok", "circle-check", 13, 28)
        what, after = para(x + 20, cy + 56, f["what"], 16, half - 40, "text")
        when, _ = para(x + 20, after + 8, f["when"], 15, half - 40)
        out += what + when
    rx = v.x + lw + v.pad
    rw = v.right - rx
    out += [panel(rx, y, rw, h), T(rx + 28, y + 24, c["ways_heading"], 20, "text", 2)]
    cy = y + 62
    for i, note in enumerate(c["ways"]):
        body, end = para(rx + 80, cy + 40, note["body"], 16, rw - 124)
        height = end - cy + 14 + (38 if i == 0 else 0)
        out += [R(rx + 28, cy, rw - 56, height, "bg", 8, "line"), I(rx + 44, cy + 16, note["icon"], 22, "acc"),
                T(rx + 80, cy + 14, note["title"], 17, "text", 1), *body]
        if i == 0:
            out += tag(rx + 80, end + 6, c["doclip_saves"], "ok", "check", 13, 28)
        cy += height + 14
    out.append(T(rx + 28, cy + 14, c["origins_heading"], 20, "text", 2))
    cy += 52
    for note in c["origins"]:
        body, end = para(rx + 80, cy + 40, note["body"], 16, rw - 124)
        out += [R(rx + 28, cy, rw - 56, end - cy + 14, "bg", 8, "line"), I(rx + 44, cy + 16, note["icon"], 22, "acc"),
                T(rx + 80, cy + 14, note["title"], 17, "text", 1), *body]
        cy = end + 28
    return out


def tutorial() -> list[Node]:
    v = desktop.View(W, H)
    c = APP["tutorial"]
    out = side(v, APP["tabs"][5]["subtitle"], 5)
    y, h = v.top, v.bottom - v.top
    lw = 1260
    out += [panel(v.x, y, lw, h), T(v.x + 28, y + 24, c["heading"], 24, "text", 2)]
    row = (h - 150) / len(c["steps"])
    for i, step in enumerate(c["steps"]):
        ry = y + 70 + i * row
        out += [R(v.x + 28, ry, lw - 56, row - 14, "bg", 8, "line"), R(v.x + 48, ry + 18, 44, 44, "soft", 22, "acc"),
                M(v.x + 48, ry + 40, str(i + 1), 18, "acc", 2, 44, "center"), I(v.x + 114, ry + 28, step["icon"], 24, "acc"),
                T(v.x + 156, ry + 18, step["title"], 19, "text", 1)]
        body, _ = para(v.x + 156, ry + 50, step["body"], 16, lw - 220)
        out += body
    out += B(v.x + 28, y + h - 68, c["button"], "download", "primary", 52, 17, lw - 56)
    rx = v.x + lw + v.pad
    rw = v.right - rx
    out += [panel(rx, y, rw, h), T(rx + 28, y + 24, c["watch_heading"], 24, "text", 2)]
    cy = y + 70
    for note in c["watch"]:
        body, end = para(rx + 80, cy + 40, note["body"], 16, rw - 124)
        out += [R(rx + 28, cy, rw - 56, end - cy + 14, "bg", 8, "line"), I(rx + 44, cy + 16, note["icon"], 22, "acc"),
                T(rx + 80, cy + 14, note["title"], 17, "text", 1), *body]
        cy = end + 28
    tip, _ = callout(rx + 28, cy + 6, rw - 56, c["limit_title"], c["limit_body"], "warn", "triangle-alert")
    return out + tip


def m_subtitles() -> list[Node]:
    c = APP["subtitles"]
    out = phone_page(4)
    y = 156
    out.append(T(16, y, c["formats_heading"], 18, "text", 2))
    y += 34
    for f in c["formats"]:
        body, end = para(30, y + 36, f["when"], 13, 352)
        out += [panel(16, y, 380, end - y + 8), T(30, y + 10, "." + f["ext"], 17, "acc" if f["recommended"] else "text", 2),
                M(96, y + 22, f["name"], 12, "muted"), *body]
        y = end + 16
    out.append(T(16, y + 4, c["ways_heading"], 15, "text", 1))
    y += 34
    for note in c["ways"]:
        out += [I(16, y + 2, note["icon"], 18, "acc"), T(44, y, note["title"], 14, "text", 1)]
        body, y = para(44, y + 22, note["body"], 12, 352)
        out += body
        y += 8
    return out


def m_tutorial() -> list[Node]:
    c = APP["tutorial"]
    out = phone_page(5)
    out.append(T(16, 156, c["heading"], 18, "text", 2))
    y = 190
    for i, step in enumerate(c["steps"]):
        body, end = para(60, y + 30, step["body"], 13, 320)
        out += [panel(16, y, 380, end - y + 8), R(26, y + 10, 26, 26, "soft", 13, "acc"),
                M(26, y + 23, str(i + 1), 13, "acc", 2, 26, "center"), T(60, y + 9, step["title"], 14, "text", 1), *body]
        y = end + 16
    return out + B(16, y + 6, c["button"], "download", "primary", 48, 15, 380)


DESKTOP = [
    ("learn-01-o-basico", basics),
    ("learn-02-video", video),
    ("learn-03-audio", audio_screen),
    ("learn-04-qual-escolher", choose),
    ("learn-05-legendas", subtitles),
    ("learn-06-tutorial", tutorial),
]
PHONE = [
    ("android-learn-00-entrada", m_entry),
    ("android-learn-01-basico", m_basics),
    ("android-learn-02-video", m_video),
    ("android-learn-03-audio", m_audio),
    ("android-learn-04-escolher", m_choose),
    ("android-learn-05-legendas", m_subtitles),
    ("android-learn-06-tutorial", m_tutorial),
]


def main(check_only: bool) -> int:
    make_images()
    issues = 0
    board = None if check_only else Board()
    for name, build in DESKTOP:
        nodes = build()
        issues += lint(name, nodes, W, H)
        if board:
            board.frame(name, nodes, W, H, OUT / f"{name}.png")
    if board:
        board.x, board.y = 0, board.y + board.row + 160
    for name, build in PHONE:
        nodes = build()
        issues += lint(name, nodes, mobile.W, mobile.H)
        if board:
            board.frame(name, nodes, mobile.W, mobile.H, OUT / f"{name}.png", 2)
    if board:
        board.save(OUT / "doclip-learn.figcraft")
    return issues


if __name__ == "__main__":
    sys.exit(1 if main(sys.argv[1:] == ["check"]) else 0)
