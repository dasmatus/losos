//! The HTML `WeasyPrint` lays out: the document as losos-mdx wrote it for a
//! paged layout, in `print.css`. What goes on the page is
//! `losos_cloud_core::pdf::Page`.

use losos_mdx::Rendered;

/// A document laid out as one page of HTML: as losos-mdx wrote it, and
/// the file's name without its extension, its title when it has none.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Page<'a> {
    rendered: &'a Rendered,
    stem: &'a str,
}

impl Page<'_> {
    /// The whole page, its pictures read through `read`.
    pub(super) fn html(&self, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> String {
        losos_cloud_core::pdf::Page::build()
            .properties(self.rendered.properties.as_ref())
            .body(&self.rendered.html)
            .stem(self.stem)
            .css(include_str!("print.css"))
            .done()
            .html(read)
    }
}

#[cfg(test)]
mod tests;
