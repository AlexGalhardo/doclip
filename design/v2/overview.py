"""Contact sheets: one per monitor size, and the current app beside the proposal."""

import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent


def sheet(files: list[Path], out: Path, cols: int, width: int) -> None:
    images = [Image.open(f).convert("RGB") for f in files]
    height = round(width * images[0].height / images[0].width)
    rows = -(-len(images) // cols)
    canvas = Image.new("RGB", (cols * (width + 12) + 12, rows * (height + 12) + 12), (60, 60, 60))
    for i, image in enumerate(images):
        canvas.paste(image.resize((width, height), Image.LANCZOS), (12 + (i % cols) * (width + 12), 12 + (i // cols) * (height + 12)))
    out.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out, quality=88)


if __name__ == "__main__":
    for folder in sorted((HERE / "monitors").iterdir()):
        sheet([f for f in sorted(folder.glob("0*.jpg")) if f.name != "00-visao-geral.jpg"], folder / "00-visao-geral.jpg", 3, 800)
    sheet(sorted((HERE / "android-412x915").glob("*.png")), HERE / "android-412x915" / "00-visao-geral.jpg", 5, 400)
    sheet(sorted((HERE / "desktop-2560x1080").glob("*.png")), HERE / "desktop-2560x1080" / "00-visao-geral.jpg", 2, 1280)
    if len(sys.argv) > 1:
        # Folder with captures of the current app at 1440x900, named ui-<screen>.png.
        now = Path(sys.argv[1])
        for old, new in [("home", "01-biblioteca"), ("library", "01-biblioteca"), ("download", "02-baixar"), ("edit", "03-editar-video"), ("split", "04-60-segundos"),
                         ("history", "05-historico"), ("mcp", "06-assistentes"), ("settings", "07-configuracoes"), ("login", "08-entrar"), ("manage", "09-editar-playlist")]:
            sheet([now / f"ui-{old}.png", HERE / "monitors/08-1440x900" / f"{new}.jpg"], HERE / "antes-e-depois" / f"{old}.jpg", 2, 1300)
