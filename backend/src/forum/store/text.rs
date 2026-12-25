use super::{Article, Error, Flavour, Plain, Post, Result, Row, Topic};

/// The columns each row reader above expects, in its order.
#[derive(Clone, Copy)]
pub(super) enum Columns {
    Topic,
    Post,
    Article,
}

impl Columns {
    fn list(self) -> &'static str {
        match self {
            Columns::Topic => {
                "t.id, c.slug, t.title, t.author, t.created, t.bumped, t.pinned, t.locked,
     (SELECT COUNT(*) FROM posts p WHERE p.topic_id = t.id), t.ref, t.url"
            }
            Columns::Post => "id, topic_id, author, body, html, created, edited, remote",
            Columns::Article => "id, author, slug, title, summary, body, html, published, updated",
        }
    }

    /// `SELECT <these columns> <rest>`.
    pub(super) fn select(self, rest: &str) -> String {
        format!("SELECT {} {rest}", self.list())
    }
}

/// The clock and the renderings every record goes through.
pub struct Text;

impl Text {
    /// Seconds since 1970, the only clock the store reads.
    #[must_use]
    pub fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
    }

    /// A person's words as the box shows them. Raw HTML in Markdown is allowed
    /// and goes through losos-mdx's sanitizer with everything else.
    pub(crate) fn render(body: &str, flavour: Flavour) -> Result<String> {
        flavour
            .render(body, &Plain)
            .map(|r| r.html)
            .map_err(|e| Error::Invalid(format!("the text could not be read: {e:?}")))
    }
}

/// Reads one row into a record; the columns are [`Columns`]' order.
pub struct Rows;

impl Rows {
    pub(super) fn topic_row(r: &Row<'_>) -> losos_db::Result<Topic> {
        Ok(Topic::build()
            .id(r.get(0)?)
            .category(r.get(1)?)
            .title(r.get(2)?)
            .author(r.get(3)?)
            .created(r.get(4)?)
            .bumped(r.get(5)?)
            .pinned(r.get(6)?)
            .locked(r.get(7)?)
            .replies(r.get::<_, i64>(8)?.saturating_sub(1).max(0))
            .reference(r.get(9)?)
            .url(r.get(10)?)
            .done())
    }

    pub(super) fn post_row(r: &Row<'_>) -> losos_db::Result<Post> {
        Ok(Post::build()
            .id(r.get(0)?)
            .topic(r.get(1)?)
            .author(r.get(2)?)
            .body(r.get(3)?)
            .html(r.get(4)?)
            .created(r.get(5)?)
            .edited(r.get(6)?)
            .remote(r.get(7)?)
            .done())
    }

    pub(super) fn article_row(r: &Row<'_>) -> losos_db::Result<Article> {
        Ok(Article::build()
            .id(r.get(0)?)
            .author(r.get(1)?)
            .slug(r.get(2)?)
            .title(r.get(3)?)
            .summary(r.get(4)?)
            .body(r.get(5)?)
            .html(r.get(6)?)
            .published(r.get(7)?)
            .updated(r.get(8)?)
            .done())
    }
}
