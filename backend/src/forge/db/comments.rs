//! What people write under an issue or a pull request.

use super::Store;
use losos_db::params;
use losos_forge_core::records::Comment;

impl Store {
    /// What people wrote under an issue or a pull request, oldest first.
    pub(crate) fn comments(&self, issue_id: i64) -> anyhow::Result<Vec<Comment>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT c.id, COALESCE(u.login, c.poster_name), c.body, c.created, c.updated,
                    c.edited
             FROM issue_comments c LEFT JOIN users u ON u.id = c.poster_id
             WHERE c.issue_id = ?1 ORDER BY c.created, c.id",
        )?;
        let rows = stmt.query_map([issue_id], |r| {
            Ok(Comment::build()
                .id(r.get(0)?)
                .poster(r.get(1)?)
                .body(r.get(2)?)
                .created(r.get(3)?)
                .updated(r.get(4)?)
                .edited(r.get(5)?)
                .done())
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub(crate) fn add_comment(
        &self,
        issue_id: i64,
        poster_id: i64,
        body: &str,
    ) -> anyhow::Result<Comment> {
        let id = {
            let conn = self.conn();
            let now = crate::forge::now();
            conn.execute(
                "INSERT INTO issue_comments (issue_id, poster_id, body, created, updated)
                 VALUES (?1, ?2, ?3, ?4, ?4)",
                params![issue_id, poster_id, body, now],
            )?;
            conn.execute(
                "UPDATE issues SET updated = ?2 WHERE id = ?1",
                params![issue_id, now],
            )?;
            conn.last_insert_rowid()
        };
        self.comments(issue_id)?
            .into_iter()
            .find(|c| c.id() == id)
            .ok_or_else(|| anyhow::anyhow!("comment {id} vanished"))
    }

    /// Comment `id` and the issue it is under, when that is in `repo_id`.
    pub(crate) fn comment_in(
        &self,
        repo_id: i64,
        id: i64,
    ) -> anyhow::Result<Option<(Comment, i64)>> {
        let issue_id: Option<i64> = {
            let conn = self.conn();
            let mut stmt = conn.prepare(
                "SELECT c.issue_id FROM issue_comments c JOIN issues i ON i.id = c.issue_id
                 WHERE c.id = ?1 AND i.repo_id = ?2",
            )?;
            let mut rows = stmt.query_map(params![id, repo_id], |r| r.get(0))?;
            rows.next().transpose()?
        };
        let Some(issue_id) = issue_id else {
            return Ok(None);
        };
        let found = self.comments(issue_id)?.into_iter().find(|c| c.id() == id);
        Ok(found.map(|comment| (comment, issue_id)))
    }

    /// New words for comment `id`, which is marked as changed.
    pub(crate) fn edit_comment(&self, id: i64, body: &str) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE issue_comments SET body = ?2, updated = ?3, edited = ?3 WHERE id = ?1",
            params![id, body, crate::forge::now()],
        )?;
        Ok(())
    }

    pub(crate) fn delete_comment(&self, id: i64) -> anyhow::Result<()> {
        self.conn()
            .execute("DELETE FROM issue_comments WHERE id = ?1", [id])?;
        Ok(())
    }
}
