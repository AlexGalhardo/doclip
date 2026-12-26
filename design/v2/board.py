"""One frame with the whole design system v2."""

import ds
from ds import B, C, I, M, R, T, Node, check, chips, field, handle, hr, iconbtn, panel, segmented, switch, tag, thumb

W, H = 2560, 1720


def swatches(x: float, y: float, title: str, colors: dict[str, str]) -> list[Node]:
    names = [("bg", "Fundo"), ("side", "Barra lateral"), ("card", "Painel"), ("raised", "Botão e linha ativa"), ("line", "Divisória"), ("field", "Borda de campo"),
             ("text", "Texto"), ("muted", "Texto de apoio"), ("dim", "Dica"), ("acc", "Destaque"), ("soft", "Seleção"), ("danger", "Erro e apagar"), ("warn", "Aviso"),
             ("ok", "Concluído"), ("info", "Informação")]
    out = [M(x, y, title, 18, "text", 1)]
    for i, (key, label) in enumerate(names):
        cx, cy = x + (i % 5) * 156, y + 26 + (i // 5) * 122
        out += [R(cx, cy, 144, 62, colors[key], 6, "field"), T(cx, cy + 68, label, 13, "text", 1, 150), T(cx, cy + 87, colors[key], 13, "muted")]
    return out


def build() -> list[Node]:
    x, y = 48, 40
    out = [R(0, 0, W, H, "bg", 0), R(x, y, 52, 52, None, 0, img="logo.png"), T(x + 70, y - 2, "DoClip, design system v2", 32, "text", 2),
           T(x + 70, y + 40, "O vídeo traz a cor. A interface fica neutra, e o destaque marca só ação, seleção e reprodução.", 17, "muted")]
    a, b, c, w = 48, 874, 1700, 812
    # colours
    y = 136
    out += [panel(a, y, w, 856), M(a + 24, y + 32, "Cores", 22, "text", 2)]
    out += swatches(a + 24, y + 72, "Tema escuro", ds.DARK) + swatches(a + 24, y + 464, "Tema claro", ds.LIGHT)
    # type
    out += [panel(b, y, w, 420), M(b + 24, y + 32, "Texto: Inter, nada menor que 12 px", 22, "text", 2)]
    for i, (name, size, weight, use) in enumerate([("Título da tela", 28, 2, "28"), ("Título de seção", 21, 2, "21"), ("Nome do clipe, botão", 17, 1, "17"), ("Texto e campos", 17, 0, "17"),
                                                   ("Apoio: playlist, tamanho, data", 15, 0, "15"), ("Rótulo de campo e tempo", 14, 1, "14")]):
        cy = y + 88 + i * 55
        out += [M(b + 24, cy, name, size, "text" if i != 4 else "muted", weight), M(b + 24, cy, f"{use} px", 14, "muted", 0, w - 48, "right"), hr(b + 24, cy + 28, w - 48)]
    # components
    out += [panel(b, y + 436, w, 420), M(b + 24, y + 468, "Componentes", 22, "text", 2)]
    cy = y + 502
    bx = b + 24
    for label, icon, kind in [("Baixar", "download", "primary"), ("Editar", "scissors", "secondary"), ("Cancelar", None, "quiet"), ("Apagar", "trash-2", "danger"), ("Aguarde", None, "disabled")]:
        nodes, bw = ds.button(bx, cy, label, icon, kind)
        out += nodes
        bx += bw + 12
    out += field(b + 24, cy + 62, 350, "Nome", "big_buck_bunny", focus=True, hint="Letras minúsculas, números e _")
    out += field(b + 398, cy + 62, 358, "Playlist", "animation", select=True)
    out += segmented(b + 24, cy + 186, ["Tudo", "Vídeos", "Áudios"], 0)[0] + chips(b + 300, cy + 190, ["Tudo", "Downloads", "Edições"], 0)
    out += switch(b + 610, cy + 194, True) + switch(b + 676, cy + 194, False)
    out += [R(b + 24, cy + 250, 520, 74, "soft", 6), handle(b + 24, cy + 268, 38), *thumb(b + 40, cy + 259, 100, 56, "sintel.jpg", "14:48"),
            T(b + 156, cy + 264, "Alça: a marca da seleção", 17, "text", 1), T(b + 156, cy + 289, "A mesma peça que corta o vídeo na linha do tempo", 14, "muted", 0, 380)]
    out += check(b + 570, cy + 274, True) + check(b + 610, cy + 274, False) + iconbtn(b + 650, cy + 264, "ellipsis", 44, "text", "raised")
    # states
    out += [panel(c, y, w, 420), M(c + 24, y + 32, "Estados: cada um com cor, ícone e saída", 22, "text", 2)]
    states = [("ok", "circle-check", "Clipe salvo em shorts", "Ver"), ("info", "download", "Baixando 62%, falta cerca de 1 min", "Cancelar"),
              ("warn", "triangle-alert", "Este nome já existe. Vamos salvar como big_buck_bunny_2", "Trocar"), ("danger", "triangle-alert", "O post é privado ou foi apagado", "Tentar de novo")]
    for i, (tone, icon, label, act) in enumerate(states):
        sy = y + 66 + i * 84
        out += [R(c + 24, sy, w - 48, 70, f"{tone}soft", 6), R(c + 24, sy, 5, 70, tone, 2.5), I(c + 48, sy + 23, icon, 24, tone), M(c + 88, sy + 35, label, 17, "text", 0, 480),
                M(c + 24, sy + 35, act, 16, tone, 1, w - 72, "right")]
    # icons
    out += [panel(c, y + 436, w, 420), M(c + 24, y + 468, "Ícones: um conjunto só, iguais nas três versões", 22, "text", 2)]
    icons = [("library", "Biblioteca"), ("download", "Baixar"), ("scissors", "Editar"), ("timer", "60 segundos"), ("history", "Histórico"), ("bot", "Assistentes"), ("settings", "Ajustes"),
             ("upload", "Enviar"), ("folder", "Pasta"), ("tag", "Categoria"), ("music", "MP3"), ("copy", "Copiar"), ("volume-2", "Som"), ("maximize", "Tela cheia"), ("trash-2", "Apagar")]
    for i, (name, label) in enumerate(icons):
        ix, iy = c + 24 + (i % 5) * 148, y + 510 + (i // 5) * 112
        out += [I(ix + 52, iy, name, 32, "text"), M(ix, iy + 58, label, 14, "muted", 0, 136, "center")]
    # words
    y2 = 1008
    out += [panel(a, y2, 1222, 664), M(a + 24, y2 + 32, "Palavras: o que a pessoa faz, não como o programa funciona", 22, "text", 2), M(a + 24, y2 + 74, "Hoje", 15, "muted", 1), M(a + 610, y2 + 74, "Proposta", 15, "muted", 1)]
    words = [("Search by asset name / description…", "Buscar por nome"), ("INSPECTOR & ACTIONS", "O nome do clipe e as ações"), ("Save to Vault + Download (.mp4)", "Um botão só: Baixar vídeo"),
             ("Manage snake_case folders inside exports/", "Editar playlist"), ("PREVIEW · ALWAYS ON", "Sem texto: o vídeo já está ali"), ("DoClip MCP Server (JSON-RPC 2.0)", "Assistentes"),
             ("HTTP Server: STOPPED (stdio --mcp always ready)", "Funciona mesmo com o DoClip fechado"), ("Pastas Padrão e SQLite Compartilhado", "Pasta dos clipes"),
             ("5 entradas no menu: YouTube, X, Reddit…", "Uma tela Baixar que reconhece o link")]
    for i, (old, new) in enumerate(words):
        wy = y2 + 92 + i * 62
        out += [hr(a + 24, wy, 1174), M(a + 24, wy + 31, old, 17, "muted", 0, 560), I(a + 566, wy + 20, "arrow-right", 22, "acc"), M(a + 610, wy + 31, new, 17, "text", 1, 590)]
    # sizes
    s = a + 1238
    out += [panel(s, y2, W - 48 - s, 664), M(s + 24, y2 + 32, "Medidas", 22, "text", 2)]
    rows = [("Espaços", "4, 8, 12, 16, 20 e 24 px"), ("Cantos", "6 px em botões e campos, 8 px em painéis"), ("Altura de botão e campo", "44 a 48 px no computador"), ("Toque no Android", "no mínimo 48 dp"),
            ("Botão principal", "um por tela, sempre na cor de destaque"), ("Contraste", "texto com no mínimo 4,5 para 1 nos dois temas"),
            ("Janela estreita", "saem Origem, Categoria e Duração, nessa ordem. O nome fica"), ("Janela larga", "o vídeo cresce; o texto não estica"), ("Texto por monitor", "aumenta com a resolução, sem ficar menor que 12 px")]
    for i, (k, v) in enumerate(rows):
        ry = y2 + 66 + i * 65
        out += [M(s + 24, ry + 32, k, 17, "text", 1), M(s + 300, ry + 32, v, 17, "muted", 0, W - 48 - s - 324), hr(s + 24, ry + 64, W - 96 - s)]
    _ = C
    return out
