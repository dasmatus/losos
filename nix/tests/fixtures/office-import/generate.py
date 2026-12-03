#!/usr/bin/env python3
"""Rebuild the small Office import fixtures checked in next to this file.

The XML is deliberately readable: the import pipeline reads the parts as HTML,
so every structural feature under test is visible in the ZIP entries.
"""

import pathlib
import struct
import zipfile
import zlib

HERE = pathlib.Path(__file__).resolve().parent


def png_chunk(kind: bytes, data: bytes) -> bytes:
    return (
        struct.pack(">I", len(data))
        + kind
        + data
        + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
    )


PNG = (
    b"\x89PNG\r\n\x1a\n"
    + png_chunk(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0))
    + png_chunk(b"IDAT", zlib.compress(b"\x00\xff\x00\x00"))
    + png_chunk(b"IEND", b"")
)

W = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
A = "http://schemas.openxmlformats.org/drawingml/2006/main"
P = "http://schemas.openxmlformats.org/presentationml/2006/main"
S = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
REL = "http://schemas.openxmlformats.org/package/2006/relationships"


def write(name: str, parts: dict[str, str | bytes]) -> None:
    with zipfile.ZipFile(HERE / name, "w", zipfile.ZIP_DEFLATED) as z:
        for part, content in parts.items():
            z.writestr(part, content)


docx = {
    "word/document.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="{W}" xmlns:r="{R}" xmlns:a="{A}">
 <w:body>
  <w:p><w:pPr><w:pStyle w:val="Title"/></w:pPr><w:r><w:t>Trip plan</w:t></w:r></w:p>
  <w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>Days</w:t></w:r></w:p>
  <w:p><w:r><w:rPr><w:b/><w:i/><w:u w:val="single"/><w:strike/><w:highlight w:val="yellow"/></w:rPr><w:t>bold</w:t></w:r><w:r><w:t> camping</w:t></w:r></w:p>
  <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="7"/></w:numPr></w:pPr><w:r><w:t>Tent</w:t></w:r></w:p>
  <w:p><w:pPr><w:numPr><w:ilvl w:val="1"/><w:numId w:val="7"/></w:numPr></w:pPr><w:r><w:t>Pitch it</w:t></w:r></w:p>
  <w:tbl><w:tr><w:tc><w:p><w:r><w:t>Item</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Qty</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:p><w:r><w:t>Tent</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>1</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
  <w:p><w:r><w:t xml:space="preserve">See </w:t></w:r><w:hyperlink r:id="rId5"><w:r><w:t>map</w:t></w:r></w:hyperlink><w:r><w:footnoteReference w:id="1"/></w:r></w:p>
  <w:p><w:r><w:drawing><a:blip r:embed="rId6"/></w:drawing></w:r></w:p>
  <w:p><w:r><w:tab/><w:t>Indented</w:t></w:r></w:p>
  <w:p><w:r><w:br w:type="page"/></w:r></w:p>
  <w:sectPr><w:pgSz w:w="16838" w:h="11906" w:orient="landscape"/></w:sectPr>
 </w:body>
</w:document>''',
    "word/styles.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<w:styles xmlns:w="{W}">
 <w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr></w:style>
 <w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:pPr><w:outlineLvl w:val="1"/></w:pPr></w:style>
</w:styles>''',
    "word/numbering.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<w:numbering xmlns:w="{W}">
 <w:abstractNum w:abstractNumId="0">
  <w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="-"/></w:lvl>
  <w:lvl w:ilvl="1"><w:numFmt w:val="decimal"/><w:lvlText w:val="1."/></w:lvl>
 </w:abstractNum>
 <w:num w:numId="7"><w:abstractNumId w:val="0"/></w:num>
</w:numbering>''',
    "word/_rels/document.xml.rels": f'''<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="{REL}">
 <Relationship Id="rId5" Type="{R}/hyperlink" Target="https://example.org/map" TargetMode="External"/>
 <Relationship Id="rId6" Type="{R}/image" Target="media/tent.png"/>
</Relationships>''',
    "word/footnotes.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<w:footnotes xmlns:w="{W}"><w:footnote w:id="1"><w:p><w:r><w:t>Check the weather</w:t></w:r></w:p></w:footnote></w:footnotes>''',
    "word/header1.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<w:hdr xmlns:w="{W}"><w:p><w:r><w:fldSimple w:instr="PAGE"><w:r><w:t>1</w:t></w:r></w:fldSimple></w:r></w:p></w:hdr>''',
    "word/media/tent.png": PNG,
}
write("Trip.docx", docx)

