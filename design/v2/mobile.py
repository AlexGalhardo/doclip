"""Android screens of the UI v2 round, at 412x915 dp. Text from 12 to 24 sp, touch targets of at least 48 dp."""

from desktop import CATS, CLIPS, LISTS
from ds import (
    DARK,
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
    handle,
    hr,
    iconbtn,
    is_light,
    panel,
    switch,
    thumb,
    tw,
)

W, H = 412, 915
TABS = [("Biblioteca", "library"), ("Baixar", "download"), ("Editar", "scissors"), ("60 s", "timer"), ("Histórico", "history")]
SEEN = [c for c in CLIPS if c[6]]


def base(
    active: str | None,
    title: str,
    sub: str | None = None,
    action: str | None = "settings",
    extra_action: str | None = None,
    back: bool = False,
) -> list[Node]:
    out = [R(0, 0, W, H, "bg", 0), M(20, 20, "10:00", 14, "text", 1), I(W - 42, 11, "hard-drive", 0.1, "bg")]
    x = 16
    if back:
        out += iconbtn(4, 40, "arrow-left", 48, "text")
        x = 56
    right_room = (56 if action else 16) + (48 if extra_action else 0)
    out.append(T(x, 44 if sub else 50, title, 24, "text", 2, W - x - right_room))
    if sub:
        out.append(T(x, 75, sub, 14, "muted", 0, W - x - right_room))
    if extra_action:
        out += iconbtn(W - 104, 44, extra_action, 48)
    if action:
        out += iconbtn(W - 56, 44, action, 48)
    if active:
        out += [R(0, H - 88, W, 88, "side", 0), hr(0, H - 88, W)]
        tw_ = W / 5
        for i, (label, icon) in enumerate(TABS):
            on = label == active
            if on:
                out += [R(i * tw_ + 13, H - 82, tw_ - 26, 32, "soft", 16)]
            out += [I(i * tw_ + tw_ / 2 - 12, H - 78, icon, 24, "acc" if on else "muted"),
                    M(i * tw_, H - 38, label, 12, "text" if on else "muted", 1 if on else 0, tw_, "center")]
    out.append(R(W / 2 - 60, H - 9, 120, 4, "muted", 2))
    return out


def row(x: float, y: float, w: float, clip: tuple, sub: str, icon: str | None = "ellipsis", on: bool = False) -> list[Node]:
    out = [R(x - 8, y - 6, w + 8, 72, "soft", 6), handle(x - 8, y + 8, 44)] if on else []
    out += thumb(x, y, 106, 60, f"{clip[6]}.jpg", clip[4], size=12) if clip[6] else audio(x, y, 106, 60)
    out += [T(x + 118, y + 9, clip[0], 16, "text", 1, w - 118 - (50 if icon else 4)), T(x + 118, y + 32, sub, 14, "muted", 0, w - 118 - (50 if icon else 4))]
    return out + (iconbtn(x + w - 48, y + 6, icon, 48) if icon else [])


def _auth_footer() -> list[Node]:
    theme_label, theme_icon = ("Tema escuro", "moon") if is_light() else ("Tema claro", "sun")
    return [
        *B(16, H - 112, "Português", "languages", "quiet", 48, 14, 140),
        *B(W - 156, H - 112, theme_label, theme_icon, "quiet", 48, 14, 140),
        M(16, H - 44, "DoClip 0.19.0", 13, "muted", 0, W - 32, "center"),
        R(W / 2 - 60, H - 9, 120, 4, "muted", 2),
    ]


def login() -> list[Node]:
    """Centred form alone on the background: no film stills, no card, no subtitle."""
    out = [R(0, 0, W, H, "bg", 0), M(20, 20, "10:00", 14, "text", 1)]
    y = 148
    out += [R((W - 44) / 2, y, 44, 44, None, 0, img="logo.png"),
            T(16, y + 58, "Entre na sua biblioteca", 24, "text", 2, W - 32, "center")]
    fy = y + 108
    out += field(16, fy, W - 32, "Usuário", "demo", "user", 52, 16)
    out += field(16, fy + 94, W - 32, "Senha", "••••••••••••", "lock", 52, 16)
    out += iconbtn(W - 66, fy + 123, "eye", 48)
    out += check(16, fy + 194, True) + [M(52, fy + 206, "Lembrar meu usuário", 16, "text")]
    out += B(16, fy + 246, "Entrar", None, "primary", 56, 17, W - 32)
    out += [M(16, fy + 332, "Criar conta", 16, "acc", 1), M(16, fy + 332, "Esqueci a senha", 16, "acc", 1, W - 32, "right")]
    return out + _auth_footer()


