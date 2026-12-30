//! The files an earlier forge kept with an issue.

use super::{Attachment, Store};
use losos_db::OptionalExtension;

impl Store {
    /// An attachment and the repository its issue is in.
    pub(crate) fn attachment(&self, uuid: &str) -> anyhow::Result<Option<(Attachment, i64)>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT a.uuid, a.issue_id, a.comment_id, a.name, a.size, a.created, i.repo_id
                 FROM attachments a JOIN issues i ON i.id = a.issue_id WHERE a.uuid = ?1",
                [uuid],
                |r| {
                    Ok((
                        Attachment::build()
                            .uuid(r.get(0)?)
                            .issue_id(r.get(1)?)
                            .comment_id(r.get(2)?)
                            .name(r.get(3)?)
                            .size(r.get(4)?)
                            .created(r.get(5)?)
                            .done(),
                        r.get(6)?,
                    ))
                },
            )
            .optional()?)
    }

    pub(crate) fn attachments(&self, issue_id: i64) -> anyhow::Result<Vec<Attachment>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT uuid, issue_id, comment_id, name, size, created FROM attachments
             WHERE issue_id = ?1 ORDER BY created, id",
        )?;
        let rows = stmt.query_map([issue_id], |r| {
            Ok(Attachment::build()
                .uuid(r.get(0)?)
                .issue_id(r.get(1)?)
                .comment_id(r.get(2)?)
                .name(r.get(3)?)
                .size(r.get(4)?)
                .created(r.get(5)?)
                .done())
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}
