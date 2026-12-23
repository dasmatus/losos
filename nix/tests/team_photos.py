"""Drawn pictures of the team's year for cloud-seed.py: a booth and a talk at
a convention, a meetup, the lab shelf and the team on a walk. Every scene is
shapes in the LosOS palette, people are faceless figures, and nothing comes
from a camera. Each is drawn at a quarter of the size, scaled up and given
the blur and grain a phone's picture has, so it weighs what one does.
"""

import io
import random

from PIL import Image, ImageDraw, ImageFilter, ImageFont

INK, TEAL, SALMON, ROSE = (24, 33, 42), (14, 110, 125), (232, 131, 107), (163, 68, 94)
VISITORS = [(47, 95, 158), (106, 76, 156), (92, 106, 119)]
FONT = "DejaVuSans-Bold.ttf"


def font(size: int) -> ImageFont.ImageFont:
    try:
        return ImageFont.truetype(FONT, size)
    except OSError:
        return ImageFont.load_default(size)


def fish(draw: ImageDraw.ImageDraw, cx: float, cy: float, length: float) -> None:
    """A flat coho: body, belly, tail and an eye, nose to the right."""
    h = length * 0.28
    draw.polygon([(cx - length * 0.3, cy), (cx - length * 0.5, cy - h * 0.6), (cx - length * 0.45, cy), (cx - length * 0.5, cy + h * 0.6)], fill=ROSE)
    draw.ellipse([cx - length * 0.35, cy - h / 2, cx + length * 0.5, cy + h / 2], fill=ROSE)
    draw.chord([cx - length * 0.3, cy - h / 2, cx + length * 0.45, cy + h / 2], 20, 160, fill=SALMON)
    e = length * 0.03
    draw.ellipse([cx + length * 0.33 - e, cy - h * 0.15 - e, cx + length * 0.33 + e, cy - h * 0.15 + e], fill=(255, 255, 255))


def person(draw: ImageDraw.ImageDraw, x: float, floor: float, scale: float, shirt: tuple) -> None:
    """A figure from behind: legs, a body in its shirt, a head with no face."""
    w, h, r = 60 * scale, 150 * scale, 22 * scale
    draw.rectangle([x - w * 0.35, floor - h * 0.45, x + w * 0.35, floor], fill=(60, 66, 74))
    draw.rounded_rectangle([x - w / 2, floor - h, x + w / 2, floor - h * 0.4], int(18 * scale), fill=shirt)
    draw.ellipse([x - r, floor - h - r * 2.1, x + r, floor - h - r * 0.1], fill=(214, 170, 140))
    draw.chord([x - r, floor - h - r * 2.1, x + r, floor - h - r * 0.4], 180, 360, fill=(70, 52, 40))


def finish(img: Image.Image) -> bytes:
    img = img.resize((4032, 3024), Image.BILINEAR).filter(ImageFilter.GaussianBlur(1.2))
    grain = Image.effect_noise(img.size, 24).convert("RGB")
    out = io.BytesIO()
    Image.blend(img, grain, 0.1).save(out, "JPEG", quality=92)
    return out.getvalue()


def booth(seed: int) -> bytes:
    """Salmon Linux's booth: the banner, a table of mini-PCs, the team behind it."""
    rnd = random.Random(seed)
    img = Image.new("RGB", (1008, 756), (244, 236, 220))
    d = ImageDraw.Draw(img)
    for x in range(80, 1008, 220):
        d.ellipse([x, 12, x + 90, 34], fill=(255, 255, 255))
    d.rectangle([0, 490, 1008, 756], fill=(220, 225, 230))
    d.rectangle([90, 90, 290, 540], fill=TEAL)
    fish(d, 190, 190, 150)
    d.text((190, 320), "Salmon\nLinux", font=font(40), fill=(255, 255, 255), anchor="mm", align="center")
    for x in (470, 640):
        person(d, x, 470, 1.6, SALMON)
    d.rectangle([330, 430, 930, 460], fill=(255, 255, 255))
    d.rectangle([330, 460, 930, 560], fill=TEAL)
    for i, x in enumerate((360, 470, 580)):
        d.rounded_rectangle([x, 405, x + 90, 430], 6, fill=INK)
        d.ellipse([x + 75, 413, x + 83, 421], fill=(72, 179, 192))
    screen = rnd.choice([(226, 239, 241), (243, 245, 247), (234, 237, 240)])
    d.rectangle([720, 300, 900, 420], fill=INK)
    d.rectangle([728, 308, 892, 412], fill=screen)
    for k in range(3):
        d.rectangle([742, 325 + k * 25, 870 - k * 30, 337 + k * 25], fill=(170, 180, 190))
    for k in range(rnd.randint(0, 3)):
        person(d, 420 + k * 200 + rnd.randint(-30, 30), 740, 1.8, rnd.choice(VISITORS))
    return finish(img)


