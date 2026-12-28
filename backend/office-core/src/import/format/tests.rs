use super::{Format, ImportError, Source};
use alloc::string::String;
use alloc::vec::Vec;

/// A package's entry names.
fn names(of: &[&str]) -> Vec<String> {
    of.iter().map(|name| String::from(*name)).collect()
}

#[test]
fn slides_keep_the_index_order_and_leave_strange_targets_out() {
    let index = r#"<p:sldId r:id="b"/><p:sldId r:id="out"/><p:sldId/><p:sldId r:id="a"/>"#;
    let relations = concat!(
        r#"<Relationship Id="a" Target="slides/slide1.xml"/>"#,
        r#"<Relationship Id="b" Target="/ppt/slides/slide2.xml"/>"#,
        r#"<Relationship Id="out" Target="../../slides/x.xml"/>"#
    );
    let pages = Format::Presentation.pages(index, relations).unwrap();
    let seen: Vec<_> = pages
        .iter()
        .map(|page| (page.path.as_str(), page.slide.as_deref()))
        .collect();
    assert_eq!(
        seen,
        [
            ("ppt/slides/slide2.xml", Some("1")),
            ("ppt/slides/slide1.xml", Some("2"))
        ]
    );
    assert_eq!(
        pages[0].relations().as_deref(),
        Some("ppt/slides/_rels/slide2.xml.rels")
    );
}

#[test]
fn a_workbook_without_sheets_is_missing_its_worksheets() {
    assert_eq!(
        Format::Workbook.pages("<workbook/>", ""),
        Err(ImportError::MissingPart("xl/worksheets".into()))
    );
}

#[test]
fn only_plain_names_are_listed() {
    let entries = names(&[
        "word/header2.xml",
        "word/footer1.xml",
        "word/headerX.xml",
        "word/media/../evil.png",
        "word/media/tent.png",
        "word/media/.hidden.png",
    ]);
    assert_eq!(
        Format::Document.listed(&entries),
        ["word/footer1.xml", "word/header2.xml"]
    );
    assert_eq!(
        Format::Document.pictures(&entries),
        [("word/media/tent.png".into(), "tent.png".into())]
    );
}

#[test]
fn a_format_the_importer_does_not_read_is_named() {
    assert_eq!(Source::of("csv"), Ok(Source::Text));
    assert_eq!(
        Source::of("rtf"),
        Err(ImportError::Unsupported("rtf".into()))
    );
}
