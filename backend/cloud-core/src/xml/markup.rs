//! Text put into markup.

use super::Name;
use crate::xml::Namespace;
use alloc::format;
use alloc::string::String;

/// The writer's pieces: escaped text and wrapped elements.
pub struct Markup;

impl Markup {
    /// Escape text for an XML element or attribute.
    #[must_use]
    pub fn escape(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for letter in text.chars() {
            match letter {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&apos;"),
                control if u32::from(control) < 0x20 && !matches!(control, '\t' | '\n' | '\r') => {}
                plain => out.push(plain),
            }
        }
        out
    }

    /// `<p:local>inner</p:local>`, with the namespace declared inline when
    /// it has no prefix of ours.
    #[must_use]
    pub fn wrap(name: &Name, inner: &str) -> String {
        let local = &name.local;
        match Namespace::of(&name.ns).map(Namespace::prefix) {
            Some(prefix) if inner.is_empty() => format!("<{prefix}:{local}/>"),
            Some(prefix) => format!("<{prefix}:{local}>{inner}</{prefix}:{local}>"),
            None if name.ns.is_empty() => {
                if inner.is_empty() {
                    format!("<{local}/>")
                } else {
                    format!("<{local}>{inner}</{local}>")
                }
            }
            None => {
                let ns = Self::escape(&name.ns);
                if inner.is_empty() {
                    format!("<x:{local} xmlns:x=\"{ns}\"/>")
                } else {
                    format!("<x:{local} xmlns:x=\"{ns}\">{inner}</x:{local}>")
                }
            }
        }
    }

    /// `<d:href>`, with the address escaped.
    #[must_use]
    pub fn href(address: &str) -> String {
        format!("<d:href>{}</d:href>", Self::escape(address))
    }

    /// A Sabre-style error body, which the clients show the message of.
    #[must_use]
    pub fn error(exception: &str, message: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<d:error xmlns:d="DAV:" xmlns:s="http://sabredav.org/ns"><s:exception>{}</s:exception><s:message>{}</s:message></d:error>"#,
            Self::escape(exception),
            Self::escape(message)
        )
    }
}

#[cfg(test)]
mod tests {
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
}
