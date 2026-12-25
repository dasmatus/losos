use super::{params, Error, Result, Store};
use crate::cloud::convert::Signed;
use losos_forum_core::activity::{Most, Place, Written};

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
            let place = Place::build()
                .id(r.get(3)?)
                .slug(r.get(4)?)
                .url(r.get(5)?)
                .done();
            Ok(Written::build()
                .title(r.get(1)?)
                .excerpt(Written::excerpt(&r.get::<_, String>(2)?))
                .url(place.address(&kind, name))
                .at(r.get(6)?)
                .kind(kind)
                .done())
        })?;
        rows.collect::<losos_db::Result<_>>().map_err(Error::from)
    }
}
