"""Desktop and web screens of the UI v2 round. Every screen lays itself out for the size it is given."""

from ds import (
    ON_VIDEO,
    B,
    C,
    I,
    M,
    R,
    T,
    Node,
    audio,
    button,
    check,
    chips,
    field,
    fit,
    handle,
    hr,
    iconbtn,
    is_light,
    panel,
    player,
    segmented,
    switch,
    tag,
    thumb,
    tw,
)

CLIPS = [
    ("neon_night_walk", "fashion", "FASHION", "#f5a524", "14:48", "179,9 MB", "neon", "YouTube", "872p"),
    ("helmet_reflection", "cinematic", "CINEMATIC", "#2dd4a7", "00:45", "12,2 MB", "astronaut", "Corte", "1080p"),
    ("skater_bowl_reel", "sports", "SPORTS", "#38c6d9", "00:25", "4,7 MB", "skater", "Corte", "608p"),
    ("alpine_ambience", "travel", "TRAVEL", "#5b9df9", "02:30", "3,2 MB", None, "Áudio", "MP3"),
    ("chrome_editorial", "fashion", "FASHION", "#f5a524", "03:52", "40,2 MB", "chrome", "YouTube", "858p"),
    ("astronaut_bloom", "cinematic", "CINEMATIC", "#2dd4a7", "10:35", "229,2 MB", "helmet", "YouTube", "1080p"),
    ("underwater_dance", "music", "MUSIC", "#f06bb2", "07:44", "77,4 MB", "underwater", "YouTube", "858p"),
    ("desert_drift", "sports", "SPORTS", "#38c6d9", "04:23", "60,4 MB", "desert", "YouTube", "804p"),
    ("cyber_skyline", "cinematic", "CINEMATIC", "#2dd4a7", "03:58", "62,7 MB", "cyber", "YouTube", "1080p"),
    ("snow_fox_leap", "travel", "TRAVEL", "#5b9df9", "02:30", "25,2 MB", "fox", "YouTube", "1080p"),
    ("citrus_splash", "food", "FOOD", "#9b72f7", "03:05", "29,1 MB", "citrus", "YouTube", "858p"),
    ("ridge_view", "cinematic", "CINEMATIC", "#2dd4a7", "00:18", "3,1 MB", "ridge", "Corte", "1080p"),
    ("ramen_closeup", "food", "FOOD", "#9b72f7", "00:32", "5,0 MB", "ramen", "Corte", "858p"),
    ("surf_barrel_loop", "sports", "SPORTS", "#38c6d9", "00:12", "2,2 MB", "surf", "Corte", "1080p"),
    ("underwater_theme", "music", "MUSIC", "#f06bb2", "07:44", "9,9 MB", None, "Áudio", "MP3"),
    ("stage_lights", "music", "MUSIC", "#f06bb2", "00:21", "3,8 MB", "stage", "Corte", "858p"),
]
LISTS = [("cinematic", 4, "424 MB"), ("fashion", 2, "105 MB"), ("music", 3, "87 MB"), ("travel", 2, "28 MB"),
         ("sports", 3, "60 MB"), ("food", 2, "43 MB")]
CATS = [("CINEMATIC", 4, "#2dd4a7"), ("FASHION", 2, "#f5a524"), ("MUSIC", 3, "#f06bb2"), ("TRAVEL", 2, "#5b9df9"),
        ("SPORTS", 3, "#38c6d9"), ("FOOD", 2, "#9b72f7")]
NAV = [
    ("Biblioteca", "library"),
    ("Baixar", "download"),
    ("Editar vídeo", "scissors"),
    ("60 segundos", "timer"),
    ("Converter", "repeat"),
    ("Transcrever", "captions"),
]
NAV_ECOSYSTEM = [
    ("Toolsusy", "external-link"),
    ("Stuarty", "external-link"),
]
NAV2 = [
    ("Histórico", "history"),
    ("Learn", "book-open"),
    ("Agentes", "bot"),
    ("Changelog", "sparkles"),
    ("Licenças", "scale"),
    ("Reportar Bug", "bug"),
    ("Configurações", "settings"),
]


class View:
    """Size of the window in layout units, and the widths that depend on it."""

    def __init__(self, w: float, h: float) -> None:
        self.w, self.h = w, h
        self.narrow = w < 1700
        self.wide = w >= 2400
        self.side = 212 if self.narrow else 236
        self.pad = 16 if self.narrow else 20
        self.x = self.side + self.pad
        self.top = 92
        self.bottom = h - self.pad
        self.right = w - self.pad

    def aside(self) -> float:
        """Width of the panel on the right."""
        return round(min(780, max(400, (self.w - self.side) * 0.29)))


def chrome(v: View, active: str, title: str | None = None, sub: str | None = None, back: bool = True) -> list[Node]:
    out = [R(0, 0, v.w, v.h, "bg", 0), R(0, 0, v.side, v.h, "side", 0), R(v.side, 0, 1, v.h, "line", 0),
           R(20, 18, 34, 34, None, 0, img="logo.png"), M(64, 35, "DoClip", 20, "text", 2),
           *iconbtn(v.side - 46, 17, "panel-left-close", 36, "muted")]

    step = 42 if v.h >= 1000 else 38
    row_h = step - 4

    def item(y: float, label: str, icon: str) -> None:
        on = label == active
        if on:
            out.extend([R(12, y, v.side - 24, row_h, "soft", 6), handle(12, y + 6, row_h - 12)])
        out.extend([I(26, y + (row_h - 20) / 2, icon, 20, "acc" if on else "muted"),
                    M(58, y + row_h / 2, label, 15, "text" if on else "muted", 1 if on else 0, v.side - 72)])

    y = 70.0
    for label, icon in NAV:
        item(y, label, icon)
        y += step

    # Ecosystem links separated by <hr/> (DoClip -> Toolsusy & Stuarty)
    y += 6
    out.append(hr(12, y, v.side - 24))
    y += 8
    for label, icon in NAV_ECOSYSTEM:
        item(y, label, icon)
        y += step - 2

    # Footer nav pinned above theme toggle and user/version row
    user_y = v.h - 72
    theme_y = user_y - row_h - 10
    foot_step = 38 if v.h >= 1000 else 35
    foot_h = foot_step - 3
    foot_top = theme_y - 10 - len(NAV2) * foot_step
    out.append(hr(12, foot_top - 8, v.side - 24))
    for i, (label, icon) in enumerate(NAV2):
        fy = foot_top + i * foot_step
        on = label == active
        if on:
            out.extend([R(12, fy, v.side - 24, foot_h, "soft", 6), handle(12, fy + 5, foot_h - 10)])
        out.extend([I(26, fy + (foot_h - 18) / 2, icon, 18, "acc" if on else "muted"),
                    M(56, fy + foot_h / 2, label, 14, "text" if on else "muted", 1 if on else 0, v.side - 70)])

    out.append(hr(12, theme_y - 6, v.side - 24))
    theme_label, theme_icon = ("Tema escuro", "moon") if is_light() else ("Tema claro", "sun")
    out.extend([I(26, theme_y + (row_h - 18) / 2, theme_icon, 18, "muted"),
                M(56, theme_y + row_h / 2, theme_label, 14, "muted", 1, v.side - 70)])

    out += [hr(12, user_y, v.side - 24), R(20, user_y + 18, 34, 34, "raised", 17), M(20, user_y + 35, "D", 15, "text", 1, 34, "center"),
            T(64, user_y + 16, "demo", 15, "text", 1, v.side - 110), T(64, user_y + 36, "v0.20.0", 13, "dim", 0, v.side - 110),
            I(v.side - 38, user_y + 25, "log-out", 19, "muted")]
    if title:
        tx = v.x
        if back:
            out += iconbtn(v.x, 22, "arrow-left", 40, "muted", "card")
            tx = v.x + 50
        out.append(T(tx, 20, title, 27, "text", 2))
        if sub:
            out.append(T(tx, 55, sub, 15, "muted", 0, v.right - tx - 40))
    return out


def link_bar(v: View) -> list[Node]:
    out = [*iconbtn(v.x, 24, "arrow-left", 40, "muted", "card"), M(v.x + 50, 44, "Biblioteca", 27, "text", 2)]
    more = v.right - 44
    up, uw = button(0, 22, "Enviar arquivo", "upload")
    ux = more - 8 - uw
    out += B(ux, 22, "Enviar arquivo", "upload") + iconbtn(more, 22, "ellipsis")
    down_w = button(0, 0, "Baixar", "download")[1]
    fx = v.x + 220
    fw = min(840, ux - 20 - down_w - 8 - fx)
    hint = "Cole um link de 31+ sites ou qualquer página de vídeo"
    if tw(hint, 17) > fw - 70:
        hint = "Cole o link de um vídeo"
    return out + field(fx, 22, fw, None, hint, "link", 44, placeholder=True) + B(fx + fw + 8, 22, "Baixar", "download", "primary")


