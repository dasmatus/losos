//! An Atom feed of one blog, for readers that are not on the fediverse.

use crate::{activitypub::Actor, records::Article, times::Times};
use alloc::string::String;
use core::fmt::Write as _;

/// One blog as a feed: its addresses, the name its writer goes by and its
/// newest articles.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Feed<'a> {
    blog: Actor<'a>,
    display: &'a str,
    articles: &'a [Article],
}

impl Feed<'_> {
    /// The document, with `escape` making text safe in XML.
    pub fn atom(&self, escape: impl Fn(&str) -> String) -> String {
        let mut xml = String::from(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">",
        );
        let home = escape(&self.blog.id());
        let newest = self
            .articles
            .iter()
            .map(|article| article.updated().unwrap_or(article.published()))
            .max()
            .unwrap_or(0);
        let _ = write!(
            xml,
            "<title>{}</title><id>{home}</id><link href=\"{home}\"/><link rel=\"self\" href=\"{home}/feed.xml\"/><updated>{}</updated>",
            escape(self.display),
            Times::rfc3339(newest)
        );
        for article in self.articles {
            let url = escape(&self.blog.post(article.slug()));
            let _ = write!(
            xml,
                "<entry><title>{}</title><id>{url}</id><link href=\"{url}\"/><published>{}</published><updated>{}</updated><author><name>{}</name></author><summary>{}</summary><content type=\"html\">{}</content></entry>",
                escape(article.title()),
                Times::rfc3339(article.published()),
                Times::rfc3339(article.updated().unwrap_or(article.published())),
                escape(self.display),
                escape(article.summary()),
                escape(article.html())
            );
        }
        xml.push_str("</feed>");
        xml
    }
}

#[cfg(test)]
mod tests;
