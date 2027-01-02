#!/usr/bin/env python3
"""Make every icon of the LosOS app, one set per platform, each drawn to
that platform's own guidelines (README.md has the rules and the sizes).

The salmon comes from losos-project/common, the flake's `common` input:

    nix shell --impure --expr 'with (builtins.getFlake "nixpkgs")
      .legacyPackages.${builtins.currentSystem}; python3.withPackages
      (p: [ p.pillow ])' -c python3 -B admin-ui/app/src-tauri/icons/make.py \\
      "$(nix eval --raw --inputs-from . common#lib.branding.salmon)"

It writes next to itself. scripts/tauri-mobile.sh copies android/ and ios/
into the generated phone projects; tauri.conf.json lists the rest.
"""

import json
import os
import sys

from PIL import Image, ImageFilter

from badge import MOODS, mark
from draw import (DEEP, WATER, Salmon, circle, clear, gradient, lay, masked,
                  reduce_to, rounded, squircle)

HERE = os.path.dirname(os.path.abspath(__file__))
SOURCE = sys.argv[1] if len(sys.argv) > 1 else sys.exit(__doc__)
FISH = Salmon(SOURCE)
# The cut-out swims about 25 degrees up; turned 20 more it lies along the
# diagonal, the longest line a square has, for the icons with no tile.
DIAGONAL = Salmon(SOURCE, 20)


def out(*parts):
    path = os.path.join(HERE, *parts)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    return path


