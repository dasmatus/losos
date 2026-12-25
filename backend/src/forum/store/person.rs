use super::{params, Error, Result, Serialize, Store};
use crate::cloud::convert::Signed;

/// One thing a person wrote where everyone on the box can read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Written {
    /// `topic`, `reply`, `message` (in a channel) or `article`.
    pub kind: String,
    /// The topic's, the channel's or the article's title.
    pub title: String,
    /// The start of the words, on one line.
    pub excerpt: String,
    pub url: String,
    pub at: i64,
}

/// How much of a person's writing one answer carries.
#[derive(Clone, Copy)]
enum Most {
    Items,
    ExcerptChars,
}

impl Most {
    fn size(self) -> usize {
        match self {
            Most::Items => 5,
            Most::ExcerptChars => 140,
        }
    }
}

impl Written {
    /// Where a reply is read: its channel, the page it comments on, or its
    /// topic. Only a path on this box is taken from the topic's own `url`.
    fn place(kind: &str, topic: i64, category: &str, url: Option<String>) -> String {
        if kind == "message" {
            return format!("/forum/c/{category}");
        }
        url.filter(|link| link.starts_with('/') && !link.starts_with("//"))
            .unwrap_or_else(|| format!("/forum/t/{topic}"))
    }

    fn excerpt(body: &str) -> String {
        let line = body.split_whitespace().collect::<Vec<_>>().join(" ");
        let most = Most::ExcerptChars.size();
        if line.chars().count() <= most {
            return line;
        }
        let cut: String = line.chars().take(most).collect();
        format!("{}…", cut.trim_end())
    }
}

impl Store {
    /// The newest things `name` wrote: topics, replies, channel messages and
    /// blog articles. A topic's first post is the topic itself, and a reply
    /// from another server is somebody else's who shares the name.
    pub(crate) fn written_by(&self, name: &str) -> Result<Vec<Written>> {
        let db = self.db();
        let mut stmt = db.prepare(
            "SELECT 'topic', t.title, COALESCE((SELECT p.body FROM posts p WHERE p.topic_id = t.id ORDER BY p.id LIMIT 1), ''),
                    t.id, c.slug, NULL, t.created AS at
             FROM topics t JOIN categories c ON t.category_id = c.id
             WHERE t.author = ?1 AND t.ref IS NULL AND c.hidden = 0
             UNION ALL
             SELECT CASE c.kind WHEN 'channel' THEN 'message' ELSE 'reply' END, t.title, p.body, t.id, c.slug, t.url, p.created
             FROM posts p JOIN topics t ON p.topic_id = t.id JOIN categories c ON t.category_id = c.id
             WHERE p.author = ?1 AND p.remote IS NULL AND c.hidden = 0
               AND (t.ref IS NOT NULL OR p.id > (SELECT MIN(id) FROM posts WHERE topic_id = t.id))
             UNION ALL
             SELECT 'article', title, CASE summary WHEN '' THEN body ELSE summary END, id, slug, NULL, published
             FROM articles WHERE author = ?1
             ORDER BY at DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![name, Most::Items.size().signed()], |r| {
            let kind: String = r.get(0)?;
            let slug: String = r.get(4)?;
            let url = if kind == "article" {
                format!("/blog/{name}/{slug}")
            } else {
                Written::place(&kind, r.get(3)?, &slug, r.get(5)?)
            };
            Ok(Written {
                title: r.get(1)?,
                excerpt: Written::excerpt(&r.get::<_, String>(2)?),
                url,
                at: r.get(6)?,
                kind,
            })
        })?;
        rows.collect::<losos_db::Result<_>>().map_err(Error::from)
    }
}
