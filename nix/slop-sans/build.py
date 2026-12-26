"""Slop Sans at the weights the web UI uses: build.py SlopSans.ttf InterVariable.ttf WEIGHT OUT.

The upstream release has one weight, and a browser draws no bold of its own
from a colour font. Medium and semibold take their outlines from the same
Inter it was made from. The features ss01 to ss03, which score a whole passage
and never draw anything, are left out: they are half the file.
"""

import sys

from fontTools import subset
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont


def underlining_only(path):
    """The release without its scoring features, every character kept."""
    options = subset.Options()
    options.layout_features = ["calt", "kern", "mark", "mkmk"]
    options.name_IDs = ["*"]
    options.notdef_outline = True
    options.glyph_names = True
    font = TTFont(path, recalcTimestamp=False)
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=font.getBestCmap())
    subsetter.subset(font)
    return font


def redraw(font, name, source, scale=1):
    """Draw `name` as `source` (a font's glyph set) has it, stretched sideways."""
    recording = DecomposingRecordingPen(source)
    source[name].draw(recording)
    pen = TTGlyphPen(None)
    recording.replay(TransformPen(pen, (scale, 0, 0, 1, 0, 0)))
    glyph = pen.glyph()
    font["glyf"][name] = glyph
    glyph.recalcBounds(font["glyf"])
    return getattr(glyph, "xMin", 0)


def thicken(font, inter, weight):
    """Give every letter Inter's outline at `weight`, and its underline that width."""
    drawn = instantiateVariableFont(TTFont(inter), {"wght": weight, "opsz": 14})
    letters, own = drawn.getGlyphSet(), font.getGlyphSet()
    widths = font["hmtx"]
    missing = [n for n in font.getBestCmap().values() if n not in letters]
    if missing:
        raise SystemExit(f"Inter has no {missing[:9]}: the two releases drifted apart")
    for name in font.getGlyphOrder():
        if name in letters:
            before, after = widths[name][0], letters[name].width
            widths[name] = (after, redraw(font, name, letters))
            line, flag = name + ".line", name + ".flag"
            if line in widths.metrics:
                widths[line] = (after, redraw(font, line, own, after / before))
                font["glyf"][flag].recalcBounds(font["glyf"])
                widths[flag] = (after, font["glyf"][flag].xMin)
    font["OS/2"].usWeightClass = weight


def main():
    release, inter, weight, out = sys.argv[1:]
    font = underlining_only(release)
    if int(weight) != font["OS/2"].usWeightClass:
        thicken(font, inter, int(weight))
    font.flavor = "woff2"
    font.save(out)


if __name__ == "__main__":
    main()