def talk(title: str) -> bytes:
    """A talk: a dark room, the slide on the screen, the speaker, the audience."""
    img = Image.new("RGB", (1008, 756), INK)
    d = ImageDraw.Draw(img)
    d.rectangle([0, 560, 1008, 756], fill=(16, 23, 29))
    d.polygon([(504, 0), (300, 560), (708, 560)], fill=(40, 49, 58))
    d.rectangle([204, 60, 804, 398], fill=(255, 255, 255))
    d.text((240, 100), title, font=font(42), fill=INK)
    for k in range(3):
        d.rectangle([250, 190 + k * 50, 640 - k * 60, 206 + k * 50], fill=(170, 180, 190))
    fish(d, 740, 360, 70)
    person(d, 130, 560, 1.5, SALMON)
    d.line([160, 400, 220, 330], fill=SALMON, width=14)
    rnd = random.Random(title)
    for row, y in enumerate((690, 730, 770)):
        for x in range(30 + row * 40, 1008, 110):
            r = rnd.randint(26, 34)
            d.ellipse([x - r, y - r, x + r, y + r], fill=rnd.choice([(92, 106, 119), (47, 95, 158)]))
    return finish(img)


def meetup() -> bytes:
    """A meetup: a table of laptops, the boot times on a small screen."""
    img = Image.new("RGB", (1008, 756), (227, 235, 245))
    d = ImageDraw.Draw(img)
    d.rectangle([0, 520, 1008, 756], fill=(220, 225, 230))
    d.rectangle([80, 80, 400, 130], fill=(255, 255, 255))
    d.text((240, 105), "Bratislava Systems Meetup", font=font(18), fill=INK, anchor="mm")
    d.rectangle([620, 120, 900, 320], fill=INK)
    d.rectangle([630, 130, 890, 310], fill=(255, 255, 255))
    for k, v in enumerate((11, 13, 15, 19)):
        d.rectangle([660 + k * 55, 290 - v * 8, 700 + k * 55, 290], fill=TEAL)
    person(d, 560, 520, 1.6, SALMON)
    d.rectangle([60, 500, 960, 540], fill=(140, 110, 80))
    for x in (130, 300, 470, 700, 860):
        d.polygon([(x - 50, 500), (x + 50, 500), (x + 40, 450), (x - 40, 450)], fill=(170, 180, 190))
    for k, x in enumerate((130, 300, 470, 700, 860)):
        person(d, x, 740, 1.7, SALMON if k in (1, 3) else VISITORS[k % 3])
    return finish(img)


def lab_shelf() -> bytes:
    """The lab shelf: four mini-PCs, labbox on top, the switch below."""
    img = Image.new("RGB", (1008, 756), (234, 237, 240))
    d = ImageDraw.Draw(img)
    for x in (60, 930):
        d.rectangle([x, 0, x + 18, 756], fill=(92, 106, 119))
    for y in (220, 460, 700):
        d.rectangle([60, y, 948, y + 16], fill=(92, 106, 119))
    d.rounded_rectangle([400, 130, 600, 220], 10, fill=INK)
    d.rectangle([420, 150, 520, 180], fill=(255, 255, 255))
    d.text((470, 165), "labbox", font=font(20), fill=INK, anchor="mm")
    for i in range(4):
        x = 100 + i * 210
        d.rounded_rectangle([x, 370, x + 180, 460], 10, fill=INK)
        d.rectangle([x + 15, 390, x + 105, 420], fill=(255, 255, 255))
        d.text((x + 60, 405), f"lab-0{i + 1}", font=font(18), fill=INK, anchor="mm")
        d.ellipse([x + 150, 410, x + 162, 422], fill=(72, 179, 192))
    fish(d, 590, 445, 50)
    d.rounded_rectangle([150, 630, 500, 700], 8, fill=(42, 53, 64))
    for k in range(10):
        d.ellipse([175 + k * 30, 660, 187 + k * 30, 672], fill=(46, 115, 87) if k % 3 else (140, 101, 18))
    for i in range(4):
        d.line([190 + i * 210, 460, 200 + i * 70, 630], fill=INK, width=4)
    return finish(img)


def team(landscape: bytes) -> bytes:
    """The team on a walk, from behind, one with a salmon flag."""
    img = Image.open(io.BytesIO(landscape)).convert("RGB").resize((1008, 756))
    d = ImageDraw.Draw(img)
    d.polygon([(380, 756), (470, 560), (560, 560), (700, 756)], fill=(200, 190, 170))
    for k in range(7):
        person(d, 200 + k * 100, 720 - (k % 2) * 14, 1.9, SALMON)
    d.line([500, 720 - 290, 500, 720 - 420], fill=INK, width=5)
    d.rectangle([500, 720 - 420, 590, 720 - 360], fill=(255, 255, 255))
    fish(d, 545, 720 - 390, 70)
    return finish(img)
