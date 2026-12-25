use super::{
    params, Columns, Error, Federated, Flavour, Limit, OptionalExtension, Person, Post, Result,
    Rows, Store, Text,
};
use crate::cloud::convert::Signed;

impl Store {
    /// A topic's posts in order, a page at a time.
    pub(crate) fn posts(&self, topic: i64, page: usize) -> Result<Vec<Post>> {
        let db = self.db();
        let mut stmt = db.prepare(
            &Columns::Post.select("FROM posts WHERE topic_id = ?1 ORDER BY id LIMIT ?2 OFFSET ?3"),
        )?;
        let rows = stmt
            .query_map(
                params![
                    topic,
                    Limit::Page.size().signed(),
                    (page * Limit::Page.size()).signed()
                ],
                Rows::post_row,
            )?
            .collect::<losos_db::Result<_>>()?;
        Ok(rows)
    }

    pub(crate) fn post(&self, id: i64) -> Result<Post> {
        self.db()
            .query_row(
                &Columns::Post.select("FROM posts WHERE id = ?1"),
                [id],
                Rows::post_row,
            )
            .optional()?
            .ok_or(Error::NotFound)
    }

    /// A reply at the end of a topic, which moves the topic to the top.
    pub(crate) fn reply(&self, who: &Person, topic: i64, body: &str) -> Result<Post> {
        self.reply_as(who, topic, body, None)
    }

    /// A reply, from another server when `remote` names the note it was.
    /// Such a reply is kept once however often it arrives.
    pub(crate) fn reply_as(
        &self,
        who: &Person,
        topic: i64,
        body: &str,
        remote: Option<Federated<'_>>,
    ) -> Result<Post> {
        let body = Text::body_ok(body, Limit::Body.size())?;
        let html = Text::render(body, Flavour::Md)?;
        let t = self.topic(topic)?;
        if t.locked && !who.admin {
            return Err(Error::Invalid("this topic is locked".into()));
        }
        let id = {
            let mut db = self.db();
            if let Some(remote) = remote {
                let have: Option<i64> = db
                    .query_row(
                        "SELECT id FROM posts WHERE remote = ?1",
                        [remote.note],
                        |r| r.get(0),
                    )
                    .optional()?;
                if let Some(id) = have {
                    drop(db);
                    return self.post(id);
                }
            }
            let tx = Store::begin(&mut db)?;
            let at = Text::now();
            tx.execute(
                "INSERT INTO posts (topic_id, author, body, html, created, remote, remote_actor)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    topic,
                    who.name,
                    body,
                    html,
                    at,
                    remote.map(|r| r.note),
                    remote.map(|r| r.actor)
                ],
            )?;
            let id = tx.last_insert_rowid();
            tx.execute(
                "UPDATE topics SET bumped = ?2 WHERE id = ?1",
                params![topic, at],
            )?;
            tx.commit()?;
            id
        };
        self.post(id)
    }

    /// A channel's message: a reply in the one topic the channel keeps.
    pub(crate) fn say(&self, who: &Person, channel: &str, body: &str) -> Result<Post> {
        let topic = self.channel_topic(channel)?;
        self.reply(who, topic, body)
    }

    /// The topic a channel's messages are in, made the first time.
    pub(crate) fn channel_topic(&self, channel: &str) -> Result<i64> {
        let reference = format!("channel:{channel}");
        let db = self.db();
        let (category_id, kind, name): (i64, String, String) = db
            .query_row(
                "SELECT id, kind, name FROM categories WHERE slug = ?1",
                [channel],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?
            .ok_or(Error::NotFound)?;
        if kind != "channel" {
            return Err(Error::NotFound);
        }
        let have: Option<i64> = db
            .query_row("SELECT id FROM topics WHERE ref = ?1", [&reference], |r| {
                r.get(0)
            })
            .optional()?;
        if let Some(id) = have {
            return Ok(id);
        }
        let at = Text::now();
        db.execute(
            "INSERT INTO topics (category_id, title, author, created, bumped, ref) VALUES (?1, ?2, '', ?3, ?3, ?4)",
            params![category_id, name, at, reference],
        )?;
        Ok(db.last_insert_rowid())
    }

    /// A channel's newest messages, oldest first, after `after` when given.
    pub(crate) fn messages(
        &self,
        channel: &str,
        after: Option<i64>,
        limit: usize,
    ) -> Result<Vec<Post>> {
        let topic = self.channel_topic(channel)?;
        let db = self.db();
        let mut stmt = db.prepare(
            &Columns::Post
                .select("FROM posts WHERE topic_id = ?1 AND id > ?2 ORDER BY id DESC LIMIT ?3"),
        )?;
        let mut rows: Vec<Post> = stmt
            .query_map(
                params![topic, after.unwrap_or(0), limit.signed()],
                Rows::post_row,
            )?
            .collect::<losos_db::Result<_>>()?;
        rows.reverse();
        Ok(rows)
    }
}