pptx = {
    "ppt/presentation.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<p:presentation xmlns:p="{P}" xmlns:r="{R}">
 <p:sldIdLst>
  <p:sldId id="258" r:id="rId9"/><p:sldId id="256" r:id="rId7"/><p:sldId id="257" r:id="rId8"/>
 </p:sldIdLst>
</p:presentation>''',
    "ppt/_rels/presentation.xml.rels": f'''<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="{REL}">
 <Relationship Id="rId7" Type="{R}/slide" Target="slides/slide1.xml"/>
 <Relationship Id="rId8" Type="{R}/slide" Target="slides/slide2.xml"/>
 <Relationship Id="rId9" Type="{R}/slide" Target="slides/slide3.xml"/>
 <Relationship Id="rId10" Type="{R}/slideLayout" Target="slideLayouts/slideLayout1.xml"/>
</Relationships>''',
    "ppt/slides/slide1.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<p:sld xmlns:p="{P}" xmlns:a="{A}"><p:cSld><p:spTree>
 <p:sp><p:nvSpPr><p:cNvPr name="Title 1"/><p:nvPr><p:ph type="ctrTitle"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>Kickoff</a:t></a:r></a:p></p:txBody></p:sp>
 <p:sp><p:nvSpPr><p:cNvPr name="Content 2"/><p:nvPr><p:ph type="body"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:pPr><a:buChar char="•"/></a:pPr><a:r><a:t>Agenda</a:t></a:r></a:p><a:p><a:pPr><a:buChar char="•"/></a:pPr><a:r><a:t>Gear</a:t></a:r></a:p></p:txBody></p:sp>
</p:spTree></p:cSld></p:sld>''',
    "ppt/slides/slide2.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<p:sld xmlns:p="{P}" xmlns:a="{A}"><p:cSld><p:spTree>
 <p:sp><p:nvSpPr><p:cNvPr name="Title 1"/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>Route</a:t></a:r></a:p></p:txBody></p:sp>
 <p:sp><p:nvSpPr><p:cNvPr name="Left"/><p:nvPr><p:ph type="body"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:pPr><a:buAutoNum type="arabicPeriod"/></a:pPr><a:r><a:t>Pack</a:t></a:r></a:p></p:txBody></p:sp>
</p:spTree></p:cSld></p:sld>''',
    "ppt/slides/slide3.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<p:sld xmlns:p="{P}" xmlns:a="{A}" xmlns:r="{R}"><p:cSld><p:spTree>
 <p:sp><p:nvSpPr><p:cNvPr name="Title 1"/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>Camp</a:t></a:r></a:p></p:txBody></p:sp>
 <p:pic><p:nvPicPr><p:cNvPr name="Tent"/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/></p:blipFill></p:pic>
 <a:tbl><a:tr><a:tc><a:txBody><a:p><a:r><a:t>Day</a:t></a:r></a:p></a:txBody></a:tc><a:tc><a:txBody><a:p><a:r><a:t>Plan</a:t></a:r></a:p></a:txBody></a:tc></a:tr></a:tbl>
</p:spTree></p:cSld></p:sld>''',
    "ppt/slides/_rels/slide1.xml.rels": f'''<Relationships xmlns="{REL}"><Relationship Id="rId3" Type="{R}/notesSlide" Target="../notesSlides/notesSlide1.xml"/></Relationships>''',
    "ppt/slides/_rels/slide2.xml.rels": f'''<Relationships xmlns="{REL}"><Relationship Id="rId3" Type="{R}/notesSlide" Target="../notesSlides/notesSlide2.xml"/></Relationships>''',
    "ppt/slides/_rels/slide3.xml.rels": f'''<Relationships xmlns="{REL}"><Relationship Id="rId2" Type="{R}/image" Target="../media/hero.png"/><Relationship Id="rId3" Type="{R}/notesSlide" Target="../notesSlides/notesSlide3.xml"/></Relationships>''',
    "ppt/notesSlides/notesSlide1.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<p:notes xmlns:p="{P}" xmlns:a="{A}"><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Welcome everyone</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:notes>''',
    "ppt/notesSlides/notesSlide2.xml": f'''<p:notes xmlns:p="{P}" xmlns:a="{A}"><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Describe the route</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:notes>''',
    "ppt/notesSlides/notesSlide3.xml": f'''<p:notes xmlns:p="{P}" xmlns:a="{A}"><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Remember the tent pegs</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:notes>''',
    "ppt/slideLayouts/slideLayout1.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<p:sldLayout xmlns:p="{P}" type="title" preserving="1"><p:cSld name="Title Slide"/></p:sldLayout>''',
    "ppt/slideLayouts/slideLayout2.xml": f'''<p:sldLayout xmlns:p="{P}" type="obj" preserving="1"><p:cSld name="Title and Content"/></p:sldLayout>''',
    "ppt/slideMasters/slideMaster1.xml": f'''<p:sldMaster xmlns:p="{P}"><p:cSld/></p:sldMaster>''',
    "ppt/charts/chart1.xml": f'''<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart/></c:chartSpace>''',
    "ppt/media/hero.png": PNG,
}
write("Trip.pptx", pptx)

