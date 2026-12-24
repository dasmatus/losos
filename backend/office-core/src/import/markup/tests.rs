use super::Markup;

#[test]
fn normalization_turns_xml_namespaces_into_html_custom_elements() {
    let xml = concat!(
        "<?xml version=\"1.0\"?><!DOCTYPE w:document>",
        "<w:document xmlns:w=\"urn:example\"><w:p><w:r>",
        "<w:b/><w:t r:id=\"rId7\" r:embed=\"rId8\">Fish &amp; chips</w:t>",
        "</w:r></w:p></w:document>"
    );
    let html = Markup::normalize(xml);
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