def lists_panel(v: View, x: float, w: float) -> list[Node]:
    """Left rail: Categories on top for instant filtering, Playlists accordion underneath."""
    y, h = v.top, v.bottom - v.top
    foot = 104
    limit = v.bottom - foot
    out = [panel(x, y, w, h), M(x + 18, y + 28, "Categorias", 17, "text", 1), *iconbtn(x + w - 48, y + 8, "plus", 40)]
    y += 48
    # Keep Categories compact at the top so Playlists + accordion remain visible below even on 720p/768p.
    cat_slots = 4 if v.h < 960 else len(CATS)
    for name, count, color in CATS[:cat_slots]:
        if y + 34 > limit - 220:
            break
        out += [R(x + 20, y + 11, 11, 11, color, 6), M(x + 44, y + 17, name.capitalize(), 16, "text", 0, w - 100),
                M(x + 18, y + 17, str(count), 15, "muted", 0, w - 36, "right")]
        y += 34
    y += 8
    out += [hr(x + 18, y, w - 36), M(x + 18, y + 26, "Playlists", 17, "text", 1), *iconbtn(x + w - 48, y + 6, "plus", 40)]
    y += 50

    # All clips row (active)
    if y + 54 <= limit:
        out += [R(x + 8, y, w - 16, 54, "soft", 6), handle(x + 8, y + 10, 34), R(x + 20, y + 7, 40, 40, "raised", 5),
                I(x + 30, y + 17, "layout-grid", 20, "acc"),
                T(x + 74, y + 7, "Todas", 16, "text", 1, w - 92), T(x + 74, y + 29, "16 clipes · 747 MB", 14, "muted", 0, w - 88)]
        y += 56

    # Expanded artist folder (`studio_nova`) with nested child playlists in accordion
    if y + 54 <= limit:
        out += [I(x + 14, y + 19, "chevron-down", 16, "muted"),
                R(x + 34, y + 9, 36, 36, "raised", 5, img="cover_cinematic.jpg"),
                T(x + 80, y + 7, "studio_nova", 16, "text", 1, w - 98),
                T(x + 80, y + 29, "2 playlists · 6 · 529 MB", 13, "muted", 0, w - 94)]
        y += 56
        children = [("cinematic", 4, "424 MB"), ("fashion", 2, "105 MB")]
        child_start = y
        shown_children = 0
        for cname, ccount, csize in children:
            if y + 46 > limit:
                break
            out += [R(x + 42, y + 7, 30, 30, "raised", 5, img=f"cover_{cname}.jpg"),
                    T(x + 82, y + 4, cname, 15, "text", 1, w - 100),
                    T(x + 82, y + 24, f"{ccount} clipes · {csize}", 13, "muted", 0, w - 96)]
            y += 46
            shown_children += 1
        if shown_children:
            out.append(R(x + 26, child_start + 2, 1, y - child_start - 6, "line", 0))

    # Collapsed artist folder (`sound_lab`)
    if y + 54 <= limit:
        out += [I(x + 14, y + 19, "chevron-right", 16, "muted"),
                R(x + 34, y + 9, 36, 36, "raised", 5, img="cover_music.jpg"),
                T(x + 80, y + 7, "sound_lab", 16, "text", 1, w - 98),
                T(x + 80, y + 29, "2 playlists · 5 · 115 MB", 13, "muted", 0, w - 94)]
        y += 56

    # Standalone playlists
    for name, count, size in [("sports", 3, "60 MB"), ("food", 2, "43 MB")]:
        if y + 54 > limit:
            break
        out += [R(x + 20, y + 7, 40, 40, "raised", 5, img=f"cover_{name}.jpg"),
                T(x + 74, y + 7, name, 16, "text", 1, w - 92),
                T(x + 74, y + 29, f"{count} clipes · {size}", 14, "muted", 0, w - 88)]
        y += 56

    fy = v.bottom - foot
    out += [hr(x + 18, fy, w - 36), T(x + 18, fy + 14, "Libere espaço em 2 clipes", 14, "muted", 0, w - 36),
            *B(x + 18, fy + 42, "Comprimir", "hard-drive", h=42, size=16, w=w - 36)]
    return out


def clip_rows(v: View, x: float, y: float, w: float, bottom: float, selected: int = 0, hover: int = 2) -> list[Node]:
    """Name first: the other columns leave, one by one, when there is no room."""
    pad = 14
    cols = [("Tamanho", 104)]
    if w > 700:
        cols.insert(0, ("Duração", 88))
    if w > 860:
        cols.insert(0, ("Categoria", 150))
    if w > 1080:
        cols.insert(0, ("Origem", 128))
    if w > 1280:
        cols.append(("Qualidade", 104))
    total = sum(c[1] for c in cols)
    out = [M(x + pad + 6, y + 18, "Nome", 14, "muted", 1)]
    cx = x + w - pad - total
    for name, cw in cols:
        out.append(M(cx, y + 18, name, 14, "muted", 1))
        cx += cw
    out.append(hr(x, y + 38, w))
    y += 44
    rh = 70
    name_w = w - pad * 2 - total - 112 - 28
    for i, (name, lst, cat, color, dur, size, img, src, q) in enumerate(CLIPS):
        if y + rh > bottom:
            break
        if i == selected:
            out += [R(x + 4, y, w - 8, rh - 4, "soft", 6), handle(x + 4, y + 14, rh - 32)]
        elif i == hover:
            out.append(R(x + 4, y, w - 8, rh - 4, "raised", 6))
        out += thumb(x + pad + 6, y + 5, 100, 56, f"{img}.jpg", None if w > 700 else dur) if img else audio(x + pad + 6, y + 5, 100, 56)
        tx = x + pad + 122
        out += [T(tx, y + 11, name, 17, "text", 1, name_w), T(tx, y + 35, lst, 15, "muted", 0, name_w)]
        cx = x + w - pad - total
        if i == hover:
            icons = ["scissors", "timer", "ellipsis"]
            for k, ic in enumerate(icons):
                out += iconbtn(x + w - pad - 4 - (len(icons) - k) * 46, y + 11, ic, 44, "text", "card")
        else:
            for col_name, cw in cols:
                cy = y + rh / 2 - 2
                if col_name == "Categoria":
                    out += [R(cx, cy - 5, 10, 10, color, 5), M(cx + 18, cy, cat.capitalize(), 15, "text", 0, cw - 26)]
                else:
                    out.append(M(cx, cy, {"Duração": dur, "Tamanho": size, "Origem": src, "Qualidade": q}[col_name], 15, "muted", 0, cw - 8))
                cx += cw
        y += rh
    return out


def library(v: View) -> list[Node]:
    out = chrome(v, "Biblioteca") + link_bar(v)
    g = v.pad
    aw = 244 if v.narrow else 290 if not v.wide else 320
    cw = v.aside()
    bx, bw = v.x + aw + g, v.right - cw - g - (v.x + aw + g)
    out += lists_panel(v, v.x, aw)
    out += [panel(bx, v.top, bw, v.bottom - v.top), T(bx + 20, v.top + 16, "Todas as playlists", 23, "text", 2, bw - 220),
            T(bx + 20, v.top + 48, "16 clipes · 1 h 06 min", 15, "muted")]
    pw = button(0, 0, "Tocar tudo", "play")[1]
    out += B(bx + bw - 20 - pw, v.top + 20, "Tocar tudo", "play")
    ty = v.top + 84
    seg_w = segmented(0, 0, ["Tudo", "Vídeos", "Áudios"], 0)[1]
    sort = "Mais recentes"
    sort_w = tw(sort, 16) + 84
    show_sort = bw - 40 - seg_w - sort_w - 24 > 240
    sw = bw - 40 - seg_w - 12 - (sort_w + 12 if show_sort else 0)
    out += field(bx + 20, ty, sw, None, "Buscar por nome", "search", 44, 16, placeholder=True)
    out += segmented(bx + 20 + sw + 12, ty, ["Tudo", "Vídeos", "Áudios"], 0)[0]
    if show_sort:
        out += field(bx + bw - 20 - sort_w, ty, sort_w, None, sort, None, 44, 16, select=True)
    out += clip_rows(v, bx, ty + 54, bw, v.bottom - 6)
    return out + clip_panel(v, v.right - cw, v.top, cw)


def clip_panel(v: View, x: float, y: float, w: float, extra: bool = True) -> list[Node]:
    ph = round(w * 9 / 16)
    out = [panel(x, y, w, v.bottom - y), *player(x, y, w, ph, "neon_big.jpg", "04:12", "14:48", 0.284)]
    ix, iw = x + 20, w - 40
    y += ph + 18
    out += [T(ix, y, "neon_night_walk", 21, "text", 2, iw - 50), *iconbtn(x + w - 60, y - 6, "pencil", 40),
            T(ix, y + 31, "872p · 179,9 MB · baixado hoje às 08:20", 15, "muted", 0, iw)]
    y += 68
    half = (iw - 10) / 2
    out += B(ix, y, "Editar", "scissors", w=half) + B(ix + half + 10, y, "Cortar em 60 s", "timer", w=half)
    out += B(ix, y + 54, "Salvar MP3", "music", w=half) + B(ix + half + 10, y + 54, "Abrir pasta", "folder", w=half)
    y += 122
    rows = [("Playlist", "cinematic", "chevron-down"), ("Categoria", "Cinematic", "chevron-down"), ("Origem", "youtube.com/watch?v=eRsG…", "copy"),
            ("Arquivo", "cinematic\\video\\neon_night_walk.mp4", "copy")]
    if extra:
        for label, value, icon in rows:
            if y + 46 > v.bottom - 6:
                break
            out += [hr(ix, y, iw), M(ix, y + 23, label, 15, "muted"), M(ix + 104, y + 23, value, 15, "text", 0, iw - 146),
                    *iconbtn(x + w - 58, y + 2, icon, 42)]
            y += 46
        if y + 52 < v.bottom:
            out += [hr(ix, y, iw), I(ix, y + 16, "trash-2", 18, "danger"), M(ix + 28, y + 25, "Apagar clipe", 15, "danger", 1)]
    return out