def create_account() -> list[Node]:
    """First run: Create your account, centred, no subtitle, no sign-in or recovery links."""
    out = [R(0, 0, W, H, "bg", 0), M(20, 20, "10:00", 14, "text", 1)]
    y = 112
    out += [R((W - 44) / 2, y, 44, 44, None, 0, img="logo.png"),
            T(16, y + 58, "Crie sua conta", 24, "text", 2, W - 32, "center")]
    fy = y + 108
    out += field(16, fy, W - 32, "Usuário", "demo", "user", 52, 16, hint="De 3 a 16 letras minúsculas")
    out += field(16, fy + 114, W - 32, "Senha", "••••••••••••", "lock", 52, 16) + iconbtn(W - 66, fy + 143, "eye", 48)
    ry = fy + 210
    for rule in ["Pelo menos 8 caracteres", "Uma letra maiúscula", "Uma letra minúscula", "Um número", "Um caractere especial"]:
        out += [I(16, ry + 2, "circle-check", 16, "ok"), M(40, ry + 10, rule, 14, "ok")]
        ry += 24
    out += B(16, ry + 14, "Criar conta", None, "primary", 56, 17, W - 32)
    return out + _auth_footer()


def _mini_video_window() -> list[Node]:
    """Floating native video window (`MiniVideoWindow.java`) above the bottom nav."""
    mw, mh = 200, 112
    mx, my = W - 12 - mw, H - 88 - 12 - mh
    out = [
        R(mx, my, mw, mh, "#000000", 8, ON_VIDEO, 2, name="mini-video"),
        R(mx + 2, my + 2, mw - 4, mh - 4, "#000000", 6, img="neon_big.jpg"),
        # Expand (top-left), Close (top-right), Pause (center) in dark circles.
        R(mx + 6, my + 6, 36, 36, "#00000096", 18),
        I(mx + 15, my + 15, "maximize", 18, "#ffffff"),
        R(mx + mw - 42, my + 6, 36, 36, "#00000096", 18),
        I(mx + mw - 33, my + 15, "x", 18, "#ffffff"),
        R(mx + (mw - 36) / 2, my + (mh - 36) / 2, 36, 36, "#00000096", 18),
        I(mx + (mw - 18) / 2, my + (mh - 18) / 2, "pause", 18, "#ffffff", solid=True),
    ]
    return out


def library() -> list[Node]:
    out = base("Biblioteca", "Biblioteca", "16 clipes · 747 MB", "settings", "ellipsis")
    out += field(16, 104, W - 32 - 56, None, "Buscar por nome", "search", 48, 16, placeholder=True) + iconbtn(W - 64, 104, "plus", 48, "onacc", "acc")
    x = 16
    for name, _count, _size in [("Todas", 0, "")] + LISTS[:3]:
        on = name == "Todas"
        out += [R(x, 166, 88, 88, "soft" if on else "raised", 6, "acc" if on else None, 2, img=None if on else f"cover_{name}.jpg")]
        if on:
            out.append(I(x + 30, 196, "layout-grid", 28, "acc"))
        out.append(M(x, 268, name, 14, "text" if on else "muted", 1 if on else 0, 88, "center"))
        x += 97
    out += chips(16, 288, ["Tudo", "Vídeos", "Áudios"], 0, 40, 14)
    out += [M(16, 308, "Categoria", 14, "muted", 1, W - 60, "right"), I(W - 38, 299, "chevron-down", 18, "muted")]
    y = 344
    for i, clip in enumerate(CLIPS[:6]):
        out += row(16, y, W - 24, clip, f"{clip[1]} · {clip[5]}", on=i == 0)
        y += 72
    return out + _mini_video_window()


