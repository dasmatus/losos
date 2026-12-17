use super::*;
use crate::office::store::DirStore;
use std::io::{Cursor, Write};
mod imports;
mod limits;

fn package(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in entries {
        zip.start_file(*name, opts).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn prepared(name: &str, entries: &[(&str, &[u8])]) -> String {
    prepare_office_import(name, &package(entries)).unwrap().html
}

#[test]
fn normalization_turns_xml_namespaces_into_html_custom_elements() {
    let xml = concat!(
        "<?xml version=\"1.0\"?><!DOCTYPE w:document>",
        "<w:document xmlns:w=\"urn:example\"><w:p><w:r>",
        "<w:b/><w:t r:id=\"rId7\" r:embed=\"rId8\">Fish &amp; chips</w:t>",
        "</w:r></w:p></w:document>"
    );
    let html = normalize_xml(xml);
    assert!(html.contains("<w-document"), "{html}");
    assert!(html.contains("<w-p>"), "{html}");
    assert!(html.contains("<w-b></w-b>"), "{html}");
    assert!(html.contains("data-r-id=\"rId7\""), "{html}");
    assert!(html.contains("data-r-embed=\"rId8\""), "{html}");
    assert!(html.contains("Fish &amp; chips"), "{html}");
    assert!(!html.contains("<?xml"), "{html}");
    assert!(!html.contains("DOCTYPE"), "{html}");
    assert!(!html.contains("<w:b/>"), "{html}");
}

#[test]
fn docx_parts_are_selected_before_notes_and_headers() {
    let html = prepared(
        "Trip.docx",
        &[
            (
                "word/document.xml",
                b"<w:document><w:t>Trip</w:t></w:document>",
            ),
            ("word/styles.xml", b"<w:styles/>"),
            ("word/numbering.xml", b"<w:numbering/>"),
            ("word/_rels/document.xml.rels", b"<Relationships/>"),
            ("word/footnotes.xml", b"<w:footnotes/>"),
            ("word/header2.xml", b"<w:hdr>Header</w:hdr>"),
            ("word/media/tent.png", b"\x89PNG"),
        ],
    );
    let order = [
        "data-losos-part=\"word/styles.xml\"",
        "data-losos-part=\"word/numbering.xml\"",
        "data-losos-part=\"word/_rels/document.xml.rels\"",
        "data-losos-part=\"word/document.xml\"",
        "data-losos-part=\"word/footnotes.xml\"",
        "data-losos-part=\"word/header2.xml\"",
        "data-losos-media=\"word/media/tent.png\"",
    ];
    let mut last = 0;
    for part in order {
        let at = html
            .find(part)
            .unwrap_or_else(|| panic!("missing {part}: {html}"));
        assert!(at > last, "{part} came too early: {html}");
        last = at;
    }
    assert!(html.contains("<w-t>Trip</w-t>"), "{html}");
    assert!(html.contains("data-mime=\"image/png\""), "{html}");
}

#[test]
fn xlsx_sheets_follow_workbook_order_and_keep_shared_strings() {
    let workbook = concat!(
        "<workbook><sheets>",
        "<sheet name=\"Budget\" sheetId=\"1\" r:id=\"rId7\"/>",
        "<sheet name=\"Trip\" sheetId=\"2\" r:id=\"rId3\"/>",
        "</sheets></workbook>"
    );
    let rels = concat!(
        "<Relationships>",
        "<Relationship Id=\"rId7\" Target=\"worksheets/sheet2.xml\"/>",
        "<Relationship Id=\"rId3\" Target=\"worksheets/sheet1.xml\"/>",
        "</Relationships>"
    );
    let html = prepared(
        "Trip.xlsx",
        &[
            ("xl/workbook.xml", workbook.as_bytes()),
            ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
            ("xl/sharedStrings.xml", b"<sst><si><t>Tent</t></si></sst>"),
            ("xl/styles.xml", b"<styleSheet/>"),
            (
                "xl/worksheets/sheet1.xml",
                b"<worksheet><c r=\"A1\">1</c></worksheet>",
            ),
            (
                "xl/worksheets/sheet2.xml",
                b"<worksheet><c r=\"A1\">2</c></worksheet>",
            ),
        ],
    );
    let budget = html.find("data-losos-sheet=\"Budget\"").unwrap();
    let trip = html.find("data-losos-sheet=\"Trip\"").unwrap();
    assert!(budget < trip, "{html}");
    assert!(
        html.contains("data-losos-part=\"xl/sharedStrings.xml\""),
        "{html}"
    );
    assert!(
        html.contains("data-losos-part=\"xl/worksheets/sheet2.xml\""),
        "{html}"
    );
}

#[test]
fn pptx_slides_follow_presentation_order_not_filename_order() {
    let presentation = concat!(
        "<p:presentation><p:sldIdLst>",
        "<p:sldId id=\"256\" r:id=\"rId9\"/>",
        "<p:sldId id=\"257\" r:id=\"rId2\"/>",
        "<p:sldId id=\"258\" r:id=\"rId5\"/>",
        "</p:sldIdLst></p:presentation>"
    );
    let rels = concat!(
        "<Relationships>",
        "<Relationship Id=\"rId9\" Target=\"slides/slide3.xml\"/>",
        "<Relationship Id=\"rId2\" Target=\"slides/slide1.xml\"/>",
        "<Relationship Id=\"rId5\" Target=\"slides/slide2.xml\"/>",
        "</Relationships>"
    );
    let html = prepared(
        "Trip.pptx",
        &[
            ("ppt/presentation.xml", presentation.as_bytes()),
            ("ppt/_rels/presentation.xml.rels", rels.as_bytes()),
            ("ppt/slides/slide1.xml", b"<p:sld><a:t>One</a:t></p:sld>"),
            ("ppt/slides/slide2.xml", b"<p:sld><a:t>Two</a:t></p:sld>"),
            ("ppt/slides/slide3.xml", b"<p:sld><a:t>Three</a:t></p:sld>"),
            (
                "ppt/notesSlides/notesSlide1.xml",
                b"<p:notes><a:t>Note</a:t></p:notes>",
            ),
            ("ppt/slideLayouts/slideLayout1.xml", b"<p:sldLayout/>"),
            ("ppt/media/hero.jpg", b"jpeg"),
        ],
    );
    let parts = [
        "data-losos-part=\"ppt/slides/slide3.xml\"",
        "data-losos-part=\"ppt/slides/slide1.xml\"",
        "data-losos-part=\"ppt/slides/slide2.xml\"",
    ];
    let mut last = 0;
    for part in parts {
        let at = html
            .find(part)
            .unwrap_or_else(|| panic!("missing {part}: {html}"));
        assert!(at > last, "{part} came too early: {html}");
        last = at;
    }
    assert!(
        html.contains("data-losos-part=\"ppt/notesSlides/notesSlide1.xml\""),
        "{html}"
    );
    assert!(
        html.contains("data-losos-media=\"ppt/media/hero.jpg\""),
        "{html}"
    );
}

#[test]
fn odf_parts_and_pictures_are_selected() {
    let html = prepared(
        "Trip.odt",
        &[
            (
                "content.xml",
                b"<office:text><text:p>Trip</text:p></office:text>",
            ),
            ("styles.xml", b"<office:styles/>"),
            ("meta.xml", b"<office:meta/>"),
            ("META-INF/manifest.xml", b"<manifest:manifest/>"),
            ("Pictures/tent.png", b"\x89PNG"),
        ],
    );
    assert!(html.contains("data-losos-part=\"content.xml\""), "{html}");
    assert!(html.contains("data-losos-part=\"styles.xml\""), "{html}");
    assert!(
        html.contains("data-losos-media=\"Pictures/tent.png\""),
        "{html}"
    );
}