def floating_video(v: View) -> tuple[list[Node], float]:
    """Floating player in the bottom-right corner; panels behind it still reach the bottom."""
    mw = round(min(420, max(320, v.aside() - 16)))
    stage_h = round(mw * 9 / 16)
    bar_h = 66
    mh = stage_h + bar_h
    mx, my = v.w - 16 - mw, v.h - 16 - mh
    cy = my + stage_h + 24
    out = [
        R(mx, my, mw, mh, "card", 8, ON_VIDEO, 2, name="floating-video"),
        R(mx + 2, my + 2, mw - 4, stage_h, "#000000", 6, img="neon_big.jpg"),
        R(mx + mw - 38, my + 10, 28, 28, "#000000b3", 5),
        I(mx + mw - 32, my + 16, "x", 16, "#ffffff"),
        I(mx + 12, cy - 9, "pause", 18, "text", solid=True),
        M(mx + 40, cy, "neon_night_walk", 14, "text", 1, mw - 148),
        M(mx + mw - 102, cy, "Abrir", 13, "acc", 1),
        I(mx + mw - 36, cy - 9, "maximize", 18, "text"),
        R(mx + 12, my + mh - 14, mw - 24, 4, "raised", 2),
        R(mx + 12, my + mh - 14, (mw - 24) * 0.284, 4, "acc", 2),
    ]
    return out, my


def _recent_downloads(v: View, rx: float, cw: float, limit_y: float) -> list[Node]:
    out = [panel(rx, v.top, cw, v.bottom - v.top), M(rx + 20, v.top + 30, "Baixados recentemente", 18, "text", 1)]
    ry = v.top + 60
    for name, lst, _c, _k, dur, size, img, src, _q in [c for c in CLIPS if c[7] == "YouTube"]:
        if ry + 78 > limit_y:
            break
        out += thumb(rx + 20, ry + 4, 116, 66, f"{img}.jpg", dur)
        out += [T(rx + 152, ry + 14, name, 16, "text", 1, cw - 226), T(rx + 152, ry + 38, f"{lst} · {size}", 14, "muted", 0, cw - 226),
                *iconbtn(rx + cw - 60, ry + 15, "play", 44, "text")]
        ry += 80
    return out


def download_empty(v: View) -> list[Node]:
    """Download before pasting a link, with the floating video covering only the end of the right panel."""
    out = chrome(v, "Baixar", "Baixar", "Cole o link. O DoClip reconhece o site e já preenche o resto.")
    cw = v.aside()
    x, w = v.x, v.right - cw - v.pad - v.x
    y = v.top
    hint = "Cole um link de 31+ sites ou qualquer página de vídeo"
    if tw(hint, 18) > w - 220:
        hint = "Cole o link de um vídeo"
    out += field(x, y, w - 150, None, hint, "link", 58, 18, placeholder=True)
    out += B(x + w - 142, y, "Limpar", "x", "disabled", 58, w=142)
    y += 76
    out.append(M(x, y + 16, "Funciona com 31+ sites (YouTube, Vimeo, Twitch, TikTok, SoundCloud…) e qualquer página pública de vídeo, até 2 horas", 15, "muted", 0, w))
    y += 50
    ph = v.bottom - y
    out.append(panel(x, y, w, ph))
    cx, cy = x + w / 2, y + ph / 2
    out += [I(cx - 20, cy - 36, "download", 40, "dim"),
            M(x + 24, cy + 24, "O vídeo e o formulário aparecem aqui quando você colar um link", 17, "muted", 0, w - 48, "center")]
    rx = v.right - cw
    mini, mini_top = floating_video(v)
    return out + _recent_downloads(v, rx, cw, mini_top - 10) + mini


def download(v: View) -> list[Node]:
    out = chrome(v, "Baixar", "Baixar", "Cole o link. O DoClip reconhece o site e já preenche o resto.")
    cw = v.aside()
    x, w = v.x, v.right - cw - v.pad - v.x
    y = v.top
    out += field(x, y, w - 150, None, "https://www.youtube.com/watch?v=demo-video", "link", 58, 18, focus=True)
    out += B(x + w - 142, y, "Limpar", "x", h=58, w=142)
    y += 76
    out += tag(x, y, "YouTube", "ok", "circle-check", 15, 32)
    out.append(M(x + 122, y + 16, "Também funciona com 31+ sites (Vimeo, Twitch, TikTok, SoundCloud…) e qualquer página de vídeo, até 2 horas", 15, "muted", 0, w - 130))
    y += 50
    ix, iw = x + 24, w - 48
    split = iw > 860
    vw = min(round(iw * 0.56), round((v.bottom - y - 130) * 16 / 9)) if split else min(iw, 400)
    vh = round(vw * 9 / 16)
    ph = v.bottom - y
    out.append(panel(x, y, w, ph))
    out += player(ix, y + 24, vw, vh, "astronaut_big.jpg", "00:00", "10:35", 0.0, playing=False)
    if split:
        out += [T(ix, y + vh + 42, "Astronaut Bloom", 21, "text", 2, vw), T(ix, y + vh + 73, "DoClip Demo · 10:35 · 1080p", 15, "muted")]
        fx, fy, fw = ix + vw + 32, y + 24, iw - vw - 32
    else:
        out += [T(ix + vw + 24, y + 30, "Astronaut Bloom", 21, "text", 2, iw - vw - 24),
                T(ix + vw + 24, y + 62, "DoClip Demo · 10:35 · 1080p", 15, "muted", 0, iw - vw - 24)]
        fx, fy, fw = ix, y + vh + 46, iw
    if split:
        out.append(T(fx, fy, "Formato", 15, "muted", 1))
        out += segmented(fx, fy + 28, ["Vídeo MP4", "Áudio MP3"], 0, 48, 17, fw)[0]
        out += field(fx, fy + 96, fw, "Nome", "astronaut_bloom", hint="Letras minúsculas, números e _")
        out += field(fx, fy + 218, fw, "Playlist", "cinematic", select=True)
        out += field(fx, fy + 308, fw, "Categoria", "Cinematic", select=True)
        by = min(fy + 416, y + ph - 82)
        out += B(fx, by, "Baixar vídeo", "download", "primary", 58, 19, fw)
        if by + 96 < y + ph:
            out.append(T(fx, by + 70, "Vai para cinematic\\video\\astronaut_bloom.mp4", 14, "muted", 0, fw))
    else:
        half = (fw - 16) / 2
        out.append(T(ix + vw + 24, y + 108, "Formato", 15, "muted", 1))
        out += segmented(ix + vw + 24, y + 136, ["Vídeo MP4", "Áudio MP3"], 0, 48, 16, iw - vw - 24)[0]
        out += field(fx, fy, fw, "Nome", "astronaut_bloom", hint="Letras minúsculas, números e _")
        out += field(fx, fy + 120, half, "Playlist", "cinematic", select=True)
        out += field(fx + half + 16, fy + 120, half, "Categoria", "Cinematic", select=True)
        by = fy + 226
        out += B(fx, by, "Baixar vídeo", "download", "primary", 58, 19, fw)
        if by + 92 < y + ph:
            out.append(T(fx, by + 70, "Vai para cinematic\\video\\astronaut_bloom.mp4", 14, "muted", 0, fw))
    rx = v.right - cw
    return out + _recent_downloads(v, rx, cw, v.bottom - 6)


def source_strip(v: View, x: float, w: float, name: str, img: str, note: str) -> list[Node]:
    y = v.top
    out = [panel(x, y, w, 72), *thumb(x + 10, y + 9, 96, 54, f"{img}.jpg"), T(x + 122, y + 14, name, 17, "text", 1, w - 330),
           T(x + 122, y + 38, note, 15, "muted", 0, w - 330)]
    bw = button(0, 0, "Trocar vídeo", "film")[1]
    return out + B(x + w - bw - 14, y + 14, "Trocar vídeo", "film")


