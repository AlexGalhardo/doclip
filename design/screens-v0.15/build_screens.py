"""Builds the v0.15 redesign mockups (Edit Video, 60 Seconds, History) through the FigCraft MCP."""
import json
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from figcraft_mcp import FigCraft  # noqa: E402

Node = dict[str, Any]

OUT = Path(__file__).resolve().parent.as_posix()

BG, SIDE, CARD, CARD2, LINE = "#0b0d10", "#101317", "#14181d", "#1b2027", "#272e37"
TXT, MUTED, DIM, ACC, ACC_SOFT, ONACC = "#f4f6f8", "#9aa4b2", "#5d6774", "#1db954", "#123322", "#04130a"
WARN, RED = "#f5b942", "#ef4444"
THUMBS = [("#1f3b57", "#0f1b29"), ("#4a2545", "#1d0f1c"), ("#1e4638", "#0c1f19"), ("#57431f", "#211a0c"),
          ("#3a2d5c", "#161126"), ("#5a2a2a", "#240f0f"), ("#23515a", "#0c2125"), ("#3d4250", "#181b22")]


def box(x: float, y: float, w: float, h: float, fill: str | dict, radius: int = 6, stroke: str | None = None,
        name: str | None = None, children: list | None = None, kind: str = "rectangle") -> Node:
    props = {"cornerRadius": radius}
    props.update({"fills": [fill]} if isinstance(fill, dict) else {"fill": fill})
    if stroke:
        props.update({"stroke": stroke, "strokeWeight": 1})
    node = {"type": kind, "x": x, "y": y, "width": w, "height": h, "props": props}
    if name:
        node["name"] = name
    if children is not None:
        node["children"] = children
    return node


def text(x: float, y: float, value: str, size: int = 17, color: str = TXT, style: str = "Regular",
         w: float | None = None) -> Node:
    node = {"type": "text", "x": x, "y": y, "text": value,
            "props": {"fill": color, "fontSize": size, "fontFamily": "Inter", "fontStyle": style}}
    if w:
        node["width"] = w
    return node


def tri(x: float, y: float, s: float, color: str = TXT) -> Node:
    return {"type": "vector", "x": x, "y": y, "path": f"M0 0 L{s} {s / 2} L0 {s} Z", "closed": True,
            "props": {"fill": color}}


def button(x: float, y: float, w: float, h: float, label: str, primary: bool = False, size: int = 16,
           tx: float | None = None) -> list[Node]:
    fill = ACC if primary else CARD2
    color = ONACC if primary else TXT
    offset = tx if tx is not None else max(10, int((w - len(label) * size * 0.56) / 2))
    return [box(x, y, w, h, fill, 6, None if primary else LINE),
            text(x + offset, y + (h - size) / 2 - 2, label, size, color, "Semi Bold")]


def chips(x: float, y: float, labels: list[str], active: int = 0, size: int = 15) -> list[Node]:
    out, cx = [], x
    for i, label in enumerate(labels):
        w = int(len(label) * size * 0.58) + 28
        on = i == active
        out.append(box(cx, y, w, 34, ACC_SOFT if on else CARD2, 17, ACC if on else LINE))
        out.append(text(cx + 14, y + 8, label, size, ACC if on else MUTED, "Semi Bold" if on else "Regular"))
        cx += w + 8
    return out