xlsx = {
    "xl/workbook.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<workbook xmlns="{S}" xmlns:r="{R}"><sheets>
 <sheet name="Budget" sheetId="1" r:id="rId1"/><sheet name="Trip" sheetId="2" r:id="rId2"/>
</sheets></workbook>''',
    "xl/_rels/workbook.xml.rels": f'''<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="{REL}">
 <Relationship Id="rId1" Type="{R}/worksheet" Target="worksheets/sheet1.xml"/>
 <Relationship Id="rId2" Type="{R}/worksheet" Target="worksheets/sheet2.xml"/>
</Relationships>''',
    "xl/sharedStrings.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<sst xmlns="{S}" count="5" uniqueCount="5"><si><t>Tent</t></si><si><t>Map</t></si><si><t>Food</t></si><si><t>Budget</t></si><si><t>Days</t></si></sst>''',
    "xl/styles.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<styleSheet xmlns="{S}"><fonts count="2"><font/><font><b/></font></fonts><cellXfs count="2"><xf/><xf fontId="1"/></cellXfs></styleSheet>''',
    "xl/worksheets/sheet1.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<worksheet xmlns="{S}"><sheetData>
 <row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1"><v>120</v></c></row>
 <row r="2"><c r="A2" t="s"><v>1</v></c><c r="B2"><v>30</v></c></row>
 <row r="3"><c r="A3" t="s"><v>2</v></c><c r="B3"><v>20</v></c></row>
 <row r="4"><c r="A4" t="s"><v>3</v></c><c r="B4"><f>SUM(B2:B3)</f><v>50</v></c></row>
 <row r="5"><c r="A5" t="inlineStr"><is><t>Free</t></is></c><c r="B5" t="b"><v>1</v></c></row>
</sheetData></worksheet>''',
    "xl/worksheets/sheet2.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<worksheet xmlns="{S}"><sheetData><row r="1"><c r="A1" t="s"><v>4</v></c><c r="B1"><v>3</v></c></row></sheetData><mergeCells><mergeCell ref="A1:B1"/></mergeCells></worksheet>''',
    "xl/media/budget.png": PNG,
}
write("Trip.xlsx", xlsx)

OFFICE = "urn:oasis:names:tc:opendocument:xmlns:office:1.0"
TEXT = "urn:oasis:names:tc:opendocument:xmlns:text:1.0"
TABLE = "urn:oasis:names:tc:opendocument:xmlns:table:1.0"
DRAW = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
XLINK = "http://www.w3.org/1999/xlink"
MANIFEST = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"

