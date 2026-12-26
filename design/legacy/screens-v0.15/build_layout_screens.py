"""Guide mockups for the v0.15 layout changes: ultrawide Download, wider Library preview, Settings."""

import json
import sys

from build_screens import (ACC, ACC_SOFT, BG, CARD, CARD2, DIM, LINE, MUTED, OUT, TXT, Node, box, button,
                           chips, field, header, sidebar, text, thumb, tri)
from figcraft_mcp import FigCraft

ACCENTS = [("Verde (padrão)", "#1db954"), ("Azul", "#3b82f6"), ("Vermelho", "#ef4444"), ("Laranja", "#f97316"),
           ("Preto/branco", "#f4f6f8"), ("Roxo", "#8b5cf6")]
TRACKS = [("meta_demite_edit_audio", "musicas", "MP3", "01:00", "1.3 MB"),
          ("elden_ring_boss_clutch", "games", "MP4", "14:08", "212 MB"),
          ("podcast_clip_highlight", "tech", "MP4", "1:12:40", "640 MB"),
          ("standup_risadas_final", "risadas", "MP4", "00:48", "12 MB"),
          ("trailer_breakdown_hd", "filmes", "MP4", "08:55", "130 MB"),
          ("cat_piano_meme_short", "memes", "MP4", "00:14", "2 MB")]


def controls(x: float, y: float, w: float) -> list[Node]:
    """Preview controls: no -5s/+5s buttons, YouTube-like volume slider and fullscreen."""
    seek = [box(x, y + 6, w, 5, LINE, 2), box(x, y + 6, w * 0.3, 5, ACC, 2), box(x + w * 0.3 - 7, y + 1, 15, 15, ACC, 8)]
    row = y + 32
    return seek + [tri(x + 4, row + 4, 22), text(x + 44, row + 6, "04:14 / 14:08", 15, TXT),
                   text(x + 170, row + 6, "Vol", 14, MUTED), box(x + 206, row + 13, 120, 4, LINE, 2),
                   box(x + 206, row + 13, 96, 4, TXT, 2), box(x + 295, row + 8, 14, 14, TXT, 7),
                   text(x + 336, row + 6, "80", 14, TXT, "Semi Bold"),
                   *button(x + w - 150, row - 2, 150, 36, "Tela cheia", size=15),
                   *chips(x, row + 48, ["0.5x", "1x", "1.5x", "2x"], 1, 14)]


def preview_column(x: float, w: float, title: str, idx: int) -> list[Node]:
    video_h = (w - 40) * 9 / 16
    out = [box(x, 112, w, 948, CARD, 8, LINE), text(x + 20, 130, "Prévia", 21, TXT, "Semi Bold"),
           box(x + 20, 170, w - 40, video_h, "#000000", 8), *thumb(x + 20, 170, w - 40, video_h, idx),
           *controls(x + 20, 188 + video_h, w - 40),
           text(x + 20, 326 + video_h, title, 19, TXT, "Semi Bold"),
           text(x + 20, 358 + video_h, "games / video · 1080p · 212 MB · 14:08", 15, MUTED),
           *button(x + 20, 394 + video_h, 220, 44, "Abrir pasta", size=15),
           *button(x + 252, 394 + video_h, 220, 44, "Player externo", size=15)]
    return out


