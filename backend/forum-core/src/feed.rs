//! An Atom feed of one blog, for readers that are not on the fediverse.

use crate::{activitypub::Actor, records::Article, times::Times};
use alloc::string::String;
use core::fmt::Write as _;

/// One blog as a feed: its addresses, the name its writer goes by and its
/// newest articles.
pub struct Feed<'a> {
    pub blog: Actor<'a>,
    pub display: &'a str,
    pub articles: &'a [Article],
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
            .map(|article| article.updated.unwrap_or(article.published))
            .max()
            .unwrap_or(0);
        let _ = write!(
            xml,
            "<title>{}</title><id>{home}</id><link href=\"{home}\"/><link rel=\"self\" href=\"{home}/feed.xml\"/><updated>{}</updated>",
            escape(self.display),
            Times::rfc3339(newest)
        );
        for article in self.articles {
            let url = escape(&self.blog.post(&article.slug));
            let _ = write!(
            xml,
                "<entry><title>{}</title><id>{url}</id><link href=\"{url}\"/><published>{}</published><updated>{}</updated><author><name>{}</name></author><summary>{}</summary><content type=\"html\">{}</content></entry>",
                escape(&article.title),
                Times::rfc3339(article.published),
                Times::rfc3339(article.updated.unwrap_or(article.published)),
                escape(self.display),
                escape(&article.summary),
                escape(&article.html)
            );
        }
        xml.push_str("</feed>");
        xml
    }
}

#[test]
fn a_feed_lists_the_articles_and_escapes_them() {
    let article = Article {
        id: 1,
        author: "eva".into(),
        slug: "hello".into(),
        title: "A < B".into(),
        summary: "s".into(),
        body: "b".into(),
        html: "<p>b</p>".into(),
        published: 1_700_000_000,
        updated: Some(1_700_000_060),
    };
    let feed = Feed {
        blog: Actor {
            origin: "http://box.local",
            name: "eva",
        },
        display: "Eva",
        articles: &[article],
    };
    assert_eq!(
        feed.atom(|text| text.replace('<', "&lt;")),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\"><title>Eva</title><id>http://box.local/blog/eva</id><link href=\"http://box.local/blog/eva\"/><link rel=\"self\" href=\"http://box.local/blog/eva/feed.xml\"/><updated>2023-11-14T22:14:20Z</updated><entry><title>A &lt; B</title><id>http://box.local/blog/eva/hello</id><link href=\"http://box.local/blog/eva/hello\"/><published>2023-11-14T22:13:20Z</published><updated>2023-11-14T22:14:20Z</updated><author><name>Eva</name></author><summary>s</summary><content type=\"html\">&lt;p>b&lt;/p></content></entry></feed>"
    );
}
