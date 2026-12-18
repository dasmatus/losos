# Stand-ins for GIPHY and Tenor in the GIF screenshot test (nix/tests/
# chat-gifs.nix): a test box has no internet and no GIPHY key, and GIPHY's
# own pictures are not ours to put in a repository. Drawn here, in the
# palette, each a word a team sends while it works. Writes into argv[1]:
#   media/<id>/200.webp, media/<id>/200w.webp   the pictures
#   trending.json, search.json                  GIPHY's answer shape
#   embed.html, tenor.webp                      Tenor's embed page
import json
import os
import sys
from PIL import Image, ImageDraw, ImageFont

out = sys.argv[1]
font = ImageFont.truetype(sys.argv[2], 44)
GIFS = [
    ("SalmonShipIt01", "ship it", (14, 110, 125)),
    ("SalmonCiGreen02", "CI is green", (46, 115, 87)),
    ("SalmonMerge03", "merge conflict", (176, 74, 58)),
    ("SalmonReview04", "LGTM", (47, 95, 158)),
    ("SalmonFriday05", "deploy on Friday?", (120, 72, 140)),
    ("SalmonCoffee06", "more coffee", (130, 92, 40)),
    ("SalmonRebase07", "never rebase", (60, 60, 70)),
    ("SalmonWorks08", "works on my box", (14, 90, 110)),
]


def draw(word, colour, size):
    width, height = size
    img = Image.new("RGB", size)
    paint = ImageDraw.Draw(img)
    for row in range(height):
        shade = row / height
        paint.line([(0, row), (width, row)], fill=tuple(int(c * (1 - 0.35 * shade)) for c in colour))
    # A salmon, as an ellipse and a tail, leaping through the frame.
    paint.ellipse([width * 0.12, height * 0.18, width * 0.62, height * 0.48], fill=(244, 140, 110))
    paint.polygon([(width * 0.60, height * 0.33), (width * 0.78, height * 0.18), (width * 0.78, height * 0.48)], fill=(244, 140, 110))
    paint.ellipse([width * 0.18, height * 0.27, width * 0.22, height * 0.32], fill=(20, 20, 20))
    box = paint.textbbox((0, 0), word, font=font)
    paint.text(((width - box[2]) / 2 + 2, height * 0.66 + 2), word, font=font, fill=(0, 0, 0))
    paint.text(((width - box[2]) / 2, height * 0.66), word, font=font, fill=(255, 255, 255))
    return img


def item(gif_id, word, colour):
    os.makedirs(f"{out}/media/{gif_id}", exist_ok=True)
    draw(word, colour, (400, 300)).save(f"{out}/media/{gif_id}/200.webp", "WEBP")
    draw(word, colour, (400, 300)).resize((200, 150)).save(f"{out}/media/{gif_id}/200w.webp", "WEBP")
    rendition = {"webp": f"https://media1.giphy.com/media/{gif_id}/200w.webp", "url": f"https://media1.giphy.com/media/{gif_id}/200w.webp", "width": "200", "height": "150"}
    return {"id": gif_id, "title": word, "username": "salmonlinux", "user": {"display_name": "Salmon Linux"}, "images": {"fixed_width": rendition}}


answer = {"data": [item(*gif) for gif in GIFS], "pagination": {"count": len(GIFS), "offset": 0}, "meta": {"status": 200}}
with open(f"{out}/trending.json", "w") as f:
    json.dump(answer, f)
with open(f"{out}/search.json", "w") as f:
    json.dump({**answer, "data": answer["data"][:4]}, f)
draw("Tenor: dobrá práca", (47, 95, 158), (480, 360)).save(f"{out}/tenor.webp", "WEBP")
with open(f"{out}/embed.html", "w") as f:
    f.write('<!doctype html><title>Tenor</title><body style="margin:0;background:#000">'
            '<img src="/tenor.webp" alt="" style="width:100%;height:100%;object-fit:cover"></body>')