odt = {
    "content.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="{OFFICE}" xmlns:text="{TEXT}" xmlns:table="{TABLE}" xmlns:draw="{DRAW}" xmlns:xlink="{XLINK}"><office:body><office:text>
 <text:h text:outline-level="1">Trip plan</text:h>
 <text:h text:outline-level="2">Days</text:h>
 <text:p><text:span text:style-name="Strong">bold</text:span> camping</text:p>
 <text:list><text:list-item><text:p>Tent</text:p></text:list-item><text:list-item><text:list><text:list-item><text:p>Pitch it</text:p></text:list-item></text:list></text:list-item></text:list>
 <table:table table:name="Budget"><table:table-row><table:table-cell><text:p>Item</text:p></table:table-cell><table:table-cell><text:p>Qty</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell><text:p>Tent</text:p></table:table-cell><table:table-cell><text:p>1</text:p></table:table-cell></table:table-row></table:table>
 <text:p><text:a xlink:href="https://example.org/map">map</text:a><text:note text:note-class="footnote"><text:note-body><text:p>Check the weather</text:p></text:note-body></text:note></text:p>
 <draw:frame draw:name="tent"><draw:image xlink:href="Pictures/tent.png"/></draw:frame>
</office:text></office:body></office:document-content>''',
    "styles.xml": f'''<office:document-styles xmlns:office="{OFFICE}" xmlns:text="{TEXT}"><office:styles><style:style xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" style:name="Strong"><style:text-properties fo:font-weight="bold" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"/></style:style></office:styles></office:document-styles>''',
    "meta.xml": f'''<office:document-meta xmlns:office="{OFFICE}" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0"><office:meta><meta:generator>LosOS fixture</meta:generator></office:meta></office:document-meta>''',
    "META-INF/manifest.xml": f'''<manifest:manifest xmlns:manifest="{MANIFEST}"><manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.text"/><manifest:file-entry manifest:full-path="Pictures/tent.png" manifest:media-type="image/png"/></manifest:manifest>''',
    "Pictures/tent.png": PNG,
}
write("Trip.odt", odt)

ods = {
    "content.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="{OFFICE}" xmlns:text="{TEXT}" xmlns:table="{TABLE}"><office:body><office:spreadsheet>
 <table:table table:name="Budget"><table:table-row><table:table-cell><text:p>Tent</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="120"><text:p>120</text:p></table:table-cell></table:table-row></table:table>
 <table:table table:name="Trip"><table:table-row><table:table-cell><text:p>Days</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="3"><text:p>3</text:p></table:table-cell></table:table-row></table:table>
</office:spreadsheet></office:body></office:document-content>''',
    "styles.xml": odt["styles.xml"],
    "meta.xml": odt["meta.xml"],
    "META-INF/manifest.xml": odt["META-INF/manifest.xml"],
}
write("Trip.ods", ods)

odp = {
    "content.xml": f'''<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="{OFFICE}" xmlns:text="{TEXT}" xmlns:draw="{DRAW}" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" xmlns:xlink="{XLINK}"><office:body><office:presentation>
 <draw:page draw:name="Kickoff"><draw:frame presentation:class="title"><text:p>Kickoff</text:p></draw:frame><draw:frame presentation:class="notes"><text:p>Welcome everyone</text:p></draw:frame></draw:page>
 <draw:page draw:name="Route"><draw:frame presentation:class="title"><text:p>Route</text:p></draw:frame><draw:frame presentation:class="notes"><text:p>Describe the route</text:p></draw:frame></draw:page>
 <draw:page draw:name="Camp"><draw:frame presentation:class="title"><text:p>Camp</text:p></draw:frame><draw:frame draw:name="hero"><draw:image xlink:href="Pictures/tent.png"/></draw:frame><draw:frame presentation:class="notes"><text:p>Remember the tent pegs</text:p></draw:frame></draw:page>
</office:presentation></office:body></office:document-content>''',
    "styles.xml": odt["styles.xml"],
    "meta.xml": odt["meta.xml"],
    "META-INF/manifest.xml": odt["META-INF/manifest.xml"],
    "Pictures/tent.png": PNG,
}
write("Trip.odp", odp)

odg = {
    "content.xml": odp["content.xml"],
    "styles.xml": odt["styles.xml"],
    "meta.xml": odt["meta.xml"],
    "META-INF/manifest.xml": odt["META-INF/manifest.xml"],
    "Pictures/tent.png": PNG,
}
write("Trip.odg", odg)

print(f"wrote {len(list(HERE.glob('*.doc*')))} Office fixtures")
