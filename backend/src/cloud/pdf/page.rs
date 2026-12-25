//! The HTML `WeasyPrint` lays out: the document as losos-mdx wrote it for a
//! paged layout, in `print.css`. What goes on the page is
//! `losos_cloud_core::pdf::Page`.

use losos_mdx::Rendered;

/// A document laid out as one page of HTML: as losos-mdx wrote it, and
/// the file's name without its extension, its title when it has none.
pub(super) struct Page<'a> {
    pub(super) rendered: &'a Rendered,
    pub(super) stem: &'a str,
}

impl Page<'_> {
    /// The whole page, its pictures read through `read`.
    pub(super) fn html(&self, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> String {
        losos_cloud_core::pdf::Page {
            properties: self.rendered.properties.as_ref(),
            body: &self.rendered.html,
            stem: self.stem,
            css: include_str!("print.css"),
        }
        .html(read)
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
