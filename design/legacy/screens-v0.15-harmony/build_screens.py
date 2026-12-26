"""Guide mockups for DoClip v0.15.0: 1366x768 UI harmony + empty Login + Remember credentials + Offline 2FA."""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from figcraft_mcp import FigCraft

OUT = Path(__file__).resolve().parent
BG = "#0b0d10"
SIDE = "#101317"
CARD = "#14181d"
CARD2 = "#1b2027"
LINE = "#272e37"
TXT = "#f4f6f8"
MUTED = "#9aa4b2"
ACC = "#1db954"
ACC_SOFT = "#123322"

Node = dict[str, object]


def box(x: float, y: float, w: float, h: float, fill: str, r: float = 6, stroke: str | None = None) -> Node:
    props: dict[str, object] = {"fill": fill, "cornerRadius": r}
    if stroke:
        props["stroke"] = stroke
        props["strokeWeight"] = 1
    return {"type": "rectangle", "x": x, "y": y, "width": w, "height": h, "props": props}


def text(x: float, y: float, value: str, size: float = 14, fill: str = TXT, style: str = "Regular", w: float | None = None) -> Node:
    props: dict[str, object] = {"fill": fill, "fontSize": size, "fontFamily": "Inter", "fontStyle": style}
    node: Node = {"type": "text", "x": x, "y": y, "text": value, "props": props}
    if w is not None:
        node["width"] = w
    return node


def btn(x: float, y: float, w: float, h: float, label: str, primary: bool = False) -> list[Node]:
    bg = TXT if primary else CARD2
    fg = "#0b0d10" if primary else TXT
    return [
        box(x, y, w, h, bg, 6, None if primary else LINE),
        text(x + 14, y + (h - 16) / 2, label, 13, fg, "Semi Bold"),
    ]


def login_1366() -> list[Node]:
    # Left card: clean Login (empty inputs + Remember me); Right card: 2FA Verification step (offline TOTP)
    out: list[Node] = [
        text(48, 36, "DoClip v0.15.0 — Login (Empty Fresh Install + Remember Credentials + Offline 2FA)", 16, MUTED, "Semi Bold"),
        # Login card
        box(220, 110, 390, 520, CARD, 8, LINE),
        box(387, 146, 56, 56, ACC_SOFT, 8, ACC),
        text(403, 162, "DC", 18, ACC, "Bold"),
        text(384, 214, "Login", 20, TXT, "Bold"),
        text(256, 260, "Username", 13, TXT, "Semi Bold"),
        box(256, 282, 318, 38, BG, 6, LINE),
        text(268, 293, "username (4-16 lowercase)", 12, MUTED),
        text(256, 336, "Password", 13, TXT, "Semi Bold"),
        box(256, 358, 318, 38, BG, 6, LINE),
        text(268, 369, "Enter your password", 12, MUTED),
        # Remember credentials checkbox
        box(256, 412, 18, 18, ACC_SOFT, 4, ACC),
        text(261, 413, "v", 12, ACC, "Bold"),
        text(282, 413, "Remember username & password", 12, TXT),
        *btn(256, 450, 318, 40, "Login", primary=True),
        text(300, 508, "Create Account  ·  Recover Account", 12, MUTED),
        text(355, 588, "Build 0.15.0 · 100% Offline", 11, MUTED),

        # 2FA verification card
        box(720, 110, 390, 520, CARD, 8, LINE),
        box(887, 146, 56, 56, ACC_SOFT, 8, ACC),
        text(899, 162, "2FA", 16, ACC, "Bold"),
        text(812, 214, "Two-Factor Verification", 18, TXT, "Bold"),
        text(756, 248, "Enter the 6-digit code from Google Authenticator (offline TOTP).", 12, MUTED, w=318),
        text(756, 298, "6-Digit Authenticator Code", 13, TXT, "Semi Bold"),
        box(756, 322, 318, 44, BG, 6, ACC),
        text(862, 334, "482 910", 18, TXT, "Bold"),
        *btn(756, 388, 318, 40, "Verify & Sign In", primary=True),
        text(792, 448, "Lost phone? Use Backup Code", 12, MUTED),
        text(846, 476, "Back to Login", 12, MUTED),
    ]
    return out


