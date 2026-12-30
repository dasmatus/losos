//! Changing and deleting comments on lines.

use super::Store;
use losos_db::{params, OptionalExtension};
use losos_forge_core::records::LineComment;

impl Store {
    /// New words for line comment `id`, which is marked as changed.
    pub(crate) fn edit_line_comment(&self, id: i64, body: &str) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE review_comments SET body = ?2, edited = ?3 WHERE id = ?1",
            params![id, body, crate::forge::now()],
        )?;
        Ok(())
    }

    /// Take a line comment away. The answers to a thread's first one stay:
    /// the next one takes its place, resolved or not as the thread was. A
    /// review that only commented goes with its last comment.
    pub(crate) fn delete_line_comment(&self, comment: &LineComment) -> anyhow::Result<()> {
        let mut conn = self.conn();
        let tx = conn.write()?;
        let heir: Option<i64> = tx
            .query_row(
                "SELECT id FROM review_comments WHERE reply_to = ?1 ORDER BY created, id LIMIT 1",
                [comment.id()],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(heir) = heir {
            tx.execute(
                "UPDATE review_comments SET reply_to = NULL, review_id = ?2, resolved = ?3,
                        resolved_by = (SELECT resolved_by FROM review_comments WHERE id = ?4)
                 WHERE id = ?1",
                params![heir, comment.review_id(), comment.resolved(), comment.id()],
            )?;
            tx.execute(
                "UPDATE review_comments SET reply_to = ?1 WHERE reply_to = ?2",
                params![heir, comment.id()],
            )?;
        }
        tx.execute("DELETE FROM review_comments WHERE id = ?1", [comment.id()])?;
        if let Some(review) = comment.review_id() {
            tx.execute(
                "DELETE FROM reviews WHERE id = ?1 AND state = 'commented' AND trim(body) = ''
                   AND NOT EXISTS (SELECT 1 FROM review_comments c WHERE c.review_id = ?1)",
                [review],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}