def actions() -> list[Node]:
    out = library()
    top = 318
    out += [R(0, 0, W, H, "scrim", 0), {**R(0, top, W, H - top, "card", 0), "props": {"fills": [C["card"]], "cornerRadius": [16, 16, 0, 0]}}, R(W / 2 - 20, top + 10, 40, 4, "dim", 2)]
    out += row(16, top + 30, W - 32, CLIPS[1], "cinematic · 12,2 MB · 1080p", None) + [hr(16, top + 108, W - 32)]
    y = top + 116
    items = [("Assistir", "play"), ("Editar", "scissors"), ("Dividir em 60 segundos", "timer"), ("Renomear ou mover", "pencil"), ("Mudar categoria", "tag"),
             ("Copiar link de origem", "copy"), ("Apagar", "trash-2")]
    for label, icon in items:
        bad = icon == "trash-2"
        if bad:
            out.append(hr(16, y + 4, W - 32))
            y += 8
        out += [I(24, y + 13, icon, 24, "danger" if bad else "muted"), M(66, y + 25, label, 16, "danger" if bad else "text", 1 if bad else 0)]
        if label == "Mudar categoria":
            out += [R(W - 116, y + 20, 10, 10, "#2dd4a7", 5), M(16, y + 25, "Cinematic", 14, "muted", 0, W - 32, "right")]
        y += 52
    return out + [R(W / 2 - 60, H - 9, 120, 4, "muted", 2)]


def download() -> list[Node]:
    """One Download tab (`download.slint`): URL, recognised site, form card, format chips, CTA and recents."""
    out = base("Baixar", "Baixar", "31+ sites e qualquer página de vídeo")
    out += field(16, 104, W - 32, None, "youtube.com/watch?v=demo-video", "link", 52, 15, focus=True)
    out += [I(16, 168, "circle-check", 18, "ok"), M(42, 177, "YouTube", 14, "ok", 1)]
    out += [panel(16, 198, W - 32, 206)]
    out += field(32, 214, W - 64, "Nome", "astronaut_bloom", h=46, size=15, hint="Letras minúsculas, números e _")
    half = (W - 64 - 12) / 2
    out += field(32, 314, half, "Playlist", "cinematic", h=46, size=15, select=True)
    out += field(32 + half + 12, 314, half, "Categoria", "Cinematic", h=46, size=15, select=True)
    chip_w = (W - 40) / 2
    out += [
        R(16, 418, chip_w, 44, "soft", 22, "acc", name="chip"),
        M(16, 440, "Vídeo MP4", 15, "acc", 1, chip_w, "center"),
        R(24 + chip_w, 418, chip_w, 44, None, 22, "line", name="chip"),
        M(24 + chip_w, 440, "Áudio MP3", 15, "muted", 0, chip_w, "center"),
    ]
    out += B(16, 476, "Baixar vídeo", "download", "primary", 56, 17, W - 32)
    out += [T(16, 544, "Pode trocar de tela. O download continua aqui.", 14, "muted", 0, W - 32)]
    out += [M(16, 588, "Baixados recentemente", 18, "text", 1)]
    y = 612
    for clip in [c for c in CLIPS if c[7] == "YouTube"][:3]:
        out += row(16, y, W - 24, clip, f"{clip[1]} · {clip[5]}", "play")
        y += 72
    return out


def progress() -> list[Node]:
    """Download in progress and failed notice (`download.slint`)."""
    out = base("Baixar", "Baixar", "31+ sites e qualquer página de vídeo")
    out += field(16, 104, W - 32, None, "Cole outro link depois deste", "link", 52, 15, placeholder=True)
    out += [
        panel(16, 170, W - 32, 134),
        T(32, 184, "astronaut_bloom", 16, "text", 1, W - 64),
        M(32, 218, "Baixando o vídeo", 14, "muted"),
        M(32, 218, "62%", 16, "acc", 1, W - 64, "right"),
        R(32, 238, W - 64, 8, "bg", 4),
        R(32, 238, (W - 64) * 0.62, 8, "acc", 4),
        T(32, 260, "Mantenha o DoClip aberto até terminar", 13, "muted", 0, W - 64),
    ]
    out += [panel(16, 320, W - 32, 128), I(32, 338, "triangle-alert", 22, "warn"), T(64, 336, "O link do X não abriu", 16, "text", 1),
            T(64, 359, "O post é privado ou foi apagado.", 14, "muted"), *B(64, 386, "Tentar de novo", None, "secondary", 46, 15)]
    out += [T(16, 464, "Pode trocar de tela. O download continua aqui.", 14, "muted", 0, W - 32)]
    out += [M(16, 512, "Baixados recentemente", 18, "text", 1)]
    y = 536
    for clip in [c for c in CLIPS if c[7] == "YouTube"][:4]:
        out += row(16, y, W - 24, clip, f"{clip[1]} · {clip[5]}", "play")
        y += 72
    return out