def thumb(x: float, y: float, w: float, h: float, idx: int, duration: str | None = None,
          play: bool = True) -> list[Node]:
    a, b = THUMBS[idx % len(THUMBS)]
    out = [box(x, y, w, h, {"type": "linearGradient", "stops": [a, b]}, 6)]
    if play:
        s = max(12, h // 4)
        out.append(tri(x + w / 2 - s / 3, y + h / 2 - s / 2, s, "#ffffffcc"))
    if duration:
        dw = len(duration) * 8 + 12
        out.append(box(x + w - dw - 6, y + h - 26, dw, 20, "#000000cc", 4))
        out.append(text(x + w - dw, y + h - 24, duration, 13, TXT, "Semi Bold"))
    return out


def sidebar(active: str, height: int = 1080) -> list[Node]:
    items = ["Início", "Biblioteca", "YouTube", "X.com", "Reddit", "Instagram", "TikTok",
             "Editar vídeo", "60 segundos", "Histórico", "MCP"]
    out = [box(0, 0, 265, height, SIDE, 0), box(16, 18, 38, 38, ACC, 8),
           text(28, 26, "D", 20, ONACC, "Bold"), text(66, 25, "DoClip", 24, TXT, "Bold")]
    for i, label in enumerate(items):
        y = 86 + i * 46
        if label == active:
            out.append(box(10, y - 8, 245, 40, ACC_SOFT, 6))
            out.append(box(10, y - 8, 4, 40, ACC, 2))
        out.append(text(28, y, label, 18, TXT if label == active else MUTED,
                        "Semi Bold" if label == active else "Regular"))
    out += [text(28, height - 120, "Configurações", 18, MUTED), box(10, height - 76, 245, 60, CARD, 8, LINE),
            text(24, height - 56, "alex", 17, TXT, "Semi Bold"), *button(172, height - 64, 70, 36, "Sair", size=15)]
    return out


def header(title: str, subtitle: str) -> list[Node]:
    return [text(293, 20, title, 30, TXT, "Bold"), text(293, 60, subtitle, 16, MUTED),
            box(265, 92, 2295, 1, LINE, 0)]


LIBRARY = [("boss_clutch_elden_ring", "games", "14:08", "1080p · 212 MB"),
           ("podcast_ep42_completo", "tech", "1:12:40", "720p · 640 MB"),
           ("gato_derruba_tudo", "animais", "00:48", "1080p · 9 MB"),
           ("comemoracao_final", "comemoracao", "03:21", "1080p · 54 MB"),
           ("trailer_breakdown_hd", "filmes", "08:55", "1080p · 130 MB"),
           ("meme_reuniao", "memes", "00:19", "720p · 3 MB"),
           ("danca_viral_loop", "dancando", "02:02", "1080p · 31 MB")]


def picker(selected: int, title: str = "Sua biblioteca", only_long: bool = False) -> list[Node]:
    x, y, w, h = 285, 112, 500, 948
    out = [box(x, y, w, h, CARD, 8, LINE), text(x + 20, y + 18, title, 21, TXT, "Semi Bold"),
           *button(x + w - 170, y + 12, 150, 38, "+ Enviar arquivo", size=14),
           box(x + 20, y + 62, w - 40, 44, BG, 6, LINE), text(x + 36, y + 74, "Buscar por nome...", 16, DIM),
           *chips(x + 20, y + 120, ["Recentes", "Games", "Memes", "Tech", "Todas"], 0)]
    rows = [v for v in LIBRARY if not only_long or (len(v[2]) > 5 or int(v[2].split(":")[0]) >= 1)]
    if only_long:
        out.append(text(x + 20, y + 166, "Só vídeos com mais de 1 minuto", 14, MUTED))
    top = y + (194 if only_long else 170)
    for i, (name, folder, dur, meta) in enumerate(rows[:7]):
        ry = top + i * 106
        on = i == selected
        out.append(box(x + 12, ry, w - 24, 98, ACC_SOFT if on else CARD, 8, ACC if on else None))
        out += thumb(x + 22, ry + 9, 142, 80, i, dur, play=False)
        out.append(text(x + 178, ry + 18, name, 17, TXT, "Semi Bold"))
        out.append(text(x + 178, ry + 46, f"{folder} · {meta}", 14, MUTED))
        if on:
            out.append(text(x + 178, ry + 70, "Selecionado", 14, ACC, "Semi Bold"))
    return out


def player(x: float, y: float, w: float, h: float, crop: bool = False, idx: int = 0,
           controls: bool = True) -> list[Node]:
    out = [box(x, y, w, h, "#000000", 8)]
    vw, vh = w - 40, h - (80 if controls else 30)
    out += thumb(x + 20, y + 14, vw, vh, idx, play=not crop)
    if crop:
        cw = int(vh * 9 / 16)
        cx = x + 20 + (vw - cw) / 2
        out.append(box(x + 20, y + 14, cx - x - 20, vh, "#00000099", 0))
        out.append(box(cx + cw, y + 14, x + 20 + vw - cx - cw, vh, "#00000099", 0))
        out.append(box(cx, y + 14, cw, vh, "#ffffff00", 0, ACC))
        for hx, hy in [(cx, y + 14), (cx + cw, y + 14), (cx, y + 14 + vh), (cx + cw, y + 14 + vh)]:
            out.append(box(hx - 6, hy - 6, 12, 12, ACC, 3))
        out.append(text(cx + 10, y + 24, "9:16", 15, TXT, "Bold"))
    if controls:
        cy = y + h - 44
        out += [tri(x + 24, cy, 20), text(x + 62, cy + 1, "02:14 / 14:08", 15, TXT),
                box(x + 190, cy + 8, w - 440, 4, LINE, 2), box(x + 190, cy + 8, (w - 440) * 0.16, 4, ACC, 2),
                box(x + 190 + (w - 440) * 0.16 - 7, cy + 3, 14, 14, ACC, 7),
                text(x + w - 232, cy + 1, "Vol", 14, MUTED), box(x + w - 198, cy + 8, 90, 4, LINE, 2),
                box(x + w - 198, cy + 8, 64, 4, TXT, 2), box(x + w - 140, cy + 3, 14, 14, TXT, 7),
                text(x + w - 92, cy + 1, "Tela cheia", 14, TXT, "Semi Bold")]
    return out


def timeline(x: float, y: float, w: float, start: float = 0.18, end: float = 0.56) -> list[Node]:
    out = [box(x, y, w, 170, CARD, 8, LINE), text(x + 20, y + 14, "Linha do tempo", 17, TXT, "Semi Bold"),
           text(x + w - 320, y + 16, "Arraste as alças para cortar", 14, MUTED)]
    inner_x, inner_w = x + 20, w - 40
    for i in range(16):
        out += thumb(inner_x + i * inner_w / 16, y + 48, inner_w / 16 - 3, 68, i % 3, play=False)
    sx, ex = inner_x + inner_w * start, inner_x + inner_w * end
    out += [box(inner_x, y + 48, sx - inner_x, 68, "#000000b0", 0),
            box(ex, y + 48, inner_x + inner_w - ex, 68, "#000000b0", 0),
            box(sx, y + 46, ex - sx, 72, "#ffffff00", 6, ACC),
            box(sx - 8, y + 46, 14, 72, ACC, 4), box(ex - 6, y + 46, 14, 72, ACC, 4),
            text(sx - 16, y + 128, "02:32", 15, ACC, "Semi Bold"), text(ex - 20, y + 128, "07:55", 15, ACC, "Semi Bold"),
            text(x + 20, y + 140, "00:00", 13, DIM), text(x + w - 62, y + 140, "14:08", 13, DIM)]
    return out


def field(x: float, y: float, w: float, label: str, value: str) -> list[Node]:
    return [text(x, y, label, 14, MUTED, "Semi Bold"), box(x, y + 22, w, 46, BG, 6, LINE),
            text(x + 14, y + 35, value, 16, TXT)]


def edit_screen() -> list[Node]:
    out = sidebar("Editar vídeo") + header("Editar vídeo", "1. Escolha o vídeo   2. Corte e enquadre   3. Exporte")
    out += picker(0)
    out += player(805, 112, 1180, 758, crop=True) + timeline(805, 890, 1180)
    x = 2005
    out += [box(x, 112, 535, 948, CARD, 8, LINE), text(x + 24, 132, "Exportar corte", 21, TXT, "Semi Bold"),
            text(x + 24, 176, "Formato", 14, MUTED, "Semi Bold"),
            *chips(x + 24, 200, ["Original", "9:16", "1:1", "16:9", "Livre"], 1)]
    out += field(x + 24, 260, 235, "Início", "02:32") + field(x + 276, 260, 235, "Fim", "07:55")
    out += [box(x + 24, 350, 487, 54, ACC_SOFT, 6), text(x + 40, 367, "Duração do corte: 05:23", 17, ACC, "Semi Bold")]
    out += field(x + 24, 430, 487, "Nome do novo vídeo", "boss_clutch_elden_ring_corte")
    out += field(x + 24, 520, 487, "Salvar na pasta", "games / video")
    out += field(x + 24, 610, 487, "Categoria", "GAMES")
    out += [text(x + 24, 706, "O original não é alterado.", 14, MUTED),
            *button(x + 24, 952, 487, 58, "Exportar corte", primary=True, size=19),
            *button(x + 24, 884, 487, 52, "Pré-visualizar só o trecho", size=16)]
    return out


def split_screen() -> list[Node]:
    out = sidebar("60 segundos") + header("60 segundos", "Divida um vídeo longo em partes de 1 minuto para Reels, Shorts e TikTok")
    out += picker(0, only_long=True)
    out += player(805, 112, 1180, 700, idx=0)
    out += [box(805, 832, 1180, 228, CARD, 8, LINE), text(825, 848, "Onde o vídeo será dividido", 17, TXT, "Semi Bold")]
    for i in range(15):
        px = 825 + i * 76
        width = 72 if i < 14 else 40
        out += thumb(px, 884, width, 78, i % 4, play=False)
        out.append(box(px, 966, width, 5, ACC if i < 14 else WARN, 2))
        out.append(text(px + 6, 980, f"{i + 1:02d}", 14, MUTED, "Semi Bold"))
    out.append(text(825, 1020, "15 partes: 14 de 60 s e a última com 8 s", 15, MUTED))
    x = 2005
    out += [box(x, 112, 535, 948, CARD, 8, LINE), text(x + 24, 132, "Partes geradas", 21, TXT, "Semi Bold"),
            text(x + 24, 164, "Desmarque o que não quiser gerar", 14, MUTED)]
    for i in range(9):
        ry = 196 + i * 62
        on = i != 3
        out += [box(x + 24, ry + 10, 22, 22, ACC if on else BG, 5, None if on else LINE),
                text(x + 60, ry + 8, f"boss_clutch_{i + 1:02d}", 16, TXT if on else DIM, "Semi Bold"),
                text(x + 60, ry + 32, f"{i:02d}:00 a {i + 1:02d}:00", 13, MUTED),
                *button(x + 431, ry + 6, 80, 36, "Ver", size=14), box(x + 24, ry + 58, 487, 1, LINE, 0)]
    out += [text(x + 24, 762, "+ 6 partes (role a lista)", 14, MUTED)]
    out += field(x + 24, 794, 487, "Nome base", "boss_clutch")
    out += [text(x + 24, 884, "Salvar em games / video", 14, MUTED),
            *button(x + 24, 952, 487, 58, "Gerar 14 clipes", primary=True, size=19)]
    return out


def history_screen() -> list[Node]:
    out = sidebar("Histórico") + header("Histórico", "Tudo que você baixou, cortou e editou, pronto para reabrir")
    out += [box(285, 112, 320, 860, CARD, 8, LINE), text(305, 130, "Filtrar", 21, TXT, "Semi Bold")]
    filters = [("Tudo", "128"), ("Downloads", "64"), ("Edições", "21"), ("Cortes 60s", "33"), ("Áudios MP3", "7"),
               ("Uploads", "3")]
    for i, (label, count) in enumerate(filters):
        fy = 172 + i * 46
        if i == 0:
            out.append(box(297, fy - 6, 296, 38, ACC_SOFT, 6))
        out += [text(311, fy + 2, label, 17, ACC if i == 0 else TXT), text(550, fy + 2, count, 15, MUTED)]
    out += [box(305, 462, 280, 44, BG, 6, LINE), text(321, 474, "Buscar no histórico...", 15, DIM)]
    x, w = 625, 1360
    out.append(box(x, 112, w, 860, CARD, 8, LINE))
    rows = [("Hoje", None), ("boss_clutch_elden_ring", "Download · YouTube · games · 212 MB · 14:08"),
            ("meme_reuniao", "Corte · 00:04 a 00:23 · memes · 3 MB"),
            ("podcast_ep42_completo", "Download · YouTube · tech · 640 MB · 1:12:40"),
            ("Ontem", None), ("trailer_breakdown_hd", "Edição · 16:9 · filmes · 130 MB · 08:55"),
            ("gato_derruba_tudo", "60s · parte 2 de 4 · animais · 9 MB"),
            ("comemoracao_final", "Áudio MP3 · comemoracao · 4 MB · 03:21")]
    ry, n = 128, 0
    for name, meta in rows:
        if meta is None:
            out.append(text(x + 24, ry + 6, name, 16, MUTED, "Bold"))
            ry += 38
            continue
        on = n == 0
        out.append(box(x + 12, ry, w - 24, 112, ACC_SOFT if on else CARD2, 8, ACC if on else None))
        out += thumb(x + 24, ry + 10, 164, 92, n, play=True)
        out += [text(x + 208, ry + 26, name, 19, TXT, "Semi Bold"), text(x + 208, ry + 62, meta, 15, MUTED),
                *button(x + w - 560, ry + 36, 120, 42, "Editar", primary=True, size=15),
                *button(x + w - 428, ry + 36, 120, 42, "Cortar 60s", size=15),
                *button(x + w - 296, ry + 36, 130, 42, "Abrir pasta", size=15),
                *button(x + w - 154, ry + 36, 120, 42, "Copiar link", size=15)]
        ry += 120
        n += 1
    px = 2005
    out += [box(px, 112, 535, 860, CARD, 8, LINE), text(px + 24, 132, "Prévia", 21, TXT, "Semi Bold")]
    out += player(px + 24, 172, 487, 330, idx=0, controls=False)
    out += [text(px + 24, 522, "boss_clutch_elden_ring", 19, TXT, "Semi Bold"),
            text(px + 24, 556, "games / video · 1080p · 212 MB · 14:08", 15, MUTED),
            text(px + 24, 582, "Baixado hoje às 19:42 do YouTube", 15, MUTED),
            *button(px + 24, 634, 487, 54, "Editar este vídeo", primary=True, size=18),
            *button(px + 24, 700, 487, 50, "Dividir em 60 segundos", size=16),
            *button(px + 24, 762, 487, 50, "Extrair áudio MP3", size=16)]
    # Persistent audio mini player (task 12a): stays on top while the user browses other screens.
    out += [box(265, 988, 2295, 92, "#181d24", 0, LINE), *thumb(285, 1000, 68, 68, 4, play=False),
            text(368, 1010, "trilha_lofi_estudo", 18, TXT, "Semi Bold"), text(368, 1040, "musicas · MP3", 14, MUTED),
            box(1190, 1002, 48, 48, ACC, 24), tri(1207, 1016, 20, ONACC),
            text(1135, 1016, "<<", 18, MUTED, "Bold"), text(1268, 1016, ">>", 18, MUTED, "Bold"),
            text(800, 1056, "01:12", 13, MUTED), box(852, 1062, 700, 4, LINE, 2), box(852, 1062, 260, 4, ACC, 2),
            text(1566, 1056, "03:45", 13, MUTED), text(2230, 1022, "Vol", 14, MUTED),
            box(2270, 1029, 180, 4, LINE, 2), box(2270, 1029, 125, 4, TXT, 2), text(2500, 1018, "x", 20, MUTED)]
    return out


def mobile_chrome(title: str, active: str) -> list[Node]:
    tabs = ["Início", "Biblioteca", "Editar", "60s", "Histórico"]
    out = [text(20, 46, title, 24, TXT, "Bold"), box(0, 843, 412, 72, SIDE, 0)]
    for i, label in enumerate(tabs):
        out.append(text(16 + i * 80, 870, label, 13, ACC if label == active else MUTED,
                        "Semi Bold" if label == active else "Regular"))
    return out


def mobile_picker() -> list[Node]:
    out = mobile_chrome("Editar vídeo", "Editar")
    out += [text(20, 80, "Escolha um vídeo da sua biblioteca", 14, MUTED),
            box(16, 108, 380, 44, CARD, 8, LINE), text(32, 121, "Buscar por nome...", 15, DIM),
            *chips(16, 164, ["Recentes", "Games", "Memes", "Todas"], 0, 13)]
    for i, (name, folder, dur, _meta) in enumerate(LIBRARY[:6]):
        col, row = i % 2, i // 2
        x, y = 16 + col * 194, 214 + row * 178
        out += thumb(x, y, 186, 112, i, dur)
        out += [text(x + 2, y + 120, name[:20], 13, TXT, "Semi Bold"), text(x + 2, y + 142, folder, 12, MUTED)]
    out += button(16, 778, 380, 50, "+ Enviar arquivo do celular", size=15)
    return out


def mobile_editor() -> list[Node]:
    out = mobile_chrome("Cortar", "Editar")
    out += [text(330, 52, "Trocar", 15, ACC, "Semi Bold")]
    out += thumb(16, 92, 380, 300, 0)
    out += [text(20, 404, "02:14 / 14:08", 13, TXT), text(316, 404, "Tela cheia", 13, TXT, "Semi Bold")]
    out += [box(16, 436, 380, 66, CARD, 8, LINE)]
    for i in range(8):
        out += thumb(24 + i * 45.5, 444, 43, 50, i % 3, play=False)
    out += [box(92, 440, 150, 58, "#ffffff00", 6, ACC), box(84, 440, 12, 58, ACC, 4), box(238, 440, 12, 58, ACC, 4),
            text(20, 512, "Início 02:32", 13, ACC, "Semi Bold"), text(310, 512, "Fim 07:55", 13, ACC, "Semi Bold"),
            *chips(16, 542, ["Original", "9:16", "1:1", "16:9"], 1, 13)]
    out += field(16, 592, 380, "Nome do novo vídeo", "boss_clutch_elden_ring_corte")
    out += field(16, 674, 380, "Salvar na pasta", "games / video")
    out += button(16, 778, 380, 52, "Exportar corte de 05:23", primary=True, size=16)
    return out


def mobile_history() -> list[Node]:
    out = mobile_chrome("Histórico", "Histórico")
    out += chips(16, 86, ["Tudo", "Downloads", "Edições", "60s"], 0, 13)
    for i, (name, folder, dur, meta) in enumerate(LIBRARY[:5]):
        y = 136 + i * 130
        out.append(box(16, y, 380, 122, CARD, 8, LINE))
        out += thumb(26, y + 10, 110, 66, i, dur)
        out += [text(148, y + 16, name[:24], 14, TXT, "Semi Bold"), text(148, y + 40, folder, 12, MUTED),
                text(148, y + 58, meta, 12, MUTED), *button(26, y + 82, 116, 32, "Editar", primary=True, size=13),
                *button(150, y + 82, 116, 32, "Cortar 60s", size=13), *button(274, y + 82, 112, 32, "Ver", size=13)]
    # Video mini player (task 12b): floats over the content, bottom right.
    out += [box(194, 704, 206, 130, "#000000", 8, ACC), *thumb(198, 708, 198, 122, 2), text(376, 712, "x", 16, TXT)]
    return out


def main(craft: FigCraft) -> int:
    screens = [("edit-video-2560x1080", 2560, 1080, edit_screen), ("split-60s-2560x1080", 2560, 1080, split_screen),
               ("history-2560x1080", 2560, 1080, history_screen), ("mobile-edit-1-escolher", 412, 915, mobile_picker),
               ("mobile-edit-2-cortar", 412, 915, mobile_editor), ("mobile-history", 412, 915, mobile_history)]
    page_x, page_y = 0, 0
    for name, width, height, build in screens:
        frame = box(page_x, page_y, width, height, BG, 0, name=name, children=build(), kind="frame")
        frame["props"]["clip"] = True
        frame["fields"] = ["name"]
        result = craft.call("create_node", frame)
        if result.startswith("ERROR"):
            print(name, result[:800])
            return 1
        frame_id = json.loads(result)["id"]
        exported = craft.call("export", {"ids": [frame_id], "format": "png", "path": f"{OUT}/{name}.png"})
        print(name, "->", exported[:160])
        if width > 1000:
            page_y += height + 80
        else:
            page_x += width + 40
        if name == "history-2560x1080":
            page_x, page_y = 2640, 0
    print(craft.call("save_file", {"path": f"{OUT}/doclip-v0.15-screens.figcraft"})[:200])
    return 0


if __name__ == "__main__":
    session = FigCraft()
    try:
        sys.exit(main(session))
    finally:
        session.close()
