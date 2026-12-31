use super::Kind;

#[test]
fn kinds_by_name() {
    assert_eq!(Kind::of("notes.MD"), Kind::Plain);
    assert_eq!(Kind::of("Report.docx"), Kind::Docx);
    assert_eq!(Kind::of("budget.ods"), Kind::Odf);
    assert_eq!(Kind::of("scan.pdf"), Kind::Pdf);
    assert_eq!(Kind::of("holiday.JPG"), Kind::Skip);
    assert_eq!(Kind::of("Makefile"), Kind::Sniff);
    assert_eq!(Kind::of(".bashrc"), Kind::Sniff);
    assert_eq!(Kind::of("data.weird"), Kind::Sniff);
}

#[test]
fn slides_are_read_by_number() {
    let names = [
        "ppt/slides/slide10.xml",
        "ppt/slides/slide2.xml",
        "ppt/slides/_rels/slide2.xml.rels",
        "ppt/presentation.xml",
    ];
    assert_eq!(
        Kind::Pptx.members(names.into_iter()),
        ["ppt/slides/slide2.xml", "ppt/slides/slide10.xml"]
    );
    assert_eq!(Kind::Odf.members(names.into_iter()), ["content.xml"]);
}

#[test]
fn packed_documents_have_a_kind_of_their_own() {
    for name in ["Plan.canvasx", "a.paperx", "b.SLIDESX", "c.tmpltx"] {
        assert_eq!(Kind::of(name), Kind::Packed, "{name}");
    }
}
