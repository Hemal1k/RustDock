"""Draws the pictures of the installer: installer/side.png and side-dark.png (164 x 314 at 300 %), from the icon of the app.

    python installer/art.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

HERE = Path(__file__).parent
SCALE = 3
SIZE = (164 * SCALE, 314 * SCALE)
# the drawing is made larger and scaled down: smooth edges
OVER = 2
TILES = ["#4CC2FF", "#6CCB5F", "#FFB02E", "#F2667A", "#A78BFA"]


def gradient(top, bottom):
    """A soft diagonal gradient."""
    w, h = SIZE[0] * OVER, SIZE[1] * OVER
    small = Image.new("RGB", (32, 64))
    for y in range(64):
        for x in range(32):
            t = min(1.0, (y / 63) * 0.8 + (x / 31) * 0.2)
            small.putpixel((x, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    return small.resize((w, h), Image.BICUBIC).convert("RGBA")


def glow(image, centre, radius, colour):
    layer = Image.new("RGBA", image.size, colour[:3] + (0,))
    x, y = centre
    ImageDraw.Draw(layer).ellipse((x - radius, y - radius, x + radius, y + radius), fill=colour)
    image.alpha_composite(layer.filter(ImageFilter.GaussianBlur(radius * 0.55)))


def draw(top, bottom, glass, edge):
    u = SCALE * OVER
    image = gradient(top, bottom)
    w, h = image.size
    glow(image, (int(w * 0.85), int(h * 0.12)), 70 * u, (120, 200, 255, 90))
    glow(image, (int(w * 0.1), int(h * 0.8)), 80 * u, (150, 110, 255, 80))

    # the icon with its shadow
    side = 92 * u
    icon = Image.open(HERE.parent / "assets" / "RustDock.png").convert("RGBA").resize((side, side), Image.LANCZOS)
    left, y = (w - side) // 2, 78 * u
    shadow = Image.new("RGBA", image.size, (0, 0, 0, 0))
    shadow.paste((0, 0, 0, 110), (left, y + 5 * u), icon.getchannel("A"))
    image.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(7 * u)))
    image.alpha_composite(icon, (left, y))

    # a dock of glass with five apps
    layer = Image.new("RGBA", image.size, (0, 0, 0, 0))
    pen = ImageDraw.Draw(layer)
    tile, gap, pad = 18 * u, 6 * u, 8 * u
    width = len(TILES) * tile + (len(TILES) - 1) * gap + 2 * pad
    x, y = (w - width) // 2, 236 * u
    pen.rounded_rectangle((x, y, x + width, y + tile + 2 * pad), 11 * u, fill=glass, outline=edge, width=u)
    for n, colour in enumerate(TILES):
        at = x + pad + n * (tile + gap)
        pen.rounded_rectangle((at, y + pad, at + tile, y + pad + tile), 5 * u, fill=colour)
        if n in (0, 2):
            middle = at + tile // 2
            pen.rounded_rectangle(
                (middle - 3 * u, y + pad + tile + 3 * u, middle + 3 * u, y + pad + tile + 5 * u), u, fill="white"
            )
    image.alpha_composite(layer)
    return image.convert("RGB").resize(SIZE, Image.LANCZOS)


draw((38, 132, 214), (62, 58, 160), (255, 255, 255, 60), (255, 255, 255, 110)).save(HERE / "side.png", optimize=True)
draw((18, 62, 112), (32, 26, 78), (255, 255, 255, 34), (255, 255, 255, 70)).save(HERE / "side-dark.png", optimize=True)