def edit() -> list[Node]:
    """Edit without framing buttons (`edit.slint`): poster stage with play/fullscreen, handles, times, name, playlist."""
    out = base("Editar", "Editar", "snow_fox_leap · 02:30", None)
    bw = button(0, 0, "Trocar", None, h=48, size=15)[1]
    out += B(W - 16 - bw, 44, "Trocar", None, h=48, size=15)
    # 16:9 stage with 16dp side margin, play circle in center, fullscreen bottom-right.
    sx, sy, sw, sh = 16, 108, W - 32, round((W - 32) * 9 / 16)
    out += [
        R(sx, sy, sw, sh, "#000000", 6, img="fox.jpg", name="edit-stage"),
        R(sx + (sw - 56) / 2, sy + (sh - 56) / 2, 56, 56, "#000000aa", 28),
        I(sx + (sw - 22) / 2 + 2, sy + (sh - 22) / 2, "play", 22, "#ffffff", solid=True),
        I(sx + sw - 36, sy + sh - 36, "maximize", 22, "#ffffff"),
    ]
    out += [M(16, sy + sh + 26, "Arraste as alças", 16, "text", 1), M(16, sy + sh + 26, "24 segundos", 16, "acc", 1, W - 32, "right")]
    x, w, y, h = 24, W - 48, sy + sh + 48, 64
    for i in range(7):
        out.append(R(x + i * w / 7, y, w / 7 - 2, h, "raised", 3, img="fox.jpg"))
    a, b = x + w * 0.24, x + w * 0.58
    out += [R(x, y, a - x, h, "#000000b3", 3), R(b, y, x + w - b, h, "#000000b3", 3), R(a, y - 3, b - a, h + 6, None, 6, "acc", 3), R(a - 11, y - 3, 18, h + 6, "acc", 5),
            R(b - 7, y - 3, 18, h + 6, "acc", 5), R(a - 3, y + 20, 2, 24, "onacc", 1), R(b + 1, y + 20, 2, 24, "onacc", 1)]
    fy = y + h + 18
    half = (W - 44) / 2
    out += field(16, fy, half, "Início", "00:36", h=48, size=16) + field(28 + half, fy, half, "Fim", "01:00", h=48, size=16)
    out += field(16, fy + 86, W - 32, "Nome", "snow_fox_jump", h=48, size=16)
    out += field(16, fy + 172, W - 32, "Playlist", "travel", h=48, size=16, select=True)
    return out + B(16, fy + 262, "Salvar clipe de 24 s", "check", "primary", 56, 17, W - 32)


def split() -> list[Node]:
    """60 seconds (`split.slint`): vertical list of checked part rows and pinned footer."""
    out = base("60 s", "60 segundos", "neon_night_walk · 14:48", None)
    bw = button(0, 0, "Trocar", None, h=48, size=15)[1]
    out += B(W - 16 - bw, 44, "Trocar", None, h=48, size=15)
    out += [M(16, 128, "14 de 15 marcadas", 16, "text", 1), *iconbtn(W - 154, 104, "play", 48, "muted"),
            M(16, 128, "Desmarcar", 15, "acc", 1, W - 32, "right")]
    y = 156
    for i in range(8):
        on = i != 3
        if on:
            out.append(R(16, y, W - 32, 56, "soft", 6))
        out += check(28, y + 16, on, 24)
        out += [M(64, y + 28, f"Parte {i + 1}", 16, "text" if on else "muted", 1),
                M(16, y + 28, f"{i:02d}:00 – {i + 1:02d}:00", 14, "muted", 0, W - 44, "right")]
        y += 62
    out += [R(0, 672, W, 155, "bg", 0), hr(0, 672, W)]
    half = (W - 44) / 2
    out += field(16, 682, half, "Nome base", "neon_night_walk_parte", h=44, size=15) + field(28 + half, 682, half, "Playlist", "fashion", h=44, size=15, select=True)
    return out + B(16, 760, "Criar 14 clipes", "timer", "primary", 56, 17, W - 32)


