use super::XmlText;

#[test]
fn entities_and_prefixes_are_resolved() {
    assert_eq!(XmlText::local("x:sheet"), "sheet");
    assert_eq!(XmlText::unescape("a &lt; b &amp;amp; c"), "a < b &amp; c");
    assert_eq!(XmlText::entity("#x17e").as_deref(), Some("ž"));
    assert_eq!(XmlText::entity("#382").as_deref(), Some("ž"));
    assert_eq!(XmlText::entity("bogus"), None);
}
