"""Android screens of the UI v2 round, at 412x915 dp. Text from 12 to 24 sp, touch targets of at least 48 dp."""

from desktop import CATS, CLIPS, LISTS
from ds import B, C, I, M, R, T, Node, audio, button, check, chips, field, handle, hr, iconbtn, panel, player, segmented, switch, tag, thumb, tw

W, H = 412, 915
TABS = [("Biblioteca", "library"), ("Baixar", "download"), ("Editar", "scissors"), ("60 s", "timer"), ("Histórico", "history")]
SEEN = [c for c in CLIPS if c[6]]


def base(active: str | None, title: str, sub: str | None = None, action: str | None = "settings", back: bool = False) -> list[Node]:
    out = [R(0, 0, W, H, "bg", 0), M(20, 20, "10:00", 14, "text", 1), I(W - 42, 11, "hard-drive", 0.1, "bg")]
    x = 16
    if back:
        out += iconbtn(4, 40, "arrow-left", 48, "text")
        x = 56
    out.append(T(x, 44 if sub else 50, title, 24, "text", 2, W - x - 70))
    if sub:
        out.append(T(x, 75, sub, 14, "muted", 0, W - x - 70))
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


def login() -> list[Node]:
    out = [R(0, 0, W, H, "bg", 0), M(20, 20, "10:00", 14, "text", 1)]
    for i, img in enumerate(["bunny", "llama", "spring", "sintel", "wing_ship", "coffee_bar"]):
        out.append(R(16 + (i % 3) * 128, 52 + (i // 3) * 78, 124, 70, "raised", 6, img=f"{img}.jpg"))
    y = 236
    out += [R(16, y, 44, 44, None, 0, img="logo.png"), T(16, y + 56, "Entre na sua biblioteca", 24, "text", 2), T(16, y + 90, "Seus vídeos ficam só neste celular.", 16, "muted")]
    out += field(16, y + 132, W - 32, "Usuário", "demo", "user", 52, 16) + field(16, y + 226, W - 32, "Senha", "••••••••••••", "lock", 52, 16)
    out += iconbtn(W - 66, y + 255, "eye", 48)
    out += check(16, y + 326, True) + [M(52, y + 338, "Lembrar meu usuário", 16, "text")]
    out += B(16, y + 378, "Entrar", None, "primary", 56, 17, W - 32)
    return out + [M(16, y + 470, "Criar conta", 16, "acc", 1), M(16, y + 470, "Esqueci a senha", 16, "acc", 1, W - 32, "right"),
                  *B(16, H - 96, "Português", "languages", "quiet", 48, 14, 140), *B(W - 156, H - 96, "Tema claro", "sun", "quiet", 48, 14, 140),
                  R(W / 2 - 60, H - 9, 120, 4, "muted", 2)]


def library() -> list[Node]:
    out = base("Biblioteca", "Biblioteca", "16 clipes · 747 MB")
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
    out += [M(16, 308, "Mais recentes", 14, "muted", 1, W - 60, "right"), I(W - 38, 299, "chevron-down", 18, "muted")]
    y = 344
    for i, clip in enumerate(CLIPS[:6]):
        out += row(16, y, W - 24, clip, f"{clip[1]} · {clip[5]}", on=i == 0)
        y += 72
    py = H - 88 - 64
    out += [R(8, py, W - 16, 58, "raised", 8, "line"), R(8, py + 55, (W - 16) * 0.28, 3, "acc", 1.5), *thumb(16, py + 8, 74, 42, "sintel.jpg"),
            M(102, py + 28, "sintel_open_movie", 15, "text", 1, 170), *iconbtn(W - 112, py + 5, "pause", 48, "text"), *iconbtn(W - 64, py + 5, "x", 48)]
    return out


def actions() -> list[Node]:
    out = library()
    top = 318
    out += [R(0, 0, W, H, "scrim", 0), {**R(0, top, W, H - top, "card", 0), "props": {"fills": [C["card"]], "cornerRadius": [16, 16, 0, 0]}}, R(W / 2 - 20, top + 10, 40, 4, "dim", 2)]
    out += row(16, top + 30, W - 32, CLIPS[1], "animation · 12,2 MB · 1080p", None) + [hr(16, top + 108, W - 32)]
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
            out += [R(W - 116, y + 20, 10, 10, "#2dd4a7", 5), M(16, y + 25, "Animation", 14, "muted", 0, W - 32, "right")]
        y += 52
    return out + [R(W / 2 - 60, H - 9, 120, 4, "muted", 2)]


def download() -> list[Node]:
    out = base("Baixar", "Baixar", "YouTube, X, Reddit, Instagram e TikTok")
    out += field(16, 108, W - 32, None, "youtube.com/watch?v=aqz-KE-bpKQ", "link", 56, 16, focus=True)
    out += [panel(16, 176, W - 32, 452), *player(16, 176, W - 32, 214, "bunny_big.jpg", "00:00", "10:35", 0, 14, playing=False),
            T(32, 400, "Big Buck Bunny", 18, "text", 1, W - 160), T(32, 425, "Blender · 10:35 · 1080p", 14, "muted"), *tag(W - 128, 402, "YouTube", "ok", "circle-check", 13, 28)]
    y = 456
    out += field(32, y, W - 64, "Nome", "big_buck_bunny", h=48, size=16)
    half = (W - 64 - 12) / 2
    out += field(32, y + 82, half, "Playlist", "animation", h=48, size=15, select=True) + field(32 + half + 12, y + 82, half, "Categoria", "Animation", h=48, size=15, select=True)
    out += segmented(16, 642, ["Vídeo MP4", "Áudio MP3"], 0, 48, 15, W - 32)[0]
    out += B(16, 702, "Baixar vídeo", "download", "primary", 56, 17, W - 32)
    return out + [T(16, 770, "Pode trocar de tela. O download continua aqui.", 14, "muted", 0, W - 32)]


def progress() -> list[Node]:
    out = base("Baixar", "Baixar", "YouTube, X, Reddit, Instagram e TikTok")
    out += field(16, 108, W - 32, None, "Cole outro link depois deste", "link", 56, 16, placeholder=True)
    out += [panel(16, 180, W - 32, 176), *thumb(32, 196, 120, 68, "bunny.jpg", "10:35", size=12), T(166, 200, "big_buck_bunny", 16, "text", 1, W - 200),
            T(166, 224, "Baixando o vídeo", 14, "muted"), M(166, 254, "62%", 16, "acc", 1), R(32, 282, W - 64, 8, "bg", 4), R(32, 282, (W - 64) * 0.62, 8, "acc", 4),
            T(32, 304, "142 de 229 MB", 14, "muted"), M(32, 313, "Falta cerca de 1 min", 14, "muted", 0, W - 64, "right"),
            T(32, 328, "Mantenha o DoClip aberto até terminar", 13, "muted")]
    out += [panel(16, 372, W - 32, 128), I(32, 390, "triangle-alert", 22, "warn"), T(64, 388, "O link do X não abriu", 16, "text", 1),
            T(64, 411, "O post é privado ou foi apagado.", 14, "muted"), *B(64, 438, "Tentar de novo", None, "secondary", 48, 15)]
    out += [M(16, 532, "Baixados recentemente", 18, "text", 1)]
    y = 556
    for clip in [c for c in CLIPS if c[7] == "YouTube"][:3]:
        out += row(16, y, W - 24, clip, f"{clip[1]} · {clip[5]}", "play")
        y += 74
    return out


def edit() -> list[Node]:
    out = base("Editar", "Editar", "caminandes_llamigos · 02:30", None)
    bw = button(0, 0, "Trocar", None, h=48, size=15)[1]
    out += B(W - 16 - bw, 44, "Trocar", None, h=48, size=15)
    out += player(0, 108, W, 232, "llama_big.jpg", "00:41", "02:30", 0.27, 14, playing=False)
    out += [M(16, 370, "Arraste as alças", 16, "text", 1), M(16, 370, "24 segundos", 16, "acc", 1, W - 32, "right")]
    x, w, y, h = 24, W - 48, 394, 64
    for i in range(7):
        out.append(R(x + i * w / 7, y, w / 7 - 2, h, "raised", 3, img=["llama.jpg", "penguin.jpg"][i % 2]))
    a, b = x + w * 0.24, x + w * 0.58
    out += [R(x, y, a - x, h, "#000000b3", 3), R(b, y, x + w - b, h, "#000000b3", 3), R(a, y - 3, b - a, h + 6, None, 6, "acc", 3), R(a - 11, y - 3, 18, h + 6, "acc", 5),
            R(b - 7, y - 3, 18, h + 6, "acc", 5), R(a - 3, y + 20, 2, 24, "onacc", 1), R(b + 1, y + 20, 2, 24, "onacc", 1)]
    half = (W - 44) / 2
    out += field(16, 478, half, "Início", "00:36", h=48, size=16) + field(28 + half, 478, half, "Fim", "01:00", h=48, size=16)
    out += field(16, 564, W - 32, "Nome", "llama_chase_reel", h=48, size=16)
    out += field(16, 650, W - 32, "Playlist", "shorts", h=48, size=16, select=True)
    return out + B(16, 754, "Salvar clipe de 24 s", "check", "primary", 56, 17, W - 32)


def split() -> list[Node]:
    out = base("60 s", "60 segundos", "sintel_open_movie · 14:48", None)
    bw = button(0, 0, "Trocar", None, h=48, size=15)[1]
    out += B(W - 16 - bw, 44, "Trocar", None, h=48, size=15)
    out += [M(16, 128, "14 de 15 partes marcadas", 16, "text", 1), M(16, 128, "Desmarcar", 15, "acc", 1, W - 32, "right")]
    cw = (W - 44) / 2
    imgs = ["sintel", "penguin", "bunny", "squirrel", "bunny_sad", "spring", "agent", "wing_ship"]
    for i, img in enumerate(imgs):
        x, y = 16 + (i % 2) * (cw + 12), 154 + (i // 2) * 136
        on = i != 3
        out += thumb(x, y, cw, 102, f"{img}.jpg", "60 s", 6, 12)
        out.append(R(x, y, cw, 102, None, 6, "acc", 2) if on else R(x, y, cw, 102, "scrim", 6))
        out += check(x + 8, y + 8, on, 28) + [T(x + 2, y + 107, f"Parte {i + 1}", 14, "text" if on else "dim", 1), M(x, y + 116, f"{i:02d}:00", 13, "muted", 0, cw - 2, "right")]
    out += [R(0, 690, W, 137, "bg", 0), hr(0, 690, W)]
    half = (W - 44) / 2
    out += field(16, 700, half, None, "sintel_parte", h=48, size=15) + field(28 + half, 700, half, None, "shorts", h=48, size=15, select=True)
    return out + B(16, 760, "Criar 14 clipes", "timer", "primary", 56, 17, W - 32)


def history() -> list[Node]:
    out = base("Histórico", "Histórico", None, "search")
    out += chips(16, 104, ["Tudo", "Downloads", "Edições", "60 s"], 0, 40, 14)
    out.append(M(16, 172, "Hoje", 16, "muted", 1))
    y = 194
    events = [(CLIPS[0], "Baixado às 08:20"), (CLIPS[1], "Corte de 45 s às 08:17"), (CLIPS[2], "Corte de 25 s às 08:16"), (CLIPS[3], "Áudio MP3 às 08:16")]
    for clip, note in events:
        out += row(16, y, W - 24, clip, note)
        y += 74
    out += [I(58, y + 8, "folder", 20, "dim"), M(134, y + 18, "6 playlists criadas", 14, "muted"), M(16, y + 62, "Ontem", 16, "muted", 1)]
    y += 84
    for clip, note in [(CLIPS[4], "Baixado às 21:09"), (CLIPS[8], "Baixado às 20:41"), (CLIPS[6], "Baixado às 20:33")]:
        out += row(16, y, W - 24, clip, note)
        y += 74
    return out


def settings() -> list[Node]:
    out = base(None, "Configurações", None, None, back=True)

    def item(y: float, title: str, desc: str | None, right: list[Node]) -> None:
        out.extend([T(32, y + (12 if desc else 22), title, 16, "text", 1, 230), *([T(32, y + 35, desc, 14, "muted", 0, 240)] if desc else []), *right])

    def card(y: float, title: str, n: int) -> float:
        out.extend([M(16, y + 14, title, 14, "acc", 1), panel(16, y + 32, W - 32, n * 66)])
        out.extend(hr(32, y + 32 + 66 * k, W - 64) for k in range(1, n))
        return y + 32

    def go(y: float, value: str = "") -> list[Node]:
        return [M(16, y + 33, value, 14, "muted", 0, W - 72, "right"), I(W - 52, y + 23, "chevron-right", 20, "muted")]

    y = card(104, "Aparência", 3)
    item(y, "Tema claro", None, switch(W - 82, y + 19, False))
    dots = []
    for i, c in enumerate(["#1db954", "#3b82f6", "#ef4444", "#f97316", "#ffffff", "#9b72f7"]):
        dots.append(R(W - 32 - (6 - i) * 34, y + 66 + 20, 26, 26, c, 13, "line"))
    item(y + 66, "Destaque", None, [*dots, I(W - 32 - 6 * 34 + 5, y + 66 + 25, "check", 16, "#04130a", 2.4)])
    item(y + 132, "Idioma", None, go(y + 132, "Português"))
    y = card(y + 212, "Conta e segurança", 5)
    item(y, "Trocar senha", None, go(y))
    item(y + 66, "Verificação em duas etapas", "Pede um código ao entrar", switch(W - 82, y + 85, False))
    item(y + 132, "Códigos de recuperação", "5 disponíveis", go(y + 132))
    item(y + 198, "Sair sozinho", None, go(y + 198, "Nunca"))
    item(y + 264, "Permitir apagar clipes", "Só até fechar o app", switch(W - 82, y + 283, False))
    y = card(y + 344, "Programa", 1)
    item(y, "Atualizar baixador", "Resolve links que pararam de abrir", go(y))
    return out + [M(16, H - 28, "DoClip 0.17.0", 13, "dim", 0, W - 32, "center")]


def watch() -> list[Node]:
    out = base(None, "Tocando agora", None, "ellipsis", back=True)
    out += player(0, 108, W, 232, "sintel_big.jpg", "04:12", "14:48", 0.284, 15)
    out += [T(16, 360, "sintel_open_movie", 20, "text", 2, W - 32), T(16, 388, "872p · 179,9 MB · baixado hoje às 08:20", 14, "muted", 0, W - 32)]
    half = (W - 44) / 2
    out += B(16, 424, "Editar", "scissors", h=52, size=16, w=half) + B(28 + half, 424, "60 segundos", "timer", h=52, size=16, w=half)
    out += [M(16, 508, "Velocidade", 14, "muted", 1), *segmented(16, 528, ["0,5x", "1x", "1,25x", "1,5x", "2x"], 1, 48, 15, W - 32)[0]]
    out += [M(16, 612, "A seguir em Todas", 18, "text", 1)]
    y = 636
    for clip in SEEN[1:4]:
        out += row(16, y, W - 24, clip, f"{clip[1]} · {clip[5]}", None)
        y += 76
    return out


SCREENS = [("android-01-entrar", login), ("android-02-biblioteca", library), ("android-03-acoes-do-clipe", actions), ("android-04-assistir", watch),
           ("android-05-baixar", download), ("android-06-baixando-e-erro", progress), ("android-07-editar", edit), ("android-08-60-segundos", split),
           ("android-09-historico", history), ("android-10-configuracoes", settings)]
__all__ = ["CATS", "H", "SCREENS", "W", "tw"]
