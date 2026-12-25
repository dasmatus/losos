use super::XmlEscape;

#[test]
fn markup_is_escaped_and_control_characters_dropped() {
    assert_eq!(
        XmlEscape::text("a<b & \"c\"\u{1}\n"),
        "a&lt;b &amp; &quot;c&quot;\n"
    );
    assert_eq!(XmlEscape::number(-5.0), "-5");
    assert_eq!(XmlEscape::number(0.5), "0.5");
}