def history() -> list[Node]:
    out = base("Histórico", "Histórico", None, "settings", "refresh-cw")
    out += chips(16, 104, ["Tudo", "Downloads", "Edições", "60 s"], 0, 40, 14)
    out += chips(16, 152, [".TXT", ".CSV", ".JSON", ".XLSX", ".PDF"], -1, 34, 12)
    out.append(M(16, 206, "Hoje", 16, "muted", 1))
    y = 228
    events = [(CLIPS[0], "Baixado às 08:20"), (CLIPS[1], "Corte de 45 s às 08:17"), (CLIPS[2], "Corte de 25 s às 08:16"), (CLIPS[3], "Áudio MP3 às 08:16")]
    for clip, note in events:
        out += row(16, y, W - 24, clip, note)
        y += 74
    out += [I(58, y + 8, "folder", 20, "dim"), M(134, y + 18, "6 playlists criadas", 14, "muted"), M(16, y + 60, "Ontem", 16, "muted", 1)]
    y += 82
    for clip, note in [(CLIPS[4], "Baixado às 21:09"), (CLIPS[8], "Baixado às 20:41")]:
        out += row(16, y, W - 24, clip, note)
        y += 74
    return out


def settings() -> list[Node]:
    out = base(None, "Configurações", None, None, back=True)
    rh = 56

    def item(y: float, title: str, desc: str | None, right: list[Node]) -> None:
        out.extend([T(32, y + (9 if desc else 18), title, 15, "text", 1, 224),
                    *([T(32, y + 31, desc, 13, "muted", 0, 236)] if desc else []), *right])

    def card(y: float, title: str, n: int) -> float:
        out.extend([M(16, y + 12, title, 14, "acc", 1), panel(16, y + 26, W - 32, n * rh)])
        out.extend(hr(32, y + 26 + rh * k, W - 64) for k in range(1, n))
        return y + 26

    def go(y: float, value: str = "") -> list[Node]:
        return [M(16, y + rh / 2, value, 14, "muted", 0, W - 72, "right"), I(W - 52, y + (rh - 20) / 2, "chevron-right", 20, "muted")]

    y = card(98, "Aparência", 3)
    item(y, "Tema claro", None, switch(W - 82, y + 14, False))
    dots = []
    for i, c in enumerate(["#1db954", "#3b82f6", "#ef4444", "#f97316", "#ffffff", "#9b72f7"]):
        dots.append(R(W - 32 - (6 - i) * 34, y + rh + 15, 26, 26, c, 13, "line"))
    item(y + rh, "Destaque", None, [*dots, I(W - 32 - 6 * 34 + 5, y + rh + 20, "check", 16, "#04130a", 2.4)])
    item(y + rh * 2, "Idioma", None, go(y + rh * 2, "Português"))

    y = card(y + rh * 3 + 12, "Conta e segurança", 6)
    out_w = button(0, 0, "Sair", "log-out", h=38, size=14)[1]
    item(y, "demo", "DoClip 0.19.0", B(W - 32 - out_w, y + 9, "Sair", "log-out", h=38, size=14))
    item(y + rh, "Trocar senha", None, go(y + rh))
    item(y + rh * 2, "Códigos de recuperação", "5 disponíveis", go(y + rh * 2))
    item(y + rh * 3, "Verificação em duas etapas", "Pede um código ao entrar", switch(W - 82, y + rh * 3 + 14, False))
    item(y + rh * 4, "Sair sozinho", None, go(y + rh * 4, "Nunca"))
    item(y + rh * 5, "Permitir apagar clipes", "Só até fechar o app", switch(W - 82, y + rh * 5 + 14, False))

    y = card(y + rh * 6 + 12, "Programa", 2)
    item(y, "Atualizar baixador", "Resolve links que pararam de abrir", go(y))
    item(y + rh, "Atualizações automáticas", "Verifica novas versões ao abrir", switch(W - 82, y + rh + 14, True))
    return out + [M(16, H - 30, "DoClip 0.19.0", 13, "dim", 0, W - 32, "center")]