def download_screen() -> list[Node]:
    out = sidebar("YouTube") + header("YouTube", "Cole o link, escolha a pasta e baixe (até 2 horas)")
    out += [box(285, 112, 560, 948, CARD, 8, LINE), text(305, 130, "Histórico do YouTube", 21, TXT, "Semi Bold")]
    for i, (name, folder, fmt, dur, size) in enumerate(TRACKS):
        y = 174 + i * 112
        out.append(box(297, y, 536, 102, CARD2, 8, LINE))
        out += thumb(307, y + 11, 140, 80, i, dur, play=False)
        out += [text(461, y + 18, name, 16, TXT, "Semi Bold"), text(461, y + 44, f"{folder} · {fmt} · {size}", 14, MUTED),
                *button(461, y + 64, 96, 30, "Ver", size=13), *button(565, y + 64, 96, 30, "Editar", size=13)]
    x, w = 865, 800
    out += [box(x, 112, w, 948, CARD, 8, LINE), text(x + 24, 130, "Novo download", 21, TXT, "Semi Bold")]
    out += field(x + 24, 174, w - 48, "Link do vídeo", "https://www.youtube.com/watch?v=...")
    out += field(x + 24, 264, w - 48, "Nome do arquivo", "boss_clutch")
    out += [text(x + 24, 354, "Formato", 14, MUTED, "Semi Bold"), *chips(x + 24, 378, ["MP4 vídeo", "MP3 áudio"], 0, 15)]
    out += field(x + 24, 438, (w - 60) / 2, "Pasta", "games")
    out += field(x + 36 + (w - 60) / 2, 438, (w - 60) / 2, "Categoria", "GAMES")
    out += field(x + 24, 528, w - 48, "Destino", "exports/games/video/boss_clutch.mp4")
    out += [*button(x + 24, 630, w - 48, 60, "Baixar", primary=True, size=20),
            box(x + 24, 712, w - 48, 74, ACC_SOFT, 8),
            text(x + 40, 724, "HTTP 403 do YouTube: tentando de novo (2 de 5)...", 16, ACC, "Semi Bold"),
            box(x + 40, 760, w - 80, 8, LINE, 4), box(x + 40, 760, (w - 80) * 0.4, 8, ACC, 4)]
    out += preview_column(1685, 855, "boss_clutch_elden_ring", 1)
    return out


def library_screen() -> list[Node]:
    out = sidebar("Biblioteca") + header("Biblioteca", "Playlists e categorias")
    out += [box(285, 112, 330, 948, CARD, 8, LINE), text(305, 130, "Playlists", 19, TXT, "Semi Bold")]
    for i, name in enumerate(["Todas", "animais", "games", "memes", "musicas", "risadas", "tech", "filmes"]):
        y = 172 + i * 74
        out.append(box(297, y, 306, 64, ACC_SOFT if i == 0 else CARD2, 8, ACC if i == 0 else None))
        out += [box(307, y + 10, 44, 44, ACC if i == 0 else LINE, 6),
                text(365, y + 12, name, 16, TXT, "Semi Bold"), text(365, y + 36, f"{8 - i} itens", 13, MUTED)]
    x, w = 635, 1150
    out += [box(x, 112, w, 948, CARD, 8, LINE), box(x + 20, 130, w - 40, 44, BG, 6, LINE),
            text(x + 36, 142, "Filtrar faixas...", 15, DIM)]
    for i, (name, folder, fmt, dur, size) in enumerate(TRACKS):
        y = 190 + i * 78
        out.append(box(x + 12, y, w - 24, 70, ACC_SOFT if i == 1 else CARD, 8))
        out += thumb(x + 24, y + 9, 92, 52, i, play=False)
        out += [text(x + 130, y + 14, name, 17, ACC if i == 1 else TXT, "Semi Bold"),
                text(x + 130, y + 40, folder, 13, MUTED), text(x + 640, y + 26, fmt, 14, MUTED, "Semi Bold"),
                text(x + 730, y + 26, dur, 14, MUTED), text(x + 840, y + 26, size, 14, TXT),
                *button(x + w - 190, y + 17, 76, 36, "Mover", size=13),
                *button(x + w - 104, y + 17, 70, 36, "MP3", size=13)]
    # Preview widened from 500 px to 735 px (task 14).
    out += preview_column(1805, 735, "elden_ring_boss_clutch", 1)
    return out


