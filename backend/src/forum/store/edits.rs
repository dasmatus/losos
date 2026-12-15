use super::*;

impl Store {
    /// Changes a post's words: its author's, or an administrator's.
    pub fn edit(&self, who: &Person, post: i64, body: &str) -> Result<Post> {
        let p = self.post(post)?;
        if p.author != who.name && !who.admin {
            return Err(Error::Forbidden);
        }
        if p.remote.is_some() {
            return Err(Error::Invalid(
                "a reply from another server cannot be edited here".into(),
            ));
        }
        let body = Text::body_ok(body, Limit::Body.size())?;
        let html = Text::render(body, Flavour::Md)?;
        self.db().execute(
            "UPDATE posts SET body = ?2, html = ?3, edited = ?4 WHERE id = ?1",
            params![post, body, html, Text::now()],
        )?;
        self.post(post)
    }

    /// Removes a post: its author's, or an administrator's. The first post
    /// of a topic is the topic, so that removes the topic.
    pub fn delete_post(&self, who: &Person, post: i64) -> Result<i64> {
        let p = self.post(post)?;
        if p.author != who.name && !who.admin {
            return Err(Error::Forbidden);
        }
        let first: i64 = self.db().query_row(
            "SELECT MIN(id) FROM posts WHERE topic_id = ?1",
            [p.topic],
            |r| r.get(0),
        )?;
        let topic = self.topic(p.topic)?;
        if first == post
            && topic
                .reference
                .as_deref()
                .is_none_or(|r| !r.starts_with("channel:"))
        {
            self.delete_topic(
                &Person {
                    name: who.name.clone(),
                    admin: true,
                },
                p.topic,
            )?;
        } else {
            self.db()
                .execute("DELETE FROM posts WHERE id = ?1", [post])?;
        }
        Ok(p.topic)
    }

    /// Removes a reply that came from another server, when the server that
    /// sent it says its author deleted it. Only that author's note goes;
    /// an unknown note is not an error.
    pub fn delete_remote(&self, note: &str, actor: &str) -> Result<()> {
        let Some(owner) = actor.split('/').nth(2).filter(|h| !h.is_empty()) else {
            return Err(Error::Invalid("the actor is not an address".into()));
        };
        let host = note.split('/').nth(2).unwrap_or_default();
        if !host.eq_ignore_ascii_case(owner) {
            return Err(Error::Forbidden);
        }
        let db = self.db();
        db.execute("DELETE FROM posts WHERE remote = ?1", [note])?;
        // A conversation that note started and nobody answered goes too.
        db.execute(
            "DELETE FROM topics WHERE NOT EXISTS (SELECT 1 FROM posts WHERE posts.topic_id = topics.id)",
            [],
        )?;
        Ok(())
    }

    // ── blog comments (the Forum side of a blog post) ────────────────────

    /// The conversation under `reference`, started by `who` with `body`
    /// the first time, answered after that.
    pub fn comment(
        &self,
        who: &Person,
        reference: &str,
        title: &str,
        url: &str,
        body: &str,
        remote: Option<&str>,
    ) -> Result<(Topic, Post)> {
        if reference.is_empty() || reference.len() > 300 || reference.chars().any(char::is_control)
        {
            return Err(Error::Invalid(
                "ref is one line of at most 300 bytes".into(),
            ));
        }
        match self.topic_by_ref(reference)? {
            Some(t) => {
                let post = self.reply_as(who, t.id, body, remote)?;
                Ok((self.topic(t.id)?, post))
            }
            None => {
                let t = self.start_topic_with(
                    who,
                    Builtin::BlogComments.slug(),
                    title,
                    body,
                    Some(reference),
                    Some(url),
                )?;
                if let Some(remote) = remote {
                    self.db().execute(
                        "UPDATE posts SET remote = ?2 WHERE topic_id = ?1",
                        params![t.id, remote],
                    )?;
                }
                let post = self
                    .posts(t.id, 0)?
                    .into_iter()
                    .next()
                    .ok_or(Error::NotFound)?;
                Ok((t, post))
            }
        }
    }

    // ── articles (the blogs) ─────────────────────────────────────────────
}
