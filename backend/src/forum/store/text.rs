use super::{Article, Error, Flavour, Limit, Plain, Post, Result, Row, Topic};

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

/// The checks and renderings every record goes through.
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

    /// A slug: lowercase letters, digits and single dashes, 1 to 64 long.
    #[must_use]
    pub fn slug_ok(slug: &str) -> bool {
        !slug.is_empty()
            && slug.len() <= 64
            && slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && !slug.starts_with('-')
            && !slug.ends_with('-')
            && !slug.contains("--")
    }

    /// A slug made from a title: what is left after everything but letters and
    /// digits turns into single dashes.
    #[must_use]
    pub fn slugify(title: &str) -> String {
        let mut out = String::new();
        for c in title.chars().flat_map(char::to_lowercase) {
            let c = match c {
                'á' | 'ä' | 'à' | 'â' => 'a',
                'č' | 'ç' => 'c',
                'ď' => 'd',
                'é' | 'ě' | 'è' | 'ê' | 'ë' => 'e',
                'í' | 'ì' | 'î' | 'ï' => 'i',
                'ĺ' | 'ľ' => 'l',
                'ň' | 'ñ' => 'n',
                'ó' | 'ô' | 'ö' | 'ò' => 'o',
                'ŕ' | 'ř' => 'r',
                'š' | 'ß' => 's',
                'ť' => 't',
                'ú' | 'ů' | 'ü' | 'ù' => 'u',
                'ý' => 'y',
                'ž' => 'z',
                c => c,
            };
            if c.is_ascii_alphanumeric() {
                out.push(c);
            } else if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            if out.len() >= 64 {
                break;
            }
        }
        let out = out.trim_end_matches('-').to_string();
        if out.is_empty() {
            "post".to_string()
        } else {
            out
        }
    }

    pub(super) fn title_ok(title: &str) -> Result<String> {
        let title = title.trim();
        if title.is_empty() {
            return Err(Error::Invalid("a title is needed".into()));
        }
        let most = Limit::Title.size();
        if title.chars().count() > most {
            return Err(Error::Invalid(format!(
                "a title is at most {most} characters"
            )));
        }
        if title.chars().any(char::is_control) {
            return Err(Error::Invalid("a title is one line".into()));
        }
        Ok(title.to_string())
    }

    pub(super) fn body_ok(body: &str, max: usize) -> Result<&str> {
        let body = body.trim();
        if body.is_empty() {
            return Err(Error::Invalid("the text is empty".into()));
        }
        if body.len() > max {
            return Err(Error::Invalid(format!("the text is over {max} bytes")));
        }
        Ok(body)
    }
}

/// Reads one row into a record; the columns are [`Columns`]' order.
pub struct Rows;

impl Rows {
    pub(super) fn topic_row(r: &Row<'_>) -> losos_db::Result<Topic> {
        Ok(Topic {
            id: r.get(0)?,
            category: r.get(1)?,
            title: r.get(2)?,
            author: r.get(3)?,
            created: r.get(4)?,
            bumped: r.get(5)?,
            pinned: r.get(6)?,
            locked: r.get(7)?,
            replies: r.get::<_, i64>(8)?.saturating_sub(1).max(0),
            reference: r.get(9)?,
            url: r.get(10)?,
        })
    }

    pub(super) fn post_row(r: &Row<'_>) -> losos_db::Result<Post> {
        Ok(Post {
            id: r.get(0)?,
            topic: r.get(1)?,
            author: r.get(2)?,
            body: r.get(3)?,
            html: r.get(4)?,
            created: r.get(5)?,
            edited: r.get(6)?,
            remote: r.get(7)?,
        })
    }

    pub(super) fn article_row(r: &Row<'_>) -> losos_db::Result<Article> {
        Ok(Article {
            id: r.get(0)?,
            author: r.get(1)?,
            slug: r.get(2)?,
            title: r.get(3)?,
            summary: r.get(4)?,
            body: r.get(5)?,
            html: r.get(6)?,
            published: r.get(7)?,
            updated: r.get(8)?,
        })
    }
}
