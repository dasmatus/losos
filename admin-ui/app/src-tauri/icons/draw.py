"""Drawing for the LosOS app's icons: the salmon, the water behind it, the
shapes each platform asks for. make.py decides what goes where.

Masks are drawn at 4x and reduced, so their edges stay smooth; every icon
is drawn once at its largest size and reduced from there. Needs Pillow.
"""

from math import copysign, cos, sin, tau

from PIL import Image, ImageChops, ImageDraw, ImageFilter

# The water: the admin pages' accent (#0e6e7d) as the middle of a top to
# bottom gradient, and a darker version of it for dark appearances.
WATER = ((0x2A, 0x9A, 0xA8), (0x0B, 0x55, 0x62))
DEEP = ((0x15, 0x3A, 0x42), (0x06, 0x1B, 0x20))
SHADOW = (0x00, 0x1E, 0x28)


class Salmon:
    """The coho cut-out, cropped to the fish."""

    def __init__(self, path, turn=0):
        art = Image.open(path).convert("RGBA")
        if turn:
            art = art.rotate(turn, Image.BICUBIC, expand=True)
        self.art = art.crop(art.getchannel("A").getbbox())
        self.reach = self.radius()

    def radius(self):
        """How far the fish reaches from its centre, as a share of its
        width: what has to fit inside a round safe zone."""
        alpha = self.art.getchannel("A").reduce(4)
        w, h = alpha.size
        cx, cy = w / 2, h / 2
        far = 0.0
        for y in range(h):
            for x in range(w):
                if alpha.getpixel((x, y)) > 32:
                    far = max(far, ((x - cx) ** 2 + (y - cy) ** 2) ** 0.5)
        return far / w

    def width_for_circle(self, diameter):
        """The width at which the whole fish fits in a circle."""
        return int(diameter / 2 / self.reach)

    def sized(self, width):
        height = round(self.art.height * width / self.art.width)
        return self.art.resize((width, height), Image.LANCZOS)

    def silhouette(self, width):
        """The fish as one colour for tinted and themed icons, with the
        photo's light and dark kept as a little transparency so the gill
        plate and fins still read."""
        fish = self.sized(width)
        light = fish.convert("L").point(lambda v: 150 + v * 105 // 255)
        alpha = ImageChops.multiply(fish.getchannel("A"), light)
        white = Image.new("RGBA", fish.size, (255, 255, 255, 0))
        white.putalpha(alpha)
        return white


def gradient(size, colours):
    top, bottom = colours
    strip = Image.new("RGB", (1, 256))
    for y in range(256):
        t = y / 255
        strip.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    return strip.resize((size, size), Image.BICUBIC).convert("RGBA")


def clear(size):
    return Image.new("RGBA", (size, size), (0, 0, 0, 0))


def lay(canvas, art, centre, shadow=0):
    """Put art on canvas centred on centre, with a soft shadow under it
    when shadow (its blur and drop, in pixels) is set."""
    x = round(centre[0] - art.width / 2)
    y = round(centre[1] - art.height / 2)
    if shadow:
        shade = Image.new("RGBA", art.size, SHADOW + (0,))
        shade.putalpha(art.getchannel("A").point(lambda v: v * 2 // 5))
        layer = clear(canvas.width)
        layer.paste(shade, (x, y + shadow), shade)
        canvas.alpha_composite(layer.filter(ImageFilter.GaussianBlur(shadow)))
    canvas.alpha_composite(art, (x, y))
    return canvas


def squircle(size, box, n=5.0):
    """A superellipse mask: Apple's continuous-corner rounded square."""
    mask = Image.new("L", (size * 4, size * 4), 0)
    left, top, side = (v * 4 for v in box)
    half = side / 2
    points = []
    for i in range(720):
        c, s = cos(i / 720 * tau), sin(i / 720 * tau)
        px = copysign(abs(c) ** (2 / n), c) * half
        py = copysign(abs(s) ** (2 / n), s) * half
        points.append((left + half + px, top + half + py))
    ImageDraw.Draw(mask).polygon(points, fill=255)
    return mask.reduce(4)


def rounded(size, inset, radius):
    big, edge = size * 4, inset * 4
    mask = Image.new("L", (big, big), 0)
    box = (edge, edge, big - edge - 1, big - edge - 1)
    ImageDraw.Draw(mask).rounded_rectangle(box, radius=radius * 4, fill=255)
    return mask.reduce(4)


def circle(size, inset):
    big, edge = size * 4, inset * 4
    mask = Image.new("L", (big, big), 0)
    ImageDraw.Draw(mask).ellipse((edge, edge, big - edge - 1, big - edge - 1), fill=255)
    return mask.reduce(4)


def masked(art, mask):
    out = clear(art.width)
    out.paste(art, (0, 0), ImageChops.multiply(art.getchannel("A"), mask))
    return out


def reduce_to(art, size):
    """Resize a master down to size, sharpened a touch for small sizes."""
    out = art.resize((size, size), Image.LANCZOS)
    if size <= 48:
        out = out.filter(ImageFilter.UnsharpMask(radius=0.6, percent=60, threshold=0))
    return out