def settings_screen() -> list[Node]:
    out = sidebar("Configurações") + header("Configurações", "Aparência, erros automáticos, idioma e segurança")
    x, w = 285, 1500
    out += [box(x, 112, w, 230, CARD, 8, LINE), text(x + 24, 132, "Cor do player e destaques", 20, TXT, "Semi Bold"),
            text(x + 24, 164, "Vale para o player, o mini player, a Biblioteca e os selos", 15, MUTED)]
    for i, (label, color) in enumerate(ACCENTS):
        cx = x + 24 + i * 240
        out.append(box(cx, 204, 224, 110, CARD2, 8, ACC if i == 0 else LINE))
        out += [box(cx + 16, 220, 48, 48, color, 24), text(cx + 16, 280, label, 15, TXT, "Semi Bold")]
        if i == 0:
            out.append(text(cx + 150, 234, "Ativa", 14, ACC, "Semi Bold"))
    out += [box(x, 362, w, 330, CARD, 8, LINE), text(x + 24, 382, "Relatório automático de erros", 20, TXT, "Semi Bold"),
            text(x + 24, 414, "Erros viram issues no GitHub, sem caminhos, links ou cookies. Erros repetidos viram um comentário.",
                 15, MUTED),
            *button(x + w - 210, 382, 186, 40, "Ligado", primary=True, size=15)]
    out += field(x + 24, 456, 900, "Token do GitHub (fine-grained, só Issues)", "••••••••••••••••••••••••  salvo")
    out += [*button(x + 940, 478, 150, 46, "Salvar", size=15), *button(x + 1102, 478, 150, 46, "Testar", size=15),
            text(x + 24, 546, "Sem token, o app mostra o botão Reportar e abre a issue já preenchida no navegador.", 14, MUTED),
            box(x + 24, 582, w - 48, 86, BG, 6, LINE),
            text(x + 40, 596, "Últimos erros", 14, MUTED, "Semi Bold"),
            text(x + 40, 626, "download.http_403 · 5 tentativas · issue #12 aberta hoje", 15, TXT)]
    for i, (title, hint, value) in enumerate([("Idioma", "English, Português, Español", "Português"),
                                              ("Sair por inatividade", "Encerra a sessão parada", "30 minutos")]):
        y = 712 + i * 116
        out += [box(x, y, w, 100, CARD, 8, LINE), text(x + 24, y + 22, title, 19, TXT, "Semi Bold"),
                text(x + 24, y + 56, hint, 15, MUTED), *button(x + w - 210, y + 28, 186, 44, value, size=15)]
    # Video mini player (task 12b): keeps playing while the user browses other screens.
    out += [box(2030, 752, 510, 308, CARD2, 10, ACC), *thumb(2038, 760, 494, 240, 1), text(2500, 770, "x", 20, TXT, "Bold"),
            tri(2050, 1016, 20), text(2086, 1018, "boss_clutch_elden_ring", 15, TXT, "Semi Bold"),
            text(2450, 1018, "Abrir", 15, ACC, "Semi Bold"), box(2038, 1048, 494, 4, LINE, 2),
            box(2038, 1048, 150, 4, ACC, 2),
            text(2030, 722, "Mini player de vídeo (continua tocando ao trocar de tela)", 14, MUTED)]
    return out


def main(craft: FigCraft) -> int:
    screens = [("download-2560x1080", download_screen), ("library-2560x1080", library_screen),
               ("settings-2560x1080", settings_screen)]
    for index, (name, build) in enumerate(screens):
        frame = box(0, index * 1160, 2560, 1080, BG, 0, name=name, children=build(), kind="frame")
        frame["props"]["clip"] = True
        result = craft.call("create_node", frame)
        if result.startswith("ERROR"):
            print(name, result[:800])
            return 1
        frame_id = json.loads(result)["id"]
        print(craft.call("export", {"ids": [frame_id], "format": "png", "path": f"{OUT}/{name}.png"})[:160])
    print(craft.call("save_file", {"path": f"{OUT}/doclip-v0.15-layout.figcraft"})[:200])
    return 0


if __name__ == "__main__":
    session = FigCraft()
    try:
        sys.exit(main(session))
    finally:
        session.close()
