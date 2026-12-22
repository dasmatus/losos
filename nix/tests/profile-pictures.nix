# A picture (picture.png) and a banner (banner.png) for a person in a VM
# test's screenshots: a figure drawn in the palette, and a river at dusk. No
# brand mark and no photo, so neither reads as the logo.
{ pkgs }:

pkgs.runCommand "profile-screens-pictures"
  {
    nativeBuildInputs = [ (pkgs.python3.withPackages (ps: [ ps.pillow ])) ];
  }
  ''
    mkdir -p $out
    python3 - $out/picture.png <<'EOF'
    import sys
    from PIL import Image, ImageDraw
    # A head and shoulders on a blue ground, in the palette's blue, teal
    # and green, drawn at twice the size and scaled down for clean edges.
    S = 2048
    img = Image.new("RGB", (S, S))
    d = ImageDraw.Draw(img)
    for y in range(S):
        t = y / S
        d.line([(0, y), (S, y)], fill=(47 - int(20 * t), 95 + int(20 * t), 158 - int(30 * t)))
    d.ellipse([S * 0.18, S * 0.62, S * 0.82, S * 1.30], fill=(14, 110, 125))
    d.rectangle([S * 0.44, S * 0.50, S * 0.56, S * 0.68], fill=(226, 239, 241))
    d.ellipse([S * 0.32, S * 0.20, S * 0.68, S * 0.60], fill=(226, 239, 241))
    d.chord([S * 0.30, S * 0.16, S * 0.70, S * 0.48], 180, 360, fill=(46, 115, 87))
    img.resize((1024, 1024), Image.LANCZOS).save(sys.argv[1])
    EOF
    python3 - $out/banner.png <<'EOF'
    import sys
    from PIL import Image, ImageDraw
    W, H = 2400, 800
    img = Image.new("RGB", (W, H))
    d = ImageDraw.Draw(img)
    # Sky to river at dusk, in the palette's teal, with the moon up.
    for y in range(H):
        t = y / H
        d.line([(0, y), (W, y)], fill=(14 + int(40 * t), 110 - int(50 * t), 125 - int(30 * t)))
    d.ellipse([1700, 150, 1820, 270], fill=(226, 239, 241))
    # Two hills and the water line.
    d.polygon([(0, 470), (500, 330), (1000, 450), (1500, 360), (2400, 480), (2400, 800), (0, 800)], fill=(10, 46, 52))
    for i in range(9):
        y = 560 + i * 26
        d.line([(0, y), (W, y + 6)], fill=(36 + i * 3, 120 + i * 4, 132 + i * 3), width=3)
    img.save(sys.argv[1])
    EOF
  ''
