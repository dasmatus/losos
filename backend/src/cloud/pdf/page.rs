//! The HTML `WeasyPrint` lays out: the document as losos-mdx wrote it for a
//! paged layout, in `print.css`, on the page its front matter sets up
//! (`page: { size, orientation, margin }`, as the editor's `page.ts` reads
//! it), with its pictures inside.

use losos_mdx::Rendered;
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
        let field = |k: &str| page.and_then(|p| p.get(k)).and_then(Value::as_str);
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

/// A document laid out as one page of HTML: as losos-mdx wrote it, and
/// the file's name without its extension, its title when it has none.
pub(super) struct Page<'a> {
    pub(super) rendered: &'a Rendered,
    pub(super) stem: &'a str,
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
    pub(super) fn html(&self, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> String {
        let props = self.rendered.properties.as_ref();
        let text = |k: &str| props.and_then(|p| p.get(k)).and_then(Value::as_str);
        let lang = text("lang").unwrap_or("en");
        let title = text("title").unwrap_or(self.stem);
        let body = super::pictures::Pictures { read, used: 0 }.inline(&self.rendered.html);
        format!(
            "<!DOCTYPE html><html lang=\"{}\"><head><meta charset=\"utf-8\"><title>{}</title>\
         <style>{}\n{}</style></head><body>{body}</body></html>",
            Self::escape(lang),
            Self::escape(title),
            include_str!("print.css"),
            Size::rule(props),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered(source: &str) -> Rendered {
        losos_mdx::Flavour::Mdx
            .parse(source)
            .unwrap()
            .render_paged(&losos_mdx::Plain)
    }

    #[test]
    fn the_page_follows_the_front_matter() {
        let r = rendered(
            "---\npage:\n  size: A5\n  orientation: landscape\n  margin: narrow\n---\n\nHi\n",
        );
        let html = Page {
            rendered: &r,
            stem: "Plan",
        }
        .html(&mut |_| None);
        assert!(
            html.contains("@page { size: 210mm 148mm; margin: 12.7mm; }"),
            "{html}"
        );
        assert!(html.contains("<title>Plan</title>"), "{html}");
    }

    #[test]
    fn the_language_and_title_come_from_the_document() {
        let r = rendered("---\nlang: sk\ntitle: Práca <1>\n---\n\nText[^a]\n\n[^a]: Zdroj.\n");
        let html = Page {
            rendered: &r,
            stem: "x",
        }
        .html(&mut |_| None);
        assert!(html.contains("<html lang=\"sk\">"), "{html}");
        assert!(html.contains("<title>Práca &lt;1&gt;</title>"), "{html}");
        assert!(html.contains("@page { size: 210mm 297mm; margin: 25.4mm; }"));
        assert!(html.contains("class=\"footnote-text\""), "{html}");
    }
}
