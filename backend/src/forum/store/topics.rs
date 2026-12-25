use super::{
    params, Columns, Error, Flavour, Limit, OptionalExtension, Person, Result, Rows, Store, Text,
    Topic,
};
use crate::cloud::convert::Signed;

impl Store {
    /// One page of a category's topics, pinned first, then the most recently
    /// answered. `page` counts from 0.
    pub(crate) fn topics(&self, category: &str, page: usize) -> Result<Vec<Topic>> {
        let db = self.db();
        let mut stmt = db.prepare(&Columns::Topic.select(
            "FROM topics t JOIN categories c ON t.category_id = c.id
             WHERE c.slug = ?1 ORDER BY t.pinned DESC, t.bumped DESC, t.id DESC LIMIT ?2 OFFSET ?3",
        ))?;
        let rows = stmt
            .query_map(
                params![
                    category,
                    Limit::Page.size().signed(),
                    (page * Limit::Page.size()).signed()
                ],
                Rows::topic_row,
            )?
            .collect::<losos_db::Result<_>>()?;
        Ok(rows)
    }

    /// The most recently answered topics of every board, as Discourse's
    /// Latest lists them. Channels are not topics and stay out.
    pub(crate) fn latest(&self, page: usize) -> Result<Vec<Topic>> {
        let db = self.db();
        let mut stmt = db.prepare(&Columns::Topic.select("FROM topics t JOIN categories c ON t.category_id = c.id
             WHERE c.kind = 'topics' AND c.hidden = 0 ORDER BY t.bumped DESC, t.id DESC LIMIT ?1 OFFSET ?2"))?;
        let rows = stmt
            .query_map(
                params![
                    Limit::Page.size().signed(),
                    (page * Limit::Page.size()).signed()
                ],
                Rows::topic_row,
            )?
            .collect::<losos_db::Result<_>>()?;
        Ok(rows)
    }

    pub(crate) fn topic(&self, id: i64) -> Result<Topic> {
        self.db()
            .query_row(
                &Columns::Topic.select(
                    "FROM topics t JOIN categories c ON t.category_id = c.id WHERE t.id = ?1",
                ),
                [id],
                Rows::topic_row,
            )
            .optional()?
            .ok_or(Error::NotFound)
    }

    pub(crate) fn topic_by_ref(&self, reference: &str) -> Result<Option<Topic>> {
        Ok(self
            .db()
            .query_row(
                &Columns::Topic.select(
                    "FROM topics t JOIN categories c ON t.category_id = c.id WHERE t.ref = ?1",
                ),
                [reference],
                Rows::topic_row,
            )
            .optional()?)
    }

    /// A new topic with its first post.
    pub(crate) fn start_topic(
        &self,
        who: &Person,
        category: &str,
        title: &str,
        body: &str,
    ) -> Result<Topic> {
        self.start_topic_with(who, category, title, body, None, None)
    }

    /// A new topic, tied to `reference` (a blog post's `blog:<name>/<slug>`)
    /// and `url` when it is the conversation under something else.
    pub(crate) fn start_topic_with(
        &self,
        who: &Person,
        category: &str,
        title: &str,
        body: &str,
        reference: Option<&str>,
        url: Option<&str>,
    ) -> Result<Topic> {
        let title = Text::title_ok(title)?;
        let body = Text::body_ok(body, Limit::Body.size())?;
        let html = Text::render(body, Flavour::Md)?;
        let id = {
            let mut db = self.db();
            let (category_id, kind): (i64, String) = db
                .query_row(
                    "SELECT id, kind FROM categories WHERE slug = ?1",
                    [category],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?
                .ok_or(Error::NotFound)?;
            if kind != "topics" {
                return Err(Error::Invalid(
                    "a channel has no topics; write in it".into(),
                ));
            }
            if category == "announcements" && !who.admin {
                return Err(Error::Forbidden);
            }
            let tx = Store::begin(&mut db)?;
            let at = Text::now();
            tx.execute(
                "INSERT INTO topics (category_id, title, author, created, bumped, ref, url)
                 VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)",
                params![category_id, title, who.name, at, reference, url],
            )?;
            let id = tx.last_insert_rowid();
            tx.execute(
                "INSERT INTO posts (topic_id, author, body, html, created) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, who.name, body, html, at],
            )?;
            tx.commit()?;
            id
        };
        self.topic(id)
    }

    /// Pins or unpins, locks or unlocks a topic. Administrators only.
    pub(crate) fn moderate(
        &self,
        who: &Person,
        topic: i64,
        pinned: Option<bool>,
        locked: Option<bool>,
    ) -> Result<Topic> {
        if !who.admin {
            return Err(Error::Forbidden);
        }
        self.topic(topic)?;
        let db = self.db();
        if let Some(p) = pinned {
            db.execute(
                "UPDATE topics SET pinned = ?2 WHERE id = ?1",
                params![topic, p],
            )?;
        }
        if let Some(l) = locked {
            db.execute(
                "UPDATE topics SET locked = ?2 WHERE id = ?1",
                params![topic, l],
            )?;
        }
        drop(db);
        self.topic(topic)
    }

    /// Removes a topic and everything in it: its author while nobody else
    /// has answered, an administrator always.
    pub(crate) fn delete_topic(&self, who: &Person, topic: i64) -> Result<String> {
        let t = self.topic(topic)?;
        if !(who.admin || t.author == who.name && t.replies == 0) {
            return Err(Error::Forbidden);
        }
        self.db()
            .execute("DELETE FROM topics WHERE id = ?1", [topic])?;
        Ok(t.category)
    }

    // ── posts ────────────────────────────────────────────────────────────
}