def edit(v: View) -> list[Node]:
    out = chrome(v, "Editar vídeo", "Editar vídeo", "Escolha o trecho, ajuste o enquadramento e salve um clipe novo. O original não muda.")
    cw = round(min(520, max(360, v.w * 0.19)))
    x, w = v.x, v.right - cw - v.pad - v.x
    out += source_strip(v, x, w, "snow_fox_leap", "fox", "travel · 02:30 · 1080p · 25,2 MB")
    th = 196
    y = v.top + 72 + v.pad
    ph = v.bottom - th - v.pad - y
    out.append(R(x, y, w, ph, "#000000", 8))
    vh = ph - 62
    vw = min(w, vh * 16 / 9)
    vh = vw * 9 / 16
    vx, vy = x + (w - vw) / 2, y + (ph - 56 - vh) / 2
    out.append(R(vx, vy, vw, vh, "#000000", 0, img="fox.jpg"))
    kw = vh * 9 / 16
    kx = vx + vw * 0.42 - kw / 2
    out += [R(vx, vy, kx - vx, vh, "#000000a6", 0), R(kx + kw, vy, vx + vw - kx - kw, vh, "#000000a6", 0), R(kx, vy, kw, vh, None, 0, ON_VIDEO, 3)]
    for i in (1, 2):
        out += [R(kx + kw * i / 3, vy, 1, vh, "#ffffff59", 0), R(kx, vy + vh * i / 3, kw, 1, "#ffffff59", 0)]
    cy = y + ph - 29
    out += [I(x + 20, cy - 12, "play", 24, "#ffffff", solid=True), I(x + 60, cy - 12, "volume-2", 24, "#ffffff"),
            M(x + 102, cy, "00:41 / 02:30", 16, "#ffffff"), I(x + w - 44, cy - 12, "maximize", 24, "#ffffff")]
    ty = v.bottom - th
    out += [panel(x, ty, w, th), M(x + 20, ty + 26, "Arraste as alças para marcar o trecho", 16, "text", 1, w - 280)]
    out.append(M(x + 20, ty + 26, "Trecho: 24 segundos", 16, "acc", 1, w - 40, "right"))
    tx, tw_, sy, sh = x + 28, w - 56, ty + 54, 84
    n = max(8, round(tw_ / 128))
    imgs = ["fox", "fox", "fox", "fox", "fox"]
    for i in range(n):
        out.append(R(tx + i * tw_ / n, sy, tw_ / n - 2, sh, "raised", 3, img=f"{imgs[i % 5]}.jpg"))
    a, b = tx + tw_ * 0.24, tx + tw_ * 0.42
    out += [R(tx, sy, a - tx, sh, "#000000b3", 3), R(b, sy, tx + tw_ - b, sh, "#000000b3", 3), R(a, sy - 3, b - a, sh + 6, None, 6, "acc", 3),
            R(a - 9, sy - 3, 16, sh + 6, "acc", 5), R(b - 7, sy - 3, 16, sh + 6, "acc", 5), R(a - 2, sy + 26, 2, 32, "onacc", 1),
            R(b, sy + 26, 2, 32, "onacc", 1), R(tx + tw_ * 0.3, sy - 8, 3, sh + 16, "#ffffff", 1),
            M(a - 24, sy + sh + 24, "00:36", 15, "acc", 1), M(b - 20, sy + sh + 24, "01:00", 15, "acc", 1),
            M(tx, sy + sh + 24, "00:00", 14, "muted"), M(tx, sy + sh + 24, "02:30", 14, "muted", 0, tw_, "right")]
    px, ix, iw = v.right - cw, v.right - cw + 20, cw - 40
    y = v.top
    out += [panel(px, y, cw, v.bottom - y), M(ix, y + 30, "Novo clipe", 20, "text", 2), T(ix, y + 64, "Enquadramento", 15, "muted", 1)]
    ratios = [("Original", 34, 20), ("9:16", 17, 30), ("1:1", 25, 25), ("16:9", 36, 20), ("Livre", 28, 24)]
    rw = (iw - 4 * 8) / 5
    for i, (label, rx, ry) in enumerate(ratios):
        bx = ix + i * (rw + 8)
        out += [R(bx, y + 90, rw, 74, "soft" if i == 1 else "bg", 6, "acc" if i == 1 else "line", 2 if i == 1 else 1),
                R(bx + (rw - rx) / 2, y + 100 + (30 - ry) / 2, rx, ry, None, 3, "acc" if i == 1 else "muted", 2),
                M(bx, y + 149, label, 14, "text" if i == 1 else "muted", 1 if i == 1 else 0, rw, "center")]
    half = (iw - 12) / 2
    out += field(ix, y + 184, half, "Início", "00:36") + field(ix + half + 12, y + 184, half, "Fim", "01:00")
    out += field(ix, y + 276, iw, "Nome", "snow_fox_jump")
    out += field(ix, y + 368, iw, "Playlist", "travel", select=True) + field(ix, y + 460, iw, "Categoria", "Travel", select=True)
    by = v.bottom - 78
    out += B(ix, by, "Salvar clipe de 24 s", "check", "primary", 58, 18, iw)
    if by - 58 > y + 542:
        out += B(ix, by - 58, "Ver só o trecho", "play", w=iw, h=48)
    return out