def settings_2fa_1366() -> list[Node]:
    out: list[Node] = [
        box(0, 0, 162, 728, SIDE, 0, LINE),
        text(22, 20, "DoClip", 16, TXT, "Bold"),
        box(10, 620, 142, 34, TXT, 6),
        text(32, 629, "Settings", 13, BG, "Semi Bold"),
        # Header
        box(162, 0, 1164, 58, BG, 0, LINE),
        text(182, 14, "Settings", 18, TXT, "Bold"),
        text(182, 36, "Language, 2FA security, highlight color, zoom, folders and tools.", 12, MUTED),
        # Compact horizontal accent pills card
        box(182, 74, 1120, 88, CARD, 8, LINE),
        text(200, 88, "Player and highlight color", 14, TXT, "Semi Bold"),
        box(200, 116, 130, 34, ACC_SOFT, 6, ACC),
        text(224, 125, "Green (default)", 12, TXT, "Semi Bold"),
        box(340, 116, 90, 34, BG, 6, LINE),
        text(364, 125, "Blue", 12, MUTED),
        box(440, 116, 90, 34, BG, 6, LINE),
        text(464, 125, "Red", 12, MUTED),
        box(540, 116, 100, 34, BG, 6, LINE),
        text(564, 125, "Orange", 12, MUTED),
        # 100% Offline 2FA card
        box(182, 176, 1120, 270, CARD, 8, ACC),
        text(200, 194, "Two-Factor Authentication (2FA — Google Authenticator, 100% Offline)", 15, TXT, "Semi Bold"),
        text(200, 218, "Scan the QR code in Google Authenticator, Aegis, or Authy and enter the 6-digit code to enable.", 12, MUTED),
        # QR placeholder box (white background)
        box(200, 250, 168, 168, "#ffffff", 6),
        box(218, 268, 44, 44, "#000000", 2),
        box(306, 268, 44, 44, "#000000", 2),
        box(218, 356, 44, 44, "#000000", 2),
        box(274, 312, 32, 32, "#000000", 2),
        # Secret key & verification input
        text(392, 256, "Manual setup key (Base32)", 12, MUTED, "Semi Bold"),
        box(392, 278, 340, 36, BG, 6, LINE),
        text(404, 289, "JBSW Y3DP EHPK 3PXP JBSW Y3DP", 13, TXT, "Semi Bold"),
        *btn(744, 278, 120, 36, "Copy Key"),
        text(392, 330, "Enter 6-digit verification code", 12, MUTED, "Semi Bold"),
        box(392, 352, 200, 38, BG, 6, LINE),
        text(404, 363, "123456", 14, MUTED),
        *btn(604, 352, 180, 38, "Verify & Enable 2FA", primary=True),
        # Language & Display row below
        box(182, 460, 1120, 96, CARD, 8, LINE),
        text(200, 478, "Language (i18n) & Display Harmony", 14, TXT, "Semi Bold"),
        text(200, 502, "Auto-fitted for 1366x768 (Compact) · Zero vertical taskbar clipping", 12, MUTED),
    ]
    return out


