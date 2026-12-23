"""The pictures of the MSIX package (Assets/) from the Rust Dock icon D4. Usage: python logos.py"""
from pathlib import Path
from PIL import Image

ns = {}
exec((Path(__file__).parent / "icon_d4.py").read_text(encoding="utf-8"), ns)
icon = ns["icon"]  # 1024 px
out = Path(__file__).parent / "Assets"
out.mkdir(exist_ok=True)


def square(size, fill=1.0):
    """The icon on a transparent square, taking `fill` of it."""
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    s = max(1, round(size * fill))
    im.alpha_composite(icon.resize((s, s), Image.LANCZOS), ((size - s) // 2, (size - s) // 2))
    return im


def wide(w, h, fill=0.66):
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    s = round(h * fill)
    im.alpha_composite(icon.resize((s, s), Image.LANCZOS), ((w - s) // 2, (h - s) // 2))
    return im


# app list, taskbar, Start: the icon fills its box (targetsize, plated and unplated)
for t in (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256):
    square(t).save(out / f"Square44x44Logo.targetsize-{t}.png")
    square(t).save(out / f"Square44x44Logo.targetsize-{t}_altform-unplated.png")
    square(t).save(out / f"Square44x44Logo.targetsize-{t}_altform-lightunplated.png")
for scale in (100, 125, 150, 200, 400):
    k = scale / 100
    square(round(44 * k)).save(out / f"Square44x44Logo.scale-{scale}.png")
    square(round(150 * k), 0.66).save(out / f"Square150x150Logo.scale-{scale}.png")
    square(round(71 * k), 0.8).save(out / f"Square71x71Logo.scale-{scale}.png")
    square(round(310 * k), 0.66).save(out / f"Square310x310Logo.scale-{scale}.png")
    wide(round(310 * k), round(150 * k)).save(out / f"Wide310x150Logo.scale-{scale}.png")
    square(round(50 * k)).save(out / f"StoreLogo.scale-{scale}.png")
print("ok", len(list(out.iterdir())))
