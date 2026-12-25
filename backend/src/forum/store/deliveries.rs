use super::{params, Delivery, Follower, Result, Store, Text};
use crate::cloud::convert::Signed;

impl Store {
    pub(crate) fn follow(&self, author: &str, actor: &str, inbox: &str) -> Result<()> {
        self.db().execute(
            "INSERT INTO followers (author, actor, inbox, created) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (author, actor) DO UPDATE SET inbox = excluded.inbox",
            params![author, actor, inbox, Text::now()],
        )?;
        Ok(())
    }

    pub(crate) fn unfollow(&self, author: &str, actor: &str) -> Result<()> {
        self.db().execute(
            "DELETE FROM followers WHERE author = ?1 AND actor = ?2",
            params![author, actor],
        )?;
        Ok(())
    }

    pub(crate) fn followers(&self, author: &str) -> Result<Vec<Follower>> {
        let db = self.db();
        let mut stmt =
            db.prepare("SELECT actor, inbox FROM followers WHERE author = ?1 ORDER BY created")?;
        let rows = stmt
            .query_map([author], |r| {
                Ok(Follower {
                    actor: r.get(0)?,
                    inbox: r.get(1)?,
                })
            })?
            .collect::<losos_db::Result<_>>()?;
        Ok(rows)
    }

    /// Queues `body` for each inbox, once per inbox.
    pub(crate) fn queue(&self, author: &str, inboxes: &[String], body: &str) -> Result<()> {
        let mut db = self.db();
        let tx = Store::begin(&mut db)?;
        let mut seen = std::collections::BTreeSet::new();
        for inbox in inboxes {
            if seen.insert(inbox) {
                tx.execute(
                    "INSERT INTO deliveries (author, inbox, body, due) VALUES (?1, ?2, ?3, ?4)",
                    params![author, inbox, body, Text::now()],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The deliveries whose time has come.
    pub(crate) fn due(&self, limit: usize) -> Result<Vec<Delivery>> {
        let db = self.db();
        let mut stmt = db.prepare(
            "SELECT id, author, inbox, body, attempts FROM deliveries WHERE due <= ?1 ORDER BY due LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![Text::now(), limit.signed()], |r| {
                Ok(Delivery {
                    id: r.get(0)?,
                    author: r.get(1)?,
                    inbox: r.get(2)?,
                    body: r.get(3)?,
                    attempts: r.get(4)?,
                })
            })?
            .collect::<losos_db::Result<_>>()?;
        Ok(rows)
    }

    /// A delivery that arrived, or that has been tried long enough.
    pub(crate) fn delivered(&self, id: i64) -> Result<()> {
        self.db()
            .execute("DELETE FROM deliveries WHERE id = ?1", [id])?;
        Ok(())
    }

    /// A delivery that did not arrive: tried again later, a little later
    /// each time, and dropped after about two days of tries.
    pub(crate) fn retry(&self, id: i64, attempts: i64) -> Result<()> {
        if attempts >= 12 {
            return self.delivered(id);
        }
        let wait = 60_i64 << attempts.clamp(0, 11);
        self.db().execute(
            "UPDATE deliveries SET attempts = ?2, due = ?3 WHERE id = ?1",
            params![id, attempts + 1, Text::now() + wait.min(12 * 3600)],
        )?;
        Ok(())
    }
}
