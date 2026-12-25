//! An answer in a thread of a review.

use super::Store;
use losos_db::params;
use losos_forge_core::records::LineComment;

impl Store {
    /// An answer in the thread `reply_to` starts (or belongs to): same
    /// file, line and commit, no review of its own.
    pub(crate) fn reply_review_comment(
        &self,
        reply_to: i64,
        poster_id: i64,
        body: &str,
    ) -> anyhow::Result<LineComment> {
        let parent = self
            .review_comment(reply_to)?
            .ok_or_else(|| anyhow::anyhow!("no line comment {reply_to}"))?;
        let root = parent.reply_to().unwrap_or(parent.id());
        let id = {
            let conn = self.conn();
            conn.execute(
                "INSERT INTO review_comments (issue_id, reply_to, poster_id, path, line, side,
                                              commit_id, body, created)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    parent.issue_id(),
                    root,
                    poster_id,
                    parent.path(),
                    parent.line(),
                    parent.side().as_str(),
                    parent.commit_id(),
                    body,
                    crate::forge::now()
                ],
            )?;
            conn.last_insert_rowid()
        };
        self.review_comment(id)?
            .ok_or_else(|| anyhow::anyhow!("line comment {id} vanished"))
    }
}