def watch() -> list[Node]:
    """Full native player (`PlayerDialog.java`): always dark, header, full-height video stage, title, seek + controls."""
    bg, fg, muted, acc = DARK["bg"], DARK["text"], DARK["muted"], ON_VIDEO
    out = [
        R(0, 0, W, H, bg, 0),
        M(20, 20, "10:00", 14, fg, 1),
        *iconbtn(4, 40, "arrow-left", 48, fg),
        M(60, 64, "Tocando agora", 20, fg, 2, W - 76),
    ]
    # Full-height black video stage filling the middle of the screen, with 16:9 video centred inside.
    stage_y, stage_h = 96, 624
    vid_h = round(W * 9 / 16)
    vid_y = stage_y + (stage_h - vid_h) / 2
    out += [
        R(0, stage_y, W, stage_h, "#000000", 0),
        R(0, vid_y, W, vid_h, "#000000", 0, img="neon_big.jpg", name="player-stage"),
    ]
    # Title below stage.
    out.append(T(16, stage_y + stage_h + 14, "neon_night_walk", 18, fg, 2, W - 32))
    # Timeline row (SeekBar + clock).
    tcy = stage_y + stage_h + 64
    clock_str = "04:12 / 14:48"
    clock_w = tw(clock_str, 12)
    bar_x, bar_w = 20, W - 40 - clock_w - 14
    out += [
        R(bar_x, tcy - 2, bar_w, 4, "#ffffff4d", 2),
        R(bar_x, tcy - 2, bar_w * 0.284, 4, acc, 2),
        R(bar_x + bar_w * 0.284 - 7, tcy - 7, 14, 14, acc, 7),
        M(W - 16 - clock_w, tcy, clock_str, 12, muted),
    ]
    # Controls row: pause, volume icon, volume seekbar, volume value, speed button, fullscreen.
    bcy = tcy + 46
    out += [
        I(20, bcy - 11, "pause", 22, fg, solid=True),
        I(64, bcy - 11, "volume-2", 22, fg),
        R(102, bcy - 2, 134, 4, "#ffffff4d", 2),
        R(102, bcy - 2, 134 * 0.8, 4, acc, 2),
        R(102 + 134 * 0.8 - 6, bcy - 6, 12, 12, acc, 6),
        M(248, bcy, "80", 12, muted),
        I(276, bcy - 11, "repeat", 22, fg),
        M(286, bcy, "1x", 14, fg, 2, 56, "center"),
        I(W - 42, bcy - 11, "maximize", 22, fg),
        R(W / 2 - 60, H - 9, 120, 4, muted, 2),
    ]
    return out


def convert_mobile() -> list[Node]:
    """Mobile Convert screen: video, audio, GIF, compress."""
    out = base("Editar", "Converter", "Vídeo, áudio, GIF ou comprimir", "settings", back=True)
    out += chips(16, 104, ["Vídeo", "Áudio", "GIF", "Comprimir"], 0, 40, 14)
    out += [panel(16, 158, W - 32, 82), *thumb(28, 170, 96, 56, "neon.jpg", "14:48"),
            T(136, 174, "neon_night_walk.mp4", 15, "text", 1, W - 168),
            T(136, 198, "MP4 · 872p · 179,9 MB", 13, "muted", 0, W - 168)]
    half = (W - 44) / 2
    out += field(16, 256, half, "Formato", "MP4", h=46, size=15, select=True)
    out += field(28 + half, 256, half, "Codec", "H.264", h=46, size=15, select=True)
    out += field(16, 344, half, "Qualidade", "CRF 23", h=46, size=15, select=True)
    out += field(28 + half, 344, half, "Áudio", "AAC 192k", h=46, size=15, select=True)
    out += [M(16, 456, "Normalizar áudio (-16 LUFS)", 15, "text", 1), *switch(W - 68, 442, True)]
    out += B(16, 496, "Converter agora", "repeat", "primary", 54, 16, W - 32)
    return out