def pick(v: View) -> list[Node]:
    """First step of Editar and 60 segundos: the library, large, one click to choose."""
    out = chrome(v, "Editar vídeo", "Editar vídeo", "Escolha um vídeo para começar.")
    x, w, y = v.x, v.right - v.x, v.top
    uw = button(0, 0, "Enviar arquivo", "upload")[1]
    out += field(x, y, min(560, w - uw - 20), None, "Buscar por nome", "search", 44, 16, placeholder=True) + B(v.right - uw, y, "Enviar arquivo", "upload")
    out += chips(x, y + 60, ["Recentes", "cinematic", "fashion", "music", "travel", "sports", "food"], 0, 38, 15)
    cols = max(4, round(w / 380))
    card = (w - (cols - 1) * 18) / cols
    ih = card * 9 / 16
    top = y + 118
    videos = [c for c in CLIPS if c[6]]
    for i, clip in enumerate(videos):
        cx, cy = x + (i % cols) * (card + 18), top + (i // cols) * (ih + 74)
        if cy + ih + 58 > v.bottom:
            break
        out += thumb(cx, cy, card, ih, f"{clip[6]}.jpg", clip[4], 6, 15)
        if i == 1:
            out.append(R(cx, cy, card, ih, None, 6, "acc", 3))
        out += [T(cx + 2, cy + ih + 9, clip[0], 17, "text", 1, card - 4), T(cx + 2, cy + ih + 33, f"{clip[1]} · {clip[8]} · {clip[5]}", 15, "muted", 0, card - 4)]
    return out


def split60(v: View) -> list[Node]:
    out = chrome(v, "60 segundos", "60 segundos", "Divida um vídeo longo em partes de 1 minuto para Reels, Shorts e TikTok.")
    cw = round(min(480, max(340, v.w * 0.18)))
    x, w = v.x, v.right - cw - v.pad - v.x
    out += source_strip(v, x, w, "neon_night_walk", "neon", "cinematic · 14:48 · 872p · dá 15 partes")
    y = v.top + 72 + v.pad
    out += [panel(x, y, w, v.bottom - y), M(x + 20, y + 30, "Escolha as partes", 18, "text", 1)]
    label = "Desmarcar todas"
    out += B(x + w - 20 - tw(label, 16, True) - 36, y + 9, label, None, "quiet", 42, 16)
    out.append(M(x + 200, y + 30, "14 de 15 marcadas", 16, "muted"))
    gx, gy, gw, gh = x + 20, y + 62, w - 40, v.bottom - y - 82
    cols = 3  # The largest cards that still show the 15 parts without scrolling.
    while True:
        card = (gw - (cols - 1) * 14) / cols
        ih = card * 9 / 16
        rows = -(-15 // cols)
        if rows * (ih + 62) - 14 <= gh or cols >= 8:
            break
        cols += 1
    imgs = ["neon", "fox", "astronaut", "ridge", "helmet", "underwater", "chrome", "cyber", "citrus", "skater", "desert", "surf",
            "ramen", "stage", "skater"]
    for i in range(15):
        cx, cy = gx + (i % cols) * (card + 14), gy + (i // cols) * (ih + 62)
        if cy + ih + 44 > v.bottom - 4:
            break
        on = i != 3
        out += thumb(cx, cy, card, ih, f"{imgs[i]}.jpg", "48 s" if i == 14 else "60 s", 6)
        if not on:
            out.append(R(cx, cy, card, ih, "scrim", 6))
        else:
            out.append(R(cx, cy, card, ih, None, 6, "acc", 2))
        out += check(cx + 10, cy + 10, on)
        out += [T(cx + 2, cy + ih + 7, f"Parte {i + 1}", 15, "text" if on else "dim", 1),
                M(cx, cy + ih + 17, f"{i:02d}:00", 14, "muted", 0, card - 2, "right")]
    px, ix, iw = v.right - cw, v.right - cw + 20, cw - 40
    y = v.top
    out += [panel(px, y, cw, v.bottom - y), M(ix, y + 30, "Novos clipes", 20, "text", 2)]
    out += field(ix, y + 62, iw, "Nome base", "neon_night_walk_parte", hint="neon_night_walk_parte_01, neon_night_walk_parte_02…")
    out += field(ix, y + 190, iw, "Playlist", "fashion", select=True) + field(ix, y + 282, iw, "Categoria", "Fashion", select=True)
    note = "A última parte tem 48 segundos"
    out += [R(ix, y + 384, iw, 48, "infosoft", 6), I(ix + 14, y + 398, "info", 20, "info"), M(ix + 44, y + 408, note, 15, "text", 0, iw - 58)]
    return out + B(ix, v.bottom - 78, "Criar 14 clipes", "timer", "primary", 58, 18, iw)


def history(v: View) -> list[Node]:
    out = chrome(v, "Histórico", "Histórico", "Tudo que você baixou, cortou e organizou.")
    cw = v.aside()
    x, w = v.x, v.right - cw - v.pad - v.x
    exp_label = "Exportar"
    exp_w = button(0, 0, exp_label, "download", h=46, size=15)[1]
    chip_items = ["Tudo", "Downloads", "Edições", "60 segundos", "Áudios", "Organização"]
    chip_count = 6 if w > 920 else 4 if w > 680 else 3
    out += chips(x, v.top + 4, chip_items[:chip_count], 0, 38, 15)
    out += B(x + w - exp_w, v.top, exp_label, "download", h=46, size=15)
    if w > 1180:
        out += field(x + w - exp_w - 10 - 240, v.top, 240, None, "Buscar", "search", 46, 16, placeholder=True)
    y = v.top + 62
    out.append(panel(x, y, w, v.bottom - y))
    events = [("Hoje", None, None, None), ("neon_night_walk", "Baixado do YouTube · cinematic · 179,9 MB", "neon", "08:20"),
              ("helmet_reflection", "Corte de 45 s de astronaut_bloom · cinematic", "astronaut", "08:17"),
              ("snow_fox_jump", "Corte 9:16 de snow_fox_leap · travel", "fox", "08:16"),
              ("alpine_ambience", "Áudio MP3 de snow_fox_leap · travel", None, "08:16"),
              ("*", "6 playlists criadas: cinematic, fashion, music, travel, sports, food", "folder", "08:16"),
              ("Ontem", None, None, None), ("chrome_editorial", "Baixado do YouTube · fashion · 40,2 MB", "chrome", "21:09"),
              ("*", "citrus_splash foi para a playlist food", "arrow-right", "20:58"),
              ("cyber_skyline", "Baixado do YouTube · cinematic · 62,7 MB", "cyber", "20:41"),
              ("underwater_dance", "Baixado do YouTube · music · 77,4 MB", "underwater", "20:33"),
              ("desert_drift", "Baixado do YouTube · sports · 60,4 MB", "desert", "20:10"),
              ("citrus_splash", "Baixado do YouTube · food · 29,1 MB", "citrus", "20:02"),
              ("ridge_view", "Corte de 18 s de astronaut_bloom · cinematic", "ridge", "19:47"),
              ("surf_barrel_loop", "Corte de 12 s de cyber_skyline · fashion", "surf", "19:40")]
    ry, first = y + 10, True
    for name, meta, img, time in events:
        need = 44 if meta is None else 46 if name == "*" else 82
        if ry + need > v.bottom - 6:
            break
        if meta is None:
            out.append(M(x + 20, ry + 22, name, 16, "muted", 1))
        elif name == "*":
            out += [I(x + 60, ry + 13, img, 18, "dim"), M(x + 142, ry + 22, meta, 15, "muted", 0, w - 260), M(x + 20, ry + 22, time, 14, "dim", 0, w - 40, "right")]
        else:
            if first:
                out += [R(x + 6, ry, w - 12, 78, "soft", 6), handle(x + 6, ry + 18, 42)]
            out += thumb(x + 22, ry + 8, 108, 61, f"{img}.jpg") if img else audio(x + 22, ry + 8, 108, 61)
            act = first and w > 700
            tail = 400 if act else 90
            out += [T(x + 146, ry + 17, name, 17, "text", 1, w - 160 - tail), T(x + 146, ry + 42, meta, 15, "muted", 0, w - 160 - tail)]
            if act:
                bx = x + w - 90 - 268
                out += B(bx, ry + 18, "Editar", "scissors", h=42, size=15, w=112) + B(bx + 120, ry + 18, "60 s", "timer", h=42, size=15, w=94)
                out += iconbtn(bx + 222, ry + 17, "ellipsis", 44, "text")
            out.append(M(x + 20, ry + 39, time, 14, "dim", 0, w - 40, "right"))
            first = False
        ry += need
    return out + clip_panel(v, v.right - cw, v.top, cw)


def assistants(v: View) -> list[Node]:
    out = chrome(v, "Agentes", "Agentes", "Peça em uma frase e o seu assistente de IA baixa, corta e organiza os clipes.")
    full = v.right - v.x
    cw = min(600, round(full * 0.34))
    w = full - cw - v.pad
    x, y = v.x, v.top
    ref_h = 64
    ref_y = v.bottom - ref_h
    steps_h = ref_y - v.pad - y
    out += [panel(x, y, w, steps_h), M(x + 24, y + 32, "1. Escolha o seu assistente", 18, "text", 1)]
    names = ["Claude Desktop", "Claude Code", "Cursor", "VS Code", "Outro"]
    bw = (w - 48 - 4 * 10) / 5
    for i, name in enumerate(names):
        bx = x + 24 + i * (bw + 10)
        out += [R(bx, y + 60, bw, 58, "soft" if i == 0 else "bg", 6, "acc" if i == 0 else "line", 2 if i == 0 else 1),
                M(bx + 6, y + 89, name, 15, "text" if i == 0 else "muted", 1 if i == 0 else 0, bw - 12, "center")]
    cy = y + 146
    out += [M(x + 24, cy + 12, "2. Copie a configuração", 18, "text", 1),
            M(x + 24, cy + 42, "Cole em Configurações, Desenvolvedor, Editar configuração.", 15, "muted", 0, w - 48)]
    code = ["{", '  "mcpServers": {', '    "doclip": {', '      "command": "C:\\\\DoClip\\\\doclip-desktop.exe",', '      "args": ["--mcp"]', "    }", "  }", "}"]
    lh = 25
    ch = len(code) * lh + 32
    out.append(R(x + 24, cy + 66, w - 48, ch, "bg", 6, "line"))
    for i, line in enumerate(code):
        out.append(T(x + 44 + (len(line) - len(line.lstrip())) * 9, cy + 82 + i * lh, line.strip(), 15, "text", 0, w - 110))
    out += B(x + w - 24 - 12 - 116, cy + 78, "Copiar", "copy", "primary", 44, 16, 116)
    y3 = cy + 66 + ch + 26
    out += [M(x + 24, y3 + 12, "3. Reinicie o assistente e faça um pedido", 18, "text", 1)]
    if y3 + 74 < ref_y - v.pad - 8:
        out += [*tag(x + 24, y3 + 40, "Funciona mesmo com o DoClip fechado", "ok", "circle-check", 15, 34)]
    show_w = button(0, 0, "Mostrar", None, "quiet", 40, 15)[1]
    out += [panel(x, ref_y, w, ref_h), M(x + 24, ref_y + ref_h / 2, "29 ferramentas disponíveis", 17, "text", 1, w - show_w - 64),
            *B(x + w - 20 - show_w, ref_y + 12, "Mostrar", None, "quiet", 40, 15)]
    rx, rw = x + w + v.pad, min(cw, v.right - (x + w + v.pad))
    asks = [
        "Baixe este link na playlist food",
        "Corte de 0:36 a 1:00 em 9:16",
        "Divida o último vídeo em 60 s",
        "Renomeie os clipes sem categoria",
        "Baixe todas as playlists deste canal em MP3",
    ]
    row_h, row_gap = 46, 8
    ah = 60 + len(asks) * (row_h + row_gap) + 10
    out += [panel(rx, y, rw, ah), M(rx + 22, y + 32, "Experimente pedir", 18, "text", 1)]
    qy = y + 58
    for ask in asks:
        out += [R(rx + 22, qy, rw - 44, row_h, "bg", 6, "line"), M(rx + 36, qy + row_h / 2, ask, 15, "text", 0, rw - 112),
                I(rx + rw - 54, qy + (row_h - 20) / 2, "copy", 20, "muted")]
        qy += row_h + row_gap
    sy = y + ah + v.pad
    out += [panel(rx, sy, rw, v.bottom - sy), M(rx + 22, sy + 34, "Acesso por HTTP", 18, "text", 1), *switch(rx + rw - 72, sy + 20, False),
            T(rx + 22, sy + 62, "Só para assistentes que não abrem programas. Vale apenas neste computador e desliga quando o DoClip fecha.", 15, "muted", 0, rw - 44, lh=23)]
    return out


def setting_row(x: float, y: float, w: float, title: str, desc: str) -> list[Node]:
    return [T(x, y + 14, title, 17, "text", 1, w), T(x, y + 39, desc, 15, "muted", 0, w)]


def settings(v: View) -> list[Node]:
    out = chrome(v, "Configurações", "Configurações")
    iw = 216 if v.narrow else 250
    x, y = v.x, v.top
    index = [("Aparência", "palette"), ("Conta e segurança", "shield"), ("Pastas e ferramentas", "folder"), ("Atualizações", "download")]
    for i, (label, icon) in enumerate(index):
        if i == 0:
            out += [R(x, y, iw, 46, "soft", 6), handle(x, y + 8, 30)]
        out += [I(x + 16, y + 13, icon, 20, "acc" if i == 0 else "muted"), M(x + 48, y + 23, label, 16, "text" if i == 0 else "muted", 1 if i == 0 else 0, iw - 54)]
        y += 50
    cx = x + iw + v.pad + 4
    room = v.right - cx
    two = room > 1500
    pw = (room - v.pad) / 2 if two else min(room, 1100)

    def appearance(px: float, py: float) -> float:
        h = 392
        ix, w = px + 24, pw - 48
        out.extend([panel(px, py, pw, h), M(ix, py + 32, "Aparência", 20, "text", 2)])
        ry = py + 54
        out.extend(setting_row(ix, ry, w - 250, "Tema", "Também dá para trocar no rodapé da barra lateral"))
        seg, sw = segmented(0, 0, ["Escuro", "Claro"], 0)
        out.extend(segmented(px + pw - 24 - sw, ry + 16, ["Escuro", "Claro"], 0)[0] + [hr(ix, ry + 82, w)])
        ry += 84
        out.extend(setting_row(ix, ry, w - 300, "Cor de destaque", "Botões, seleção e player"))
        for i, color in enumerate(["#1db954", "#3b82f6", "#ef4444", "#f97316", "#ffffff", "#9b72f7"]):
            bx = px + pw - 24 - (6 - i) * 46 + 8
            out.append(R(bx, ry + 22, 34, 34, color, 17, "line"))
            if i == 0:
                out.extend([R(bx - 4, ry + 18, 42, 42, None, 21, "acc", 2), I(bx + 8, ry + 30, "check", 18, "#04130a", 2.6)])
        out.append(hr(ix, ry + 82, w))
        ry += 84
        out.extend(setting_row(ix, ry, w - 200, "Tamanho do texto", "O DoClip já se ajusta ao monitor"))
        out.extend(field(px + pw - 24 - 150, ry + 16, 150, None, "100%", None, 46, 16, select=True) + [hr(ix, ry + 82, w)])
        ry += 84
        out.extend(setting_row(ix, ry, w - 200, "Idioma", "Vale para o app inteiro"))
        out.extend(field(px + pw - 24 - 170, ry + 16, 170, None, "Português", None, 46, 16, select=True))
        return py + h + v.pad

    def account(px: float, py: float, fill_bottom: bool) -> float:
        rows = [("Senha", "Vale para entrar neste computador", "Trocar senha", None),
                ("Códigos de recuperação", "5 disponíveis para quando esquecer a senha", "Gerar novos", None),
                ("Verificação em duas etapas", "Desligada. Peça um código do celular ao entrar", "Ativar", None),
                ("Sair sozinho", "Depois de um tempo sem uso", None, "Nunca"),
                ("Permitir apagar clipes", "Volta a ficar bloqueado quando o DoClip fecha", None, "switch")]
        head = 76
        shown = [r for i, r in enumerate(rows) if py + head + (i + 1) * 78 <= v.bottom + 2]
        if len(shown) < 1:
            return py
        h = (v.bottom - py) if fill_bottom else (head + len(shown) * 78 + 8)
        ix, w = px + 24, pw - 48
        out.extend([panel(px, py, pw, h), M(ix, py + 30, "Conta e segurança", 20, "text", 2),
                    T(ix, py + 48, "Conectado como demo", 14, "muted", 0, w)])
        for i, (title, desc, action, value) in enumerate(shown):
            ry = py + head + i * 78
            out.append(hr(ix, ry, w))
            out.extend(setting_row(ix, ry, w - 200, title, desc))
            if action:
                bw = button(0, 0, action)[1]
                out.extend(B(px + pw - 24 - bw, ry + 16, action))
            elif value == "switch":
                out.extend(switch(px + pw - 24 - 50, ry + 24, False))
            else:
                out.extend(field(px + pw - 24 - 150, ry + 15, 150, None, value or "", None, 46, 16, select=True))
        return py + h + v.pad

    def extras(px: float, py: float) -> float:
        rows = [("Pasta dos clipes", "C:\\DoClip\\exports", "Abrir"), ("Ferramentas de vídeo", "yt-dlp, FFmpeg e whisper-cli encontrados", "Verificar"),
                ("Atualizações automáticas", "Versão 0.20.0, a mais recente", "Procurar")]
        shown = [r for i, r in enumerate(rows) if py + 54 + (i + 1) * 80 <= v.bottom + 2]
        if not shown:
            return py
        ix, w = px + 24, pw - 48
        out.extend([panel(px, py, pw, v.bottom - py), M(ix, py + 32, "Programa", 20, "text", 2)])
        for i, (title, desc, action) in enumerate(shown):
            ry = py + 50 + i * 80
            if i:
                out.append(hr(ix, ry, w))
            out.extend(setting_row(ix, ry, w - 190, title, desc))
            bw = button(0, 0, action)[1]
            out.extend(B(px + pw - 24 - bw, ry + 17, action))
        return v.bottom + v.pad

    end = appearance(cx, v.top)
    if two:
        extras(cx, end)
        account(cx + pw + v.pad, v.top, True)
    else:
        account(cx, end, True)
    return out


def _auth_shell(v: View, title: str, note: str | None, body_h: float) -> tuple[list[Node], float, float, float]:
    """Centred form alone on the background: no film stills, no card, footer at the bottom."""
    fw = 400
    x = (v.w - fw) / 2
    head_h = 112 + (36 if note else 0)
    total_h = head_h + body_h
    fy = v.h - 56
    y = max(32, (fy - 16 - total_h) / 2)
    out = [R(0, 0, v.w, v.h, "bg", 0), R(x + (fw - 56) / 2, y, 56, 56, None, 0, img="logo.png"),
           T(x, y + 70, title, 28, "text", 2, fw, "center")]
    if note:
        out.append(T(x, y + 108, note, 15, "muted", 0, fw, "center"))
    theme_label, theme_icon = ("Tema escuro", "moon") if is_light() else ("Tema claro", "sun")
    out += B(x, fy, theme_label, theme_icon, "quiet", 40, 15)
    out.append(M(x, fy + 20, "DoClip 0.19.0", 14, "dim", 0, fw, "right"))
    return out, x, y + head_h + 12, fw


def _password_rules(x: float, y: float, met_count: int = 5) -> tuple[list[Node], float]:
    rules = ["Pelo menos 8 caracteres", "Uma letra maiúscula", "Uma letra minúscula", "Um número", "Um caractere especial"]
    out = []
    for i, label in enumerate(rules):
        met = i < met_count
        ink = "ok" if met else "muted"
        out += [I(x, y + 2, "circle-check" if met else "circle", 16, ink), M(x + 24, y + 10, label, 14, ink)]
        y += 22
    return out, y


def login(v: View) -> list[Node]:
    out, x, y, fw = _auth_shell(v, "Entre na sua biblioteca", None, 376)
    out += field(x, y, fw, "Usuário", "demo", "user", 52) + field(x, y + 96, fw, "Senha", "••••••••••••", "lock", 52)
    out += iconbtn(x + fw - 48, y + 128, "eye", 44)
    out += check(x, y + 196, True) + [M(x + 36, y + 208, "Lembrar meu usuário", 16, "text")]
    out += B(x, y + 246, "Entrar", None, "primary", 56, 18, fw)
    out += [M(x, y + 332, "Criar conta", 16, "acc", 1), M(x, y + 332, "Esqueci a senha", 16, "acc", 1, fw, "right")]
    return out


def create_account(v: View) -> list[Node]:
    """First run: Create your account, without subtitle or links to sign in or recover."""
    out, x, y, fw = _auth_shell(v, "Crie sua conta", None, 412)
    out += field(x, y, fw, "Usuário", "demo", "user", 52, hint="De 3 a 16 letras minúsculas")
    out += field(x, y + 116, fw, "Senha", "••••••••••••", "lock", 52) + iconbtn(x + fw - 48, y + 148, "eye", 44)
    rules, ry = _password_rules(x, y + 216, 5)
    out += rules + B(x, ry + 14, "Criar conta", None, "primary", 56, 18, fw)
    return out


def recover(v: View) -> list[Node]:
    out, x, y, fw = _auth_shell(v, "Recupere sua conta", "Use um código de recuperação para trocar a senha.", 520)
    out += field(x, y, fw, "Usuário", "demo", "user", 48)
    out += field(x, y + 90, fw, "Código de recuperação", "ABCD-1234", "key-round", 48)
    out += field(x, y + 180, fw, "Nova senha", "••••••••••••", "lock", 48) + iconbtn(x + fw - 46, y + 210, "eye", 42)
    rules, ry = _password_rules(x, y + 274, 5)
    out += rules + B(x, ry + 12, "Recuperar conta", None, "primary", 54, 18, fw)
    out += [I(x, ry + 84, "arrow-left", 16, "acc"), M(x + 24, ry + 92, "Voltar para entrar", 15, "acc", 1)]
    return out


def backup_codes(v: View) -> list[Node]:
    out, x, y, fw = _auth_shell(v, "Códigos de recuperação", "Guarde em lugar seguro. Eles aparecem só desta vez.", 336)
    codes = ["K7M2-P9Q4", "R4T8-W2X6", "B5N9-V3C7", "D8F2-H6J4", "L3P7-M9Z5"]
    out.append(R(x, y, fw, 178, "card", 6, "line"))
    for i, code in enumerate(codes):
        out += [M(x + 18, y + 23 + i * 33, f"{i + 1}.", 15, "muted"), M(x + 48, y + 23 + i * 33, code, 17, "text", 1)]
    out += B(x, y + 194, "Copiar os códigos", "copy", "secondary", 48, 16, fw)
    out += B(x, y + 256, "Entrar no DoClip", None, "primary", 56, 18, fw)
    return out


def dialog(v: View) -> list[Node]:
    out = library(v)
    w, h = 680, 640
    x, y = (v.w - w) / 2, (v.h - h) / 2
    ix, iw = x + 28, w - 56
    out += [R(0, 0, v.w, v.h, "scrim", 0), R(x, y, w, h, "card", 10, "line"), M(ix, y + 40, "Editar playlist", 23, "text", 2), *iconbtn(x + w - 64, y + 18, "x", 44)]
    out += [R(ix, y + 84, 148, 148, "raised", 8, img="cover_cinematic.jpg"), *B(ix, y + 242, "Trocar capa", "upload", h=42, size=15, w=148)]
    out += field(ix + 172, y + 80, iw - 172, "Nome", "cinematic", hint="A pasta no computador muda junto")
    out += field(ix + 172, y + 200, iw - 172, "Descrição", "Filmes abertos da DoClip Demo")
    out += [hr(ix, y + 320, iw), T(ix, y + 338, "Mover os 4 clipes para outra playlist", 17, "text", 1)]
    mw = button(0, 0, "Mover", "arrow-right", h=48)[1]
    out += field(ix, y + 370, iw - mw - 12, None, "Escolha a playlist", placeholder=True, select=True) + B(ix + iw - mw, y + 370, "Mover", "arrow-right", h=48)
    out += [hr(ix, y + 442, iw), T(ix, y + 460, "Apagar playlist", 17, "text", 1),
            T(ix, y + 486, "Você escolhe antes se os clipes vão junto ou não.", 15, "muted", 0, iw - 150)]
    dw = button(0, 0, "Apagar", "trash-2", "danger")[1]
    out += B(ix + iw - dw, y + 460, "Apagar", "trash-2", "danger")
    out.append(hr(x, y + h - 84, w))
    zip_w = button(0, 0, "Exportar .zip", "download", h=50, size=15)[1]
    rar_w = button(0, 0, ".rar", "download", h=50, size=15)[1]
    out += B(ix, y + h - 66, "Exportar .zip", "download", h=50, size=15, w=zip_w) + B(ix + zip_w + 8, y + h - 66, ".rar", "download", h=50, size=15, w=rar_w)
    sw = button(0, 0, "Salvar", None, "primary", 50)[1] + 30
    out += B(ix + iw - sw, y + h - 66, "Salvar", None, "primary", 50, 17, sw) + B(ix + iw - sw - 130, y + h - 66, "Cancelar", None, "quiet", 50, 17, 118)
    return out


def new_playlist_dialog(v: View) -> list[Node]:
    """Create either a top-level Artist / parent folder or a Playlist inside an Artist."""
    out = library(v)
    w, h = 540, 480
    x, y = (v.w - w) / 2, (v.h - h) / 2
    ix, iw = x + 28, w - 56
    out += [R(0, 0, v.w, v.h, "scrim", 0), R(x, y, w, h, "card", 10, "line"),
            M(ix, y + 40, "Nova playlist", 23, "text", 2), *iconbtn(x + w - 64, y + 18, "x", 44)]
    out += segmented(ix, y + 76, ["Artista / pasta", "Playlist no artista"], 1, 46, 15, iw)[0]
    out += field(ix, y + 140, iw, "Artista / pasta pai", "studio_nova", select=True)
    out += field(ix, y + 236, iw, "Nome", "ambient_vol_2", hint="Letras minúsculas, números e _")
    out.append(hr(x, y + h - 84, w))
    sw = button(0, 0, "Criar playlist", None, "primary", 50)[1] + 24
    out += B(ix + iw - sw, y + h - 66, "Criar playlist", None, "primary", 50, 17, sw) + B(ix + iw - sw - 130, y + h - 66, "Cancelar", None, "quiet", 50, 17, 118)
    return out


def convert_media(v: View) -> list[Node]:
    """Convert Video, Audio, Video to GIF, and Compress with FFmpeg."""
    out = chrome(v, "Converter", "Converter mídia", "Converta vídeo, extraia ou converta áudio (com normalização LUFS), gere GIFs ou comprima localmente.")
    cw = v.aside()
    x, w = v.x, v.right - cw - v.pad - v.x
    y = v.top
    tabs = ["Vídeo", "Áudio", "Vídeo para GIF", "Comprimir"]
    seg, _ = segmented(x, y, tabs, 0, 44, 15)
    out += seg
    y += 58
    out.append(panel(x, y, w, v.bottom - y))
    ix, iw = x + 22, w - 44
    half = (iw - 14) / 2
    out += [
        M(ix, y + 28, "Arquivo de entrada", 18, "text", 1),
        R(ix, y + 52, iw, 68, "bg", 8, "line"),
        *thumb(ix + 12, y + 60, 92, 52, "neon.jpg", "14:48"),
        T(ix + 118, y + 64, "neon_night_walk.mp4", 16, "text", 1, iw - 240),
        T(ix + 118, y + 88, "MP4 · H.264 · 872p · 179,9 MB", 14, "muted", 0, iw - 240),
        *B(ix + iw - 118, y + 64, "Trocar", "folder", "secondary", 42, 15, 106),
    ]
    fy = y + 138
    out += field(ix, fy, half, "Formato de saída", "MP4 (.mp4)", None, 44, 15, select=True)
    out += field(ix + half + 14, fy, half, "Codec de vídeo", "H.264 (compatível)", None, 44, 15, select=True)
    fy += 88
    out += field(ix, fy, half, "Qualidade (CRF)", "23 (equilibrado)", None, 44, 15, select=True)
    out += field(ix + half + 14, fy, half, "Resolução máxima", "1080p (original)", None, 44, 15, select=True)
    fy += 88
    out += field(ix, fy, half, "FPS", "Manter original", None, 44, 15, select=True)
    out += field(ix + half + 14, fy, half, "Áudio", "AAC 192 kbps (copiar ou recodificar)", None, 44, 15, select=True)
    fy += 88
    if fy + 80 <= v.bottom - 76:
        out += [hr(ix, fy, iw), M(ix, fy + 26, "Normalização de áudio (EBU R128 -16 LUFS)", 15, "text", 1),
                *switch(ix + iw - 50, fy + 12, True)]
    out += B(ix, v.bottom - 68, "Converter e salvar na biblioteca", "repeat", "primary", 50, 16, min(360, iw))

    rx = v.right - cw
    out += [panel(rx, v.top, cw, v.bottom - v.top), M(rx + 22, v.top + 30, "Perfis rápidos", 18, "text", 1)]
    py = v.top + 58
    presets = [
        ("MP4 compatível", "H.264 + AAC · ideal para celular e web", "film"),
        ("WebM leve", "VP9 + Opus · até 40% menor", "shrink"),
        ("Áudio MP3 / FLAC / Opus", "Normalização -16 LUFS de 2 passos", "audio-lines"),
        ("GIF animado (2 passos)", "Paleta otimizada, até 15 s", "sparkles"),
    ]
    for title, desc, icon in presets:
        if py + 76 > v.bottom - 16:
            break
        out += [R(rx + 20, py, cw - 40, 68, "bg", 8, "line"), I(rx + 36, py + 23, icon, 22, "acc"),
                T(rx + 70, py + 14, title, 15, "text", 1, cw - 110),
                T(rx + 70, py + 37, desc, 13, "muted", 0, cw - 110)]
        py += 78
    return out


def transcribe_media(v: View) -> list[Node]:
    """Local offline speech-to-text using whisper.cpp models with TXT/SRT/VTT export."""
    out = chrome(v, "Transcrever", "Transcrever áudio e vídeo", "Fala para texto 100% offline com whisper.cpp. Exporte TXT, SRT ou VTT e anexe legendas ao clipe.")
    cw = v.aside()
    x, w = v.x, v.right - cw - v.pad - v.x
    y = v.top
    out.append(panel(x, y, w, v.bottom - y))
    ix, iw = x + 22, w - 44
    half = (iw - 14) / 2
    out += [
        R(ix, y + 18, iw, 66, "bg", 8, "line"),
        *audio(ix + 12, y + 25, 84, 52),
        T(ix + 110, y + 30, "alpine_ambience.mp3", 16, "text", 1, iw - 230),
        T(ix + 110, y + 54, "MP3 · 02:30 · 3,2 MB · whisper-cli pronto", 14, "muted", 0, iw - 230),
        *B(ix + iw - 118, y + 30, "Trocar", "folder", "secondary", 42, 15, 106),
    ]
    fy = y + 100
    out += field(ix, fy, half, "Modelo Whisper (local)", "Small · 466 MB · baixado", None, 44, 15, select=True)
    out += field(ix + half + 14, fy, half, "Idioma falado", "Detectar automaticamente", None, 44, 15, select=True)
    fy += 88
    out += [
        *B(ix, fy, "Transcrever agora", "captions", "primary", 46, 16, 216),
        *B(ix + 228, fy, "Anexar .srt ao clipe", "file-text", "secondary", 46, 15, 204),
    ]
    fy += 64
    out += [hr(ix, fy, iw), M(ix, fy + 24, "Transcrição (segmentos com tempo)", 16, "text", 1)]
    sy = fy + 44
    segs = [
        ("00:00:00", "Bem-vindo. Todos os arquivos ficam no seu computador, sem nuvem."),
        ("00:00:06", "O DoClip usa whisper.cpp localmente e gera legendas SRT e WebVTT."),
        ("00:00:13", "Você pode anexar a legenda direto ao clipe na biblioteca."),
        ("00:00:19", "Os modelos são verificados por SHA-256 antes de serem usados."),
    ]
    for i, (ts, text) in enumerate(segs):
        if sy + 46 > v.bottom - 16:
            break
        if i == 1:
            out += [R(ix, sy, iw, 40, "soft", 6), handle(ix, sy + 6, 28)]
        out += [M(ix + 14, sy + 20, ts, 14, "acc" if i == 1 else "dim", 1),
                M(ix + 102, sy + 20, text, 14, "text" if i == 1 else "muted", 0, iw - 116)]
        sy += 44

    rx = v.right - cw
    out += [panel(rx, v.top, cw, v.bottom - v.top), M(rx + 22, v.top + 30, "Modelos whisper.cpp", 18, "text", 1)]
    my = v.top + 58
    models = [
        ("tiny", "74 MB · mais rápido", True),
        ("base", "141 MB · equilibrado", False),
        ("small", "466 MB · recomendado", True),
        ("medium", "1,43 GB · alta precisão", False),
        ("large-v3-turbo", "1,51 GB · máxima precisão", False),
    ]
    for name, info, installed in models:
        if my + 66 > v.bottom - 110:
            break
        out += [R(rx + 20, my, cw - 40, 58, "bg", 8, "line"),
                T(rx + 34, my + 10, name, 15, "text", 1, cw - 170),
                T(rx + 34, my + 32, info, 13, "muted", 0, cw - 170)]
        if installed:
            out += tag(rx + cw - 126, my + 15, "Instalado", "ok", "circle-check", 13, 28)
        else:
            out += B(rx + cw - 124, my + 11, "Baixar", "download", "secondary", 36, 13, 94)
        my += 66
    out += [hr(rx + 20, v.bottom - 88, cw - 40),
            *B(rx + 20, v.bottom - 70, "Exportar TXT", "copy", "secondary", 42, 14, (cw - 56) / 3),
            *B(rx + 28 + (cw - 56) / 3, v.bottom - 70, "SRT", "download", "secondary", 42, 14, (cw - 56) / 3),
            *B(rx + 36 + 2 * (cw - 56) / 3, v.bottom - 70, "VTT", "download", "secondary", 42, 14, (cw - 56) / 3)]
    return out


def licenses_page(v: View) -> list[Node]:
    """Open-source licenses & credits page matching Toolsusy."""
    out = chrome(v, "Licenças", "Licenças open source", "O código do DoClip é MIT. Veja todas as ferramentas, bibliotecas e fontes creditadas.")
    x, w = v.x, v.right - v.x
    y = v.top
    out += [
        R(x, y, w, 64, "infosoft", 8, "line"),
        I(x + 18, y + 20, "scale", 22, "info"),
        M(x + 52, y + 32, "Aviso copyleft: FFmpeg é GPL-2.0-or-later quando compilado com libx264/libx265. O código próprio do DoClip é MIT.", 15, "text", 0, w - 72),
    ]
    y += 80
    items = [
        ("DoClip", "MIT", "Desktop (GPUI), Web (Axum + React) e Mobile (Slint) open source."),
        ("FFmpeg", "GPL-2.0-or-later", "Conversão, corte, GIF, normalização LUFS e extração de áudio."),
        ("yt-dlp", "Unlicense", "Download de mídia de 31+ plataformas e páginas públicas."),
        ("whisper.cpp", "MIT", "Transcrição offline de fala para texto (TXT, SRT, VTT)."),
        ("GPUI & gpui-kit", "Apache-2.0 / MIT", "Interface nativa acelerada por GPU no Desktop."),
        ("Slint", "GPL-3.0 / Royalty-Free", "Interface nativa para Android."),
        ("Axum, Tokio & SQLite", "MIT / Public Domain", "Servidor web local, runtime assíncrono e banco embutido."),
        ("React, Tailwind & Lucide", "MIT / ISC", "Interface web moderna e conjunto unificado de ícones."),
    ]
    cols = 2 if w >= 900 else 1
    cw = (w - 16 * (cols - 1)) / cols
    for i, (name, spdx, desc) in enumerate(items):
        cx = x + (i % cols) * (cw + 16)
        cy = y + (i // cols) * 102
        if cy + 90 > v.bottom:
            break
        out += [
            panel(cx, cy, cw, 88),
            T(cx + 20, cy + 16, name, 17, "text", 1, cw - 180),
            *tag(cx + cw - 20 - tw(spdx, 13, True) - 24, cy + 14, spdx, "ok" if spdx == "MIT" else "info", None, 13, 26),
            T(cx + 20, cy + 48, desc, 14, "muted", 0, cw - 40),
        ]
    return out


def report_bug_page(v: View) -> list[Node]:
    """Dedicated Report Bug page (removed from Settings), matching Toolsusy."""
    out = chrome(v, "Reportar Bug", "Reportar Bug", "Veja e copie logs sanitizados de erro, ajuste o envio automático ou abra uma issue no GitHub.")
    gh_w = button(0, 0, "Abrir GitHub Issues", "external-link", "primary", 42, 15)[1]
    out += B(v.right - gh_w, 24, "Abrir GitHub Issues", "external-link", "primary", 42, 15, gh_w)
    half = (v.right - v.x - v.pad) / 2
    lx, rx = v.x, v.x + half + v.pad
    y = v.top
    iw = half - 44

    out += [
        panel(lx, y, half, 148),
        M(lx + 22, y + 32, "Envio automático de erros", 18, "text", 1),
        *switch(lx + half - 72, y + 18, True),
        T(lx + 22, y + 60, "Remove caminhos pessoais, URLs e segredos localmente antes de gravar qualquer relatório.", 14, "muted", 0, iw, lh=21),
    ]
    py = y + 164
    out += [
        panel(lx, py, half, 224),
        M(lx + 22, py + 32, "Token GitHub opcional (Issues: R/W)", 18, "text", 1),
        *field(lx + 22, py + 58, iw, "Personal Access Token", "github_pat_••••8a2f", "key-round", 44, 15),
        *B(lx + 22, py + 154, "Salvar", None, "secondary", 42, 15, 108),
        *B(lx + 140, py + 154, "Testar", None, "secondary", 42, 15, 108),
        *B(lx + 258, py + 154, "Remover", "trash-2", "danger", 42, 15, 128),
    ]
    gy = py + 240
    if gy + 150 <= v.bottom:
        out += [
            panel(lx, gy, half, 146),
            M(lx + 22, gy + 30, "GitHub Issues", 18, "text", 1),
            T(lx + 22, gy + 54, "https://github.com/AlexGalhardo/doclip/issues", 14, "acc", 1, iw),
            *B(lx + 22, gy + 86, "Abrir GitHub Issues", "external-link", "secondary", 40, 14, 210),
        ]

    out += [panel(rx, y, half, v.bottom - y), M(rx + 22, y + 32, "Logs recentes sanitizados (3)", 18, "text", 1)]
    copy_w = button(0, 0, "Copiar logs", "copy", "secondary", 38, 14)[1]
    out += B(rx + half - 22 - copy_w, y + 14, "Copiar logs", "copy", "secondary", 38, 14, copy_w)
    ly = y + 66
    for area, fp, msg in [
        ("yt-dlp · há 12 min", "fp:8a1c04 · exit 1", "HTTP 403 em <redacted-url> (cookies ausentes)"),
        ("ffmpeg-convert · há 2 h", "fp:2d94e1 · exit 2", "Codec libvpx-vp9 falhou ao abrir stream de vídeo"),
        ("whisper-cli · ontem", "fp:6f03b8 · timeout", "Modelo small excedeu limite configurado"),
    ]:
        if ly + 96 > v.bottom - 16:
            break
        out += [
            R(rx + 22, ly, iw, 84, "bg", 8, "line"),
            T(rx + 34, ly + 12, area, 15, "text", 1, iw - 116),
            T(rx + 34, ly + 35, fp, 13, "acc", 0, iw - 116),
            T(rx + 34, ly + 56, msg, 13, "dim", 0, iw - 28),
            *iconbtn(rx + half - 22 - 84, ly + 10, "copy", 36, "muted", "raised"),
            *iconbtn(rx + half - 22 - 42, ly + 10, "external-link", 36, "acc", "soft"),
        ]
        ly += 96
    return out


SCREENS = [
    ("01-biblioteca", library),
    ("02-baixar-vazio", download_empty),
    ("02-baixar", download),
    ("03-editar-escolher", pick),
    ("03-editar-video", edit),
    ("04-60-segundos", split60),
    ("04b-converter", convert_media),
    ("04c-transcrever", transcribe_media),
    ("05-historico", history),
    ("06-assistentes", assistants),
    ("07-configuracoes", settings),
    ("07b-licencas", licenses_page),
    ("07c-reportar-bug", report_bug_page),
    ("08-entrar", login),
    ("08-criar-conta", create_account),
    ("08-recuperar", recover),
    ("08-codigos", backup_codes),
    ("09-editar-playlist", dialog),
    ("09b-nova-playlist", new_playlist_dialog),
]
__all__ = ["C", "SCREENS", "View", "fit"]
