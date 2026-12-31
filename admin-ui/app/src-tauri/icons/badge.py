"""The badge in the corner of the tray icon: how syncing is doing, told by its
sign as well as its colour. Drawn at 8x and reduced. Needs Pillow."""

from PIL import Image, ImageDraw

MOODS = {
    "synced": (0x1F, 0x8A, 0x4C),
    "syncing": (0x1B, 0x6F, 0xC4),
    "paused": (0x5A, 0x62, 0x6B),
    "failed": (0xC4, 0x2B, 0x1C),
}
WHITE = (255, 255, 255, 255)


def sign(draw, side, mood, ink):
    """The sign on a badge `side` pixels wide."""
    def at(x, y):
        return (x * side, y * side)

    if mood == "synced":
        points = [at(0.27, 0.52), at(0.44, 0.68), at(0.74, 0.34)]
        draw.line(points, fill=ink, width=round(side * 0.13), joint="curve")
    elif mood == "syncing":
        for start in (200, 20):
            draw.arc([at(0.25, 0.25), at(0.75, 0.75)], start, start + 125, fill=ink, width=round(side * 0.1))
        draw.polygon([at(0.60, 0.50), at(0.88, 0.50), at(0.74, 0.68)], fill=ink)
        draw.polygon([at(0.40, 0.50), at(0.12, 0.50), at(0.26, 0.32)], fill=ink)
    elif mood == "paused":
        for left in (0.32, 0.55):
            draw.rectangle([at(left, 0.28), at(left + 0.13, 0.72)], fill=ink)
    else:
        draw.rectangle([at(0.43, 0.22), at(0.57, 0.58)], fill=ink)
        draw.rectangle([at(0.43, 0.66), at(0.57, 0.79)], fill=ink)


def mark(side, mood, plain=False):
    """The badge of `mood`. `plain` is macOS's: white, with the sign cut out."""
    big = side * 8
    art = Image.new("RGBA", (big, big), (255, 255, 255, 0))
    draw = ImageDraw.Draw(art)
    draw.ellipse([0, 0, big - 1, big - 1], fill=WHITE)
    if plain:
        sign(draw, big, mood, (255, 255, 255, 0))
    else:
        edge = max(4, big // 16)
        draw.ellipse([edge, edge, big - 1 - edge, big - 1 - edge], fill=MOODS[mood] + (255,))
        sign(draw, big, mood, WHITE)
    return art.reduce(8)
