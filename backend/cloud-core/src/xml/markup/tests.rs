use super::*;

#[test]
fn text_is_escaped_and_control_characters_dropped() {
    assert_eq!(Markup::escape("a<b&\"c\u{1}"), "a&lt;b&amp;&quot;c");
    assert_eq!(Markup::escape("it's\t>\n"), "it&apos;s\t&gt;\n");
}

#[test]
fn a_foreign_namespace_is_declared_where_it_stands() {
    let ours = Namespace::Dav.name("getetag");
    assert_eq!(Markup::wrap(&ours, ""), "<d:getetag/>");
    assert_eq!(Markup::wrap(&ours, "1"), "<d:getetag>1</d:getetag>");
    let none = Name::new("", "odd");
    assert_eq!(Markup::wrap(&none, ""), "<odd/>");
    assert_eq!(Markup::wrap(&none, "1"), "<odd>1</odd>");
    let foreign = Name::new("urn:x", "odd");
    assert_eq!(Markup::wrap(&foreign, ""), r#"<x:odd xmlns:x="urn:x"/>"#);
    assert_eq!(
        Markup::wrap(&foreign, "1"),
        r#"<x:odd xmlns:x="urn:x">1</x:odd>"#
    );
}
