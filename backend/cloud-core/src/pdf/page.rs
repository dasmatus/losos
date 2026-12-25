//! The HTML the PDF maker lays out: the document as it was rendered for a
//! paged layout, on the page its front matter sets up (`page: { size,
//! orientation, margin }`, as the editor's `page.ts` reads it), with its
//! pictures inside.

use super::Pictures;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

/// Paper sizes in millimetres, portrait, as the editor offers them.
enum Size {
    A4,
    A5,
    Letter,
    Legal,
}

impl Size {
    fn named(name: &str) -> Size {
        match name.to_ascii_lowercase().as_str() {
            "a5" => Size::A5,
            "letter" => Size::Letter,
            "legal" => Size::Legal,
            _ => Size::A4,
        }
    }

    fn mm(&self) -> (f32, f32) {
        match self {
            Size::A4 => (210.0, 297.0),
            Size::A5 => (148.0, 210.0),
            Size::Letter => (215.9, 279.4),
            Size::Legal => (215.9, 355.6),
        }
    }

    /// The page rule for the front matter's `page`.
    fn rule(props: Option<&Value>) -> String {
        let page = props.and_then(|p| p.get("page"));
        let field = |key: &str| page.and_then(|p| p.get(key)).and_then(Value::as_str);
        let (width, height) = Size::named(field("size").unwrap_or("A4")).mm();
        let (width, height) = match field("orientation") {
            Some(turn) if turn.eq_ignore_ascii_case("landscape") => (height, width),
            _ => (width, height),
        };
        let margin = match field("margin").map(str::to_ascii_lowercase).as_deref() {
            Some("narrow") => 12.7,
            Some("wide") => 38.1,
            _ => 25.4,
        };
        format!("@page {{ size: {width}mm {height}mm; margin: {margin}mm; }}")
    }
}

/// A document laid out as one page of HTML.
#[derive(Debug, Clone, Copy)]
pub struct Page<'a> {
    /// The front matter.
    pub properties: Option<&'a Value>,
    /// The document's body, rendered.
    pub body: &'a str,
    /// The file's name without its extension, the title when it has none.
    pub stem: &'a str,
    /// The sheet for a paged layout.
    pub css: &'a str,
}

impl Page<'_> {
    /// Text for an HTML attribute or the title.
    fn escape(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }

    /// The whole page: language and title from the front matter, the page
    /// setup, the sheet and the body.
    pub fn html(&self, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> String {
        let props = self.properties;
        let text = |key: &str| props.and_then(|p| p.get(key)).and_then(Value::as_str);
        let lang = text("lang").unwrap_or("en");
        let title = text("title").unwrap_or(self.stem);
        let body = Pictures { read, used: 0 }.inline(self.body);
        format!(
            "<!DOCTYPE html><html lang=\"{}\"><head><meta charset=\"utf-8\"><title>{}</title>\
         <style>{}\n{}</style></head><body>{body}</body></html>",
            Self::escape(lang),
            Self::escape(title),
            self.css,
            Size::rule(props),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Page;
    use alloc::string::String;
    use serde_json::{json, Value};

    fn html(properties: &Value) -> String {
        Page {
            properties: Some(properties),
            body: "<p>Hi</p>",
            stem: "Plan",
            css: "p{}",
        }
        .html(&mut |_| None)
    }

    #[test]
    fn the_page_follows_the_front_matter() {
        let page = html(&json!({"page": {
            "size": "A5", "orientation": "landscape", "margin": "narrow"
        }}));
        assert!(
            page.contains("p{}\n@page { size: 210mm 148mm; margin: 12.7mm; }"),
            "{page}"
        );
        assert!(page.contains("<title>Plan</title>"), "{page}");
        assert!(page.contains("<body><p>Hi</p></body>"), "{page}");
    }

    #[test]
    fn the_language_and_title_are_escaped() {
        let page = html(&json!({"lang": "sk", "title": "Práca <1>"}));
        assert!(page.contains("<html lang=\"sk\">"), "{page}");
        assert!(page.contains("<title>Práca &lt;1&gt;</title>"), "{page}");
        assert!(page.contains("@page { size: 210mm 297mm; margin: 25.4mm; }"));
    }
}
