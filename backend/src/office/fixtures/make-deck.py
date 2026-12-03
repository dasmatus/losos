# Makes deck.pptx, the PowerPoint fixture for the import tests: four slides,
# a title slide with notes, two bullet slides with pictures and one slide that
# is only a picture. Needs python-pptx and Pillow:  python3 make-deck.py deck.pptx
# After changing it, refresh admin-ui/app/tests/fixtures/office/deck.html with
# the prepared HTML the backend makes from it.
from pptx import Presentation
from pptx.util import Inches
from PIL import Image, ImageDraw
import io, sys
prs = Presentation()
def img(color, label):
    im = Image.new("RGB", (320, 200), color); d = ImageDraw.Draw(im); d.text((20, 90), label, fill="white")
    b = io.BytesIO(); im.save(b, "PNG"); b.seek(0); return b
s = prs.slides.add_slide(prs.slide_layouts[0])
s.shapes.title.text = "Udalosti zo života itakov IV"
s.placeholders[1].text = "Ostrava, 2026"
s.notes_slide.notes_text_frame.text = "Úvod"
for i, (c, t) in enumerate([("#336699", "Mapa"), ("#993333", "Tábor")], start=2):
    s = prs.slides.add_slide(prs.slide_layouts[1])
    s.shapes.title.text = f"Kapitola {i}: {t}"
    tf = s.placeholders[1].text_frame
    tf.text = "Prvý bod"; p = tf.add_paragraph(); p.text = "Druhý bod & <iné>"; p.level = 1
    s.shapes.add_picture(img(c, t), Inches(5), Inches(4), Inches(3))
s = prs.slides.add_slide(prs.slide_layouts[6]); s.shapes.add_picture(img("#228822", "Koniec"), Inches(1), Inches(1))
prs.save(sys.argv[1])