def free_standing(size):
    """Windows and Linux: the fish on its own, no tile, filling the square
    corner to corner, with a soft shadow and a light edge so it reads on a
    dark taskbar as well as a light one. Drawn at each size, so the edge
    stays one pixel wide, and strongest where the icon is smallest."""
    fish = DIAGONAL.sized(size * 92 // 100)
    art = lay(clear(size), fish, (size / 2, size / 2))
    rim = art.getchannel("A").filter(ImageFilter.MaxFilter(3))
    share = 3 if size <= 48 else 1
    light = Image.new("RGBA", art.size, (255, 255, 255, 0))
    light.putalpha(rim.point(lambda v: v * share // 5))
    out = lay(clear(size), light, (size / 2, size / 2), max(1, size // 64))
    out.alpha_composite(art)
    return out


def linux():
    """freedesktop hicolor sizes; Tauri files each PNG under its size."""
    free_standing(512).save(out("icon.png"))
    for size in (16, 24, 32, 48, 64, 128, 256):
        free_standing(size).save(out(f"{size}x{size}.png"))


def windows():
    """One .ico with Windows' shell sizes, 16 to 256, each drawn at its
    own size."""
    sizes = (256, 96, 64, 48, 40, 32, 24, 20, 16)
    frames = [free_standing(s) for s in sizes]
    frames[0].save(out("icon.ico"), sizes=[(s, s) for s in sizes], append_images=frames[1:])


def macos():
    """Apple's macOS grid: an 824 px continuous-corner square centred on
    a 1024 canvas, with the system's drop shadow below it."""
    size, side = 1024, 824
    edge = (size - side) // 2
    shape = squircle(size, (edge, edge, side))
    tile = masked(gradient(size, WATER), shape)
    lay(tile, FISH.sized(side * 86 // 100), (size / 2, size * 0.51), 10)
    tile = masked(tile, shape)
    icon = clear(size)
    icon.putalpha(shape.point(lambda v: v * 3 // 10))
    icon = icon.transform(icon.size, Image.AFFINE, (1, 0, 0, 0, 1, -10))
    icon = icon.filter(ImageFilter.GaussianBlur(12))
    icon.alpha_composite(tile)
    sizes = (512, 256, 128, 64, 32, 16)
    frames = [reduce_to(icon, s) for s in sizes]
    icon.save(out("icon.icns"), append_images=frames)


def ios():
    """A single 1024 px opaque square per appearance; iOS masks the corners
    itself and Xcode makes the smaller sizes."""
    size = 1024
    fish = FISH.sized(FISH.width_for_circle(size * 0.98))
    centre = (size / 2, size / 2)
    light = lay(gradient(size, WATER), fish, centre, 14)
    dark = lay(gradient(size, DEEP), fish, centre, 14)
    tinted = lay(gradient(size, ((0, 0, 0), (0, 0, 0))), FISH.silhouette(fish.width), centre)
    images = []
    for name, art, look in (("", light, None), ("-dark", dark, "dark"), ("-tinted", tinted, "tinted")):
        filename = f"AppIcon-1024{name}.png"
        art.convert("RGB").save(out("ios", filename))
        entry = {"filename": filename, "idiom": "universal", "platform": "ios", "size": "1024x1024"}
        if look:
            entry["appearances"] = [{"appearance": "luminosity", "value": look}]
        images.append(entry)
    with open(out("ios", "Contents.json"), "w", encoding="utf-8") as f:
        json.dump({"images": images, "info": {"author": "xcode", "version": 1}}, f, indent=2)
        f.write("\n")


def tray():
    """The tray icon, plain while nothing is synced and else in each of its
    moods. Linux and Windows get the fish with a round badge in the corner;
    macOS gets one colour and its alpha, which the menu bar tints, with a
    gap cut around the badge."""
    size = 44
    shape = lay(clear(size), DIAGONAL.silhouette(size * 94 // 100), (size / 2, size / 2))
    shape.save(out("tray", "plain-mac.png"))
    for size in (24, 48):
        free_standing(size).save(out("tray", f"plain-{size}.png"))
    for mood in MOODS:
        for size in (24, 48):
            art = free_standing(size)
            badge = mark(size * 14 // 24, mood)
            art.alpha_composite(badge, (size - badge.width, size - badge.height))
            art.save(out("tray", f"{mood}-{size}.png"))
        size, small = 44, 22
        art = lay(clear(size), DIAGONAL.silhouette(size * 94 // 100), (size / 2, size / 2))
        corner = (size - small, size - small)
        gap = Image.new("L", art.size, 255)
        gap.paste(0, (corner[0] - 3, corner[1] - 3), circle(small + 6, 0))
        art = masked(art, gap)
        art.alpha_composite(mark(small, mood, plain=True), corner)
        art.save(out("tray", f"{mood}-mac.png"))


ANDROID_DPI = {"mdpi": 1, "hdpi": 1.5, "xhdpi": 2, "xxhdpi": 3, "xxxhdpi": 4}

ADAPTIVE = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome" />
</adaptive-icon>
"""


def android():
    """Adaptive icon layers on a 108 dp canvas with the fish inside the
    66 dp safe circle, a themed (monochrome) layer, and the legacy 48 dp
    square and round icons for Android 7."""
    size = 432
    fish_width = FISH.width_for_circle(size * 66 / 108)
    centre = (size / 2, size / 2)
    layers = {
        "ic_launcher_foreground": lay(clear(size), FISH.sized(fish_width), centre, 4),
        "ic_launcher_background": gradient(size, WATER),
        "ic_launcher_monochrome": lay(clear(size), FISH.silhouette(fish_width), centre),
    }
    full = layers["ic_launcher_background"].copy()
    full.alpha_composite(layers["ic_launcher_foreground"])
    legacy = full.crop((size // 6, size // 6, size - size // 6, size - size // 6))
    side = legacy.width
    layers["ic_launcher"] = masked(legacy, rounded(side, side // 24, side * 8 // 96))
    layers["ic_launcher_round"] = masked(legacy, circle(side, side // 24))
    for dpi, scale in ANDROID_DPI.items():
        for name, art in layers.items():
            px = round((48 if name in ("ic_launcher", "ic_launcher_round") else 108) * scale)
            reduce_to(art, px).save(out("android", f"mipmap-{dpi}", f"{name}.png"))
    for name in ("ic_launcher", "ic_launcher_round"):
        with open(out("android", "mipmap-anydpi-v26", f"{name}.xml"), "w", encoding="utf-8") as f:
            f.write(ADAPTIVE)


if __name__ == "__main__":
    for platform in (linux, windows, macos, tray, ios, android):
        platform()