def edit_video_1366() -> list[Node]:
    out: list[Node] = [
        box(0, 0, 162, 728, SIDE, 0, LINE),
        text(22, 20, "DoClip", 16, TXT, "Bold"),
        box(162, 0, 1164, 54, BG, 0, LINE),
        text(182, 12, "Edit Video — 3-Column Harmonious Fit (1366x768)", 16, TXT, "Bold"),
        # Left library rail (226px)
        box(176, 66, 226, 646, CARD, 8, LINE),
        text(190, 80, "Your library", 14, TXT, "Semi Bold"),
        box(190, 110, 198, 32, BG, 6, LINE),
        box(190, 154, 198, 62, CARD2, 6, ACC),
        text(202, 168, "sample_clip_hd", 13, TXT, "Semi Bold"),
        text(202, 188, "games · 1080p · 00:23", 11, MUTED),
        # Center stage + timeline (590px)
        box(416, 66, 590, 340, "#000000", 8, LINE),
        box(580, 100, 260, 270, ACC_SOFT, 4, ACC),
        text(645, 226, "9:16 Visual Crop", 14, ACC, "Semi Bold"),
        box(416, 420, 590, 44, CARD, 8, LINE),
        text(432, 434, "Play  00:04 / 00:23   Vol 80   1x   MP3   Fullscreen", 12, TXT),
        box(416, 476, 590, 236, CARD, 8, LINE),
        text(432, 492, "Timeline", 14, TXT, "Semi Bold"),
        box(432, 524, 558, 64, CARD2, 6, ACC),
        # Right Export panel (288px) — visible ABOVE THE FOLD!
        box(1020, 66, 290, 646, CARD, 8, LINE),
        text(1036, 82, "Export cut", 15, TXT, "Semi Bold"),
        text(1036, 114, "Framing preset", 12, MUTED),
        box(1036, 136, 258, 34, CARD2, 6, LINE),
        text(1048, 145, "Original · 9:16 · 1:1 · 4:5", 12, TXT),
        text(1036, 188, "Clip name", 12, MUTED),
        box(1036, 210, 258, 34, BG, 6, LINE),
        text(1036, 262, "Destination folder", 12, MUTED),
        box(1036, 284, 258, 34, BG, 6, LINE),
        *btn(1036, 344, 258, 42, "Export Cut (.mp4)", primary=True),
    ]
    return out


def mobile_login_2fa() -> list[Node]:
    out: list[Node] = [
        box(24, 48, 364, 410, CARD, 10, LINE),
        text(176, 72, "Login", 18, TXT, "Bold"),
        text(48, 112, "Username (empty on fresh install)", 12, MUTED),
        box(48, 134, 316, 40, BG, 6, LINE),
        text(48, 188, "Password", 12, MUTED),
        box(48, 210, 316, 40, BG, 6, LINE),
        box(48, 266, 18, 18, ACC_SOFT, 4, ACC),
        text(76, 267, "Remember username & password", 12, TXT),
        *btn(48, 304, 316, 42, "Sign In", primary=True),
        text(92, 366, "Create Account · Recover Account", 12, MUTED),
        # 2FA block below
        box(24, 484, 364, 360, CARD, 10, ACC),
        text(102, 508, "Offline 2FA (TOTP)", 16, TXT, "Bold"),
        text(48, 540, "6-digit Google Authenticator code", 12, MUTED),
        box(48, 566, 316, 44, BG, 6, ACC),
        text(158, 578, "482 910", 18, TXT, "Bold"),
        *btn(48, 632, 316, 42, "Verify & Continue", primary=True),
        text(84, 696, "Settings: Offline QR + Base32 Key", 12, MUTED),
    ]
    return out


def main() -> None:
    frames = [
        ("login-remember-2fa-1366x768", 1366, 768, login_1366()),
        ("settings-2fa-1366x768", 1326, 728, settings_2fa_1366()),
        ("edit-video-1366x768", 1326, 728, edit_video_1366()),
        ("mobile-login-2fa", 412, 915, mobile_login_2fa()),
    ]
    fc = FigCraft()
    try:
        x_cursor = 0
        for name, w, h, children in frames:
            res = fc.call("create_node", {
                "type": "frame",
                "name": name,
                "x": x_cursor,
                "y": 0,
                "width": w,
                "height": h,
                "props": {"fill": BG, "clip": True},
                "children": children,
            })
            parsed = json.loads(res)
            node_id = parsed["id"]
            png_path = (OUT / f"{name}.png").as_posix()
            fc.call("export", {"ids": [node_id], "format": "png", "path": png_path})
            print(f"Exported {png_path}")
            x_cursor += w + 80
        save_path = (OUT / "doclip-v0.15-harmony.figcraft").as_posix()
        fc.call("save_file", {"path": save_path})
        print(f"Saved {save_path}")
    finally:
        fc.close()


if __name__ == "__main__":
    main()
