"""Drives only the demo DoClip window through posted messages, so the user's mouse and keyboard are not touched."""
import ctypes, subprocess, sys, time
from ctypes import wintypes as w
from PIL import Image
u, g = ctypes.windll.user32, ctypes.windll.gdi32
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
for f in ("GetDC", "GetWindowDC"): getattr(u, f).restype = w.HDC; getattr(u, f).argtypes = [w.HWND]
g.CreateCompatibleDC.restype = w.HDC; g.CreateCompatibleDC.argtypes = [w.HDC]
g.CreateCompatibleBitmap.restype = w.HBITMAP; g.CreateCompatibleBitmap.argtypes = [w.HDC, ctypes.c_int, ctypes.c_int]
g.SelectObject.argtypes = [w.HDC, w.HGDIOBJ]; g.DeleteObject.argtypes = [w.HGDIOBJ]; g.DeleteDC.argtypes = [w.HDC]
g.GetDIBits.argtypes = [w.HDC, w.HBITMAP, w.UINT, w.UINT, ctypes.c_void_p, ctypes.c_void_p, w.UINT]
u.PrintWindow.argtypes = [w.HWND, w.HDC, w.UINT]; u.ReleaseDC.argtypes = [w.HWND, w.HDC]
u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
u.SetWindowPos.argtypes = [w.HWND, w.HWND] + [ctypes.c_int] * 4 + [w.UINT]

def find(pid):
    out = []
    @ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def cb(h, _):
        p = w.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(p))
        if p.value == pid and u.IsWindowVisible(h):
            t = ctypes.create_unicode_buffer(200); u.GetWindowTextW(h, t, 200)
            if t.value.startswith("DoClip"): out.append(h)
        return True
    u.EnumWindows(cb, 0); return out[0] if out else None

def size(h, cw, ch):
    r, c = w.RECT(), w.RECT(); u.GetWindowRect(h, ctypes.byref(r)); u.GetClientRect(h, ctypes.byref(c))
    u.SetWindowPos(h, None, 40, 40, cw + (r.right - r.left - c.right), ch + (r.bottom - r.top - c.bottom), 0x14)

def shot(h, path):
    c = w.RECT(); u.GetClientRect(h, ctypes.byref(c)); W, H = c.right, c.bottom
    dc = u.GetDC(h); m = g.CreateCompatibleDC(dc); b = g.CreateCompatibleBitmap(dc, W, H); g.SelectObject(m, b)
    ok = u.PrintWindow(h, m, 3)  # client only + full content
    class BI(ctypes.Structure):
        _fields_ = [("s", w.DWORD), ("w", w.LONG), ("h", w.LONG), ("p", w.WORD), ("b", w.WORD), ("c", w.DWORD), ("i", w.DWORD), ("x", w.LONG), ("y", w.LONG), ("u", w.DWORD), ("m", w.DWORD), ("k", w.DWORD)]
    bi = BI(40, W, -H, 1, 32, 0, 0, 0, 0, 0, 0, 0); buf = ctypes.create_string_buffer(W * H * 4)
    g.GetDIBits(m, b, 0, H, buf, ctypes.byref(bi), 0)
    g.DeleteObject(b); g.DeleteDC(m); u.ReleaseDC(h, dc)
    Image.frombuffer("RGB", (W, H), buf, "raw", "BGRX", 0, 1).save(path); return ok, W, H

def lp(x, y): return (y << 16) | (x & 0xFFFF)
def move(h, x, y): u.PostMessageW(h, 0x200, 0, lp(x, y)); time.sleep(.05)
def click(h, x, y):
    move(h, x, y); u.PostMessageW(h, 0x201, 1, lp(x, y)); time.sleep(.06); u.PostMessageW(h, 0x202, 0, lp(x, y)); time.sleep(.4)
def drag(h, x1, y1, x2, y2, n=12):
    move(h, x1, y1); u.PostMessageW(h, 0x201, 1, lp(x1, y1))
    for i in range(1, n + 1):
        u.PostMessageW(h, 0x200, 1, lp(x1 + (x2 - x1) * i // n, y1 + (y2 - y1) * i // n)); time.sleep(.03)
    u.PostMessageW(h, 0x202, 0, lp(x2, y2)); time.sleep(.4)
def text(h, s):
    for ch in s: u.PostMessageW(h, 0x102, ord(ch), 1); time.sleep(.02)

def key(h, vk, n=1):
    for _ in range(n): u.PostMessageW(h, 0x100, vk, 1); u.PostMessageW(h, 0x101, vk, 0xC0000001); time.sleep(.02)

def start():
    p = subprocess.Popen([r"C:\DoClip\doclip-desktop-v2.exe", "--no-auto-upgrade", "--db", r"C:\DoClip\shared\doclip.sqlite"], cwd=r"C:\DoClip")
    for _ in range(60):
        h = find(p.pid)
        if h: return p.pid, h
        time.sleep(.5)
    raise SystemExit("no window")

if __name__ == "__main__":
    # win.py start | win.py <pid> cmd args...   cmds: size W H | click X Y | drag X1 Y1 X2 Y2 | move X Y | text S | wait S | shot FILE
    if sys.argv[1] == "start": print(*start()); sys.exit()
    h = find(int(sys.argv[1])); a = sys.argv[2:]
    n = {"size": 2, "click": 2, "drag": 4, "move": 2, "text": 1, "wait": 1, "key": 2, "shot": 1}
    while a:
        c = a.pop(0); args = [a.pop(0) for _ in range(n[c])]
        if c == "wait": time.sleep(float(args[0]))
        elif c == "text": text(h, args[0])
        elif c == "shot": print(shot(h, args[0]))
        else: globals()[c](h, *map(int, args))