def transcribe_mobile() -> list[Node]:
    """Mobile Transcribe screen: offline whisper.cpp."""
    out = base("Editar", "Transcrever", "whisper.cpp offline", "settings", back=True)
    out += [panel(16, 104, W - 32, 76), *audio(28, 114, 78, 54),
            T(118, 120, "alpine_ambience.mp3", 15, "text", 1, W - 150),
            T(118, 144, "MP3 · 02:30 · Small instalado", 13, "muted", 0, W - 150)]
    half = (W - 44) / 2
    out += field(16, 196, half, "Modelo", "Small (466 MB)", h=46, size=14, select=True)
    out += field(28 + half, 196, half, "Idioma", "Auto", h=46, size=14, select=True)
    out += B(16, 286, "Transcrever", "captions", "primary", 52, 16, W - 32)
    out += [panel(16, 354, W - 32, 236), M(32, 380, "Resultado (SRT)", 15, "text", 1)]
    sy = 404
    for ts, line in [("00:00:00", "Todos os arquivos ficam no dispositivo."),
                     ("00:00:06", "Exporte em TXT, SRT ou WebVTT."),
                     ("00:00:12", "Anexe a legenda direto no clipe.")]:
        out += [T(32, sy, ts, 12, "acc", 1), T(104, sy, line, 13, "muted", 0, W - 136)]
        sy += 48
    out += chips(16, 608, ["Exportar TXT", "SRT", "VTT"], 1, 40, 14)
    return out


def licenses_mobile() -> list[Node]:
    out = base(None, "Licenças", "Open source & créditos", None, back=True)
    y = 104
    for name, spdx, desc in [
        ("DoClip", "MIT", "Desktop, Web e Android open source."),
        ("FFmpeg", "GPL-2.0+", "Conversão, corte, GIF e normalização LUFS."),
        ("yt-dlp", "Unlicense", "Download de 31+ sites e páginas públicas."),
        ("whisper.cpp", "MIT", "Transcrição offline de fala para texto."),
        ("Slint & GPUI", "GPL-3.0 / Apache", "Interfaces nativas mobile e desktop."),
    ]:
        out += [panel(16, y, W - 32, 86), T(32, y + 14, name, 16, "text", 1, 200),
                M(32, y + 24, spdx, 13, "acc", 1, W - 64, "right"),
                T(32, y + 46, desc, 13, "muted", 0, W - 64)]
        y += 98
    return out


def report_bug_mobile() -> list[Node]:
    out = base(None, "Reportar Bug", "Logs sanitizados & GitHub", None, back=True)
    out += [panel(16, 104, W - 32, 86), T(32, 122, "Envio automático de erros", 15, "text", 1, 220),
            T(32, 146, "Sem caminhos pessoais ou segredos", 13, "muted", 0, 230), *switch(W - 82, 130, True)]
    out += B(16, 204, "Abrir GitHub Issues", "external-link", "primary", 52, 16, W - 32)
    out += B(16, 268, "Copiar todos os logs de erro", "copy", "secondary", 48, 15, W - 32)
    out += [panel(16, 332, W - 32, 260), M(32, 358, "Logs recentes (2)", 15, "text", 1)]
    ly = 384
    for area, detail in [("yt-dlp · há 12 min", "HTTP 403 em <redacted-url>"), ("ffmpeg · há 2 h", "Falha ao abrir stream de vídeo")]:
        out += [R(30, ly, W - 60, 74, "bg", 6, "line"), T(42, ly + 12, area, 14, "text", 1, W - 96),
                T(42, ly + 38, detail, 13, "muted", 0, W - 96)]
        ly += 86
    out += [M(16, 622, "Ecossistema", 14, "dim", 1),
            *B(16, 642, "Toolsusy", "external-link", "secondary", 46, 14, (W - 44) / 2),
            *B(28 + (W - 44) / 2, 642, "Stuarty", "external-link", "secondary", 46, 14, (W - 44) / 2)]
    return out


SCREENS = [
    ("android-01-entrar", login),
    ("android-01-criar-conta", create_account),
    ("android-02-biblioteca", library),
    ("android-03-acoes-do-clipe", actions),
    ("android-04-assistir", watch),
    ("android-05-baixar", download),
    ("android-06-baixando-e-erro", progress),
    ("android-07-editar", edit),
    ("android-08-60-segundos", split),
    ("android-08b-converter", convert_mobile),
    ("android-08c-transcrever", transcribe_mobile),
    ("android-09-historico", history),
    ("android-10-configuracoes", settings),
    ("android-11-licencas", licenses_mobile),
    ("android-12-reportar-bug", report_bug_mobile),
]
__all__ = ["CATS", "H", "SCREENS", "W", "tw"]
