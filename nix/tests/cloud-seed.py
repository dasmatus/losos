"""Fill a LosOS Cloud account with a believable set of files.

Folders, documents and pictures, uploaded over WebDAV the way the desktop
client sends them, with modification times spread over the past months so
Recent and Photos have something to sort. The pictures are drawn here
(nix/tests/team_photos.py), so nothing in a screenshot is a stock photo.

    cloud-seed.py BASE LOGIN PASSWORD [CAFILE]

BASE is the server's origin (https://teambox.local), PASSWORD an app
password or the person's LosOS Login password, CAFILE the box's own
certificate when the system does not trust it yet. The files go to
/remote.php/webdav/, the signed-in person's own folder, because the
owner's LosOS Login name (juraj) is not the name of their folder
(notshared).
"""

import base64
import io
import random
import ssl
import sys
import time
import urllib.parse
import urllib.request

from PIL import Image, ImageDraw, ImageFilter

import team_photos

DAY = 86_400


def picture(seed: int, width: int = 4032, height: int = 3024) -> bytes:
    """A landscape: a sky gradient, a sun, layered hills, sometimes a lake."""
    rnd = random.Random(seed)
    skies = [
        ((255, 183, 120), (90, 120, 200)),
        ((250, 220, 170), (120, 170, 230)),
        ((255, 140, 110), (60, 60, 140)),
        ((200, 225, 245), (70, 140, 210)),
        ((240, 200, 210), (110, 110, 180)),
    ]
    low, high = skies[seed % len(skies)]
    img = Image.new("RGB", (width, height))
    draw = ImageDraw.Draw(img)
    for y in range(height):
        f = y / height
        draw.line(
            [(0, y), (width, y)],
            fill=tuple(int(high[i] + (low[i] - high[i]) * f) for i in range(3)),
        )
    sx, sy, sr = rnd.randint(200, width - 200), rnd.randint(150, height // 2), rnd.randint(50, 110)
    draw.ellipse([sx - sr, sy - sr, sx + sr, sy + sr], fill=(255, 240, 200))
    base = rnd.choice([(40, 90, 60), (70, 80, 110), (90, 70, 60), (50, 70, 90)])
    layers = rnd.randint(3, 5)
    for layer in range(layers):
        shade = tuple(min(255, int(c * (0.6 + 0.5 * (layers - layer) / layers))) for c in base)
        top = int(height * (0.45 + 0.1 * layer))
        points = [(0, height)]
        x = 0
        y = top + rnd.randint(-60, 60)
        while x <= width:
            points.append((x, y))
            x += rnd.randint(60, 160)
            y = max(int(height * 0.3), min(height, y + rnd.randint(-70, 70)))
        points.append((width, height))
        draw.polygon(points, fill=shade)
    if rnd.random() < 0.5:
        lake = int(height * 0.8)
        for y in range(lake, height):
            f = (y - lake) / (height - lake)
            draw.line([(0, y), (width, y)], fill=(int(60 + 40 * f), int(110 + 30 * f), int(160 + 20 * f)))
    img = img.filter(ImageFilter.GaussianBlur(1.2))
    # A camera's grain, so the file weighs what a phone's picture does.
    grain = Image.effect_noise((width, height), 24).convert("RGB")
    img = Image.blend(img, grain, 0.1)
    out = io.BytesIO()
    img.save(out, "JPEG", quality=92)
    return out.getvalue()


def document(title: str, lines: list[str], size: int = 0) -> bytes:
    """A text document, filled out to about `size` bytes with numbered
    lines, so its size reads like the real kind of file."""
    body = "\n".join([title, "=" * len(title), "", *lines, ""])
    n = 1
    while len(body) < size:
        body += f"{n:05d}  {lines[n % len(lines)]}\n"
        n += 1
    return body.encode()


def tree(now: float) -> list[tuple[str, bytes | None, float]]:
    """(path, content or None for a folder, mtime)."""
    files: list[tuple[str, bytes | None, float]] = []
    folders = ["Documents", "Documents/Write-ups", "Conventions", "Conventions/Hron Tech Days 2026",
               "Conventions/Bratislava Systems Meetup", "Photos", "Projects", "Projects/Lab shelf", "Music"]
    for folder in folders:
        files.append((folder, None, now))
    files += [
        ("Documents/Price offer Klások.xlsx", document("Price offer: Dielňa Klások", ["Mini-PC 3 x 389", "Spare SSD 3 x 119", "Total 3330 EUR"], 21_400), now - 2 * 3600),
        ("Documents/Requirements from Klások.docx", document("Dielňa Klások: what the office needs", ["Five Windows 11 laptops keep Word and Excel", "Shared folders for the workshop drawings"], 38_200), now - 9 * DAY),
        ("Documents/Technical documentation.pdf", document("Salmon Linux 0.1: technical documentation", ["Install, configure and verify Salmon Linux"], 212_000), now - 1 * DAY),
        ("Documents/Salmon Linux compared.md", document("Salmon Linux compared", ["- Updates itself every night", "- Root is wiped at every boot"], 1_900), now - 3 * DAY),
        ("Documents/old offer.txt", document("Old offer", ["- Two boxes, no edge"], 3_100), now - 90 * DAY),
        ("Documents/offer draft.xlsx", document("Price offer (draft)", ["Mini-PC 3 x 389"], 18_900), now - 30 * DAY),
        ("Documents/Kick-off notes.docx", document("Salmon Linux kick-off", ["Juraj, Eva, Peter, Zuzana, Marek, Ondrej"], 41_800), now - 40 * DAY),
        ("Documents/Write-ups/Kernel choice.md", document("Kernel choice", ["6.18 LTS for the support year"], 4_600), now - 8 * DAY),
        ("Documents/Write-ups/Mesh storage check.md", document("Mesh storage check", ["Three boxes, with and without the edge"], 3_900), now - 6 * DAY),
        ("Projects/Lab shelf/machines.csv", b"machine,cpu,ram,disk\nlab-01,4 cores,16 GB,512 GB\nlab-02,4 cores,8 GB,256 GB\nlab-03,2 cores,8 GB,128 GB\nlab-04,4 cores,16 GB,1 TB\n", now - 5 * DAY),
        ("Projects/Lab shelf/wiring.txt", document("Lab shelf", ["One switch, four machines, one USB hub"], 4_600), now - 5 * DAY),
        ("Projects/Nightly build failed.md", document("Nightly build failed", ["Runner ran out of memory at the kernel step."], 2_300), now - 6 * 3600),
        ("Music/playlist.m3u", b"#EXTM3U\n", now - 90 * DAY),
    ]
    hron = "Conventions/Hron Tech Days 2026"
    for i in range(3):
        files.append((f"{hron}/booth-{i + 1}.jpg", team_photos.booth(i), now - (41 - i) * DAY))
    files.append((f"{hron}/talk-1.jpg", team_photos.talk("Why 6.18 LTS"), now - 41 * DAY))
    files.append((f"{hron}/talk-2.jpg", team_photos.talk("Three boxes, one pool"), now - 41 * DAY))
    files.append(("Conventions/Bratislava Systems Meetup/meetup-1.jpg", team_photos.meetup(), now - 21 * DAY))
    photos = [
        (team_photos.lab_shelf(), 8), (team_photos.team(picture(13)), 41), (team_photos.booth(5), 40),
        (team_photos.talk("Salmon Linux 0.1"), 40), (team_photos.meetup(), 21),
        (picture(13), 70), (picture(14), 85), (picture(15), 100),
    ]
    for i, (jpeg, days) in enumerate(photos):
        files.append((f"Photos/IMG_{2041 + i}.jpg", jpeg, now - days * DAY))
    # A second copy of one picture, the kind of file a person deletes.
    files.append(("Photos/IMG_2043 (2).jpg", photos[2][0], now - 38 * DAY))
    return files


def main() -> None:
    base, login, password = sys.argv[1:4]
    context = ssl.create_default_context(cafile=sys.argv[4]) if len(sys.argv) > 4 else None
    auth = "Basic " + base64.b64encode(f"{login}:{password}".encode()).decode()
    root = f"{base.rstrip('/')}/remote.php/webdav/"

    def send(method: str, path: str, body: bytes | None = None, headers: dict[str, str] | None = None) -> int:
        url = root + urllib.parse.quote(path)
        req = urllib.request.Request(url, data=body, method=method, headers={"Authorization": auth, **(headers or {})})
        try:
            with urllib.request.urlopen(req, context=context) as r:
                return r.status
        except urllib.error.HTTPError as e:
            if method == "MKCOL" and e.code == 405:
                return 405
            raise

    now = time.time()
    for path, content, mtime in tree(now):
        if content is None:
            send("MKCOL", path)
        else:
            send("PUT", path, content, {"X-OC-Mtime": str(int(mtime)), "Content-Type": "application/octet-stream"})
        print(path, flush=True)


if __name__ == "__main__":
    main()
