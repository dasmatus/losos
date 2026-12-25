use super::Markup;
use alloc::string::String;
use alloc::vec::Vec;

#[test]
fn xml_loses_its_tags_but_keeps_words_whole() {
    let docx = r#"<w:document><w:body><w:p><w:r><w:t>Hel</w:t></w:r><w:r><w:t xml:space="preserve">lo &amp; tax</w:t></w:r></w:p><w:p><w:r><w:t>Second</w:t></w:r></w:p></w:body></w:document>"#;
    assert_eq!(Markup::text(docx).trim(), "Hello & tax\nSecond");
    let html = "<html><head><style>p{}</style><script>var x = 1 < 2;</script></head><body><p>Caf&#233; &lt;3</p><td>a</td><td>b</td></body></html>";
    assert_eq!(
        Markup::text(html).split_whitespace().collect::<Vec<_>>(),
        ["Café", "<3", "a", "b"]
    );
}

#[test]
fn broken_entities_stay_as_written() {
    let mut out = String::new();
    Markup::decode_into(&mut out, "fish & chips &bogus; &#x41;");
    assert_eq!(out, "fish & chips &bogus; A");
}
