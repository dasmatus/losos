//! Who was asked to review a pull request.

use super::{params, user_row, Store, User};

impl Store {
    /// Ask `user_id` to review; asking again renews the request.
    pub(crate) fn request_review(
        &self,
        issue_id: i64,
        user_id: i64,
        requested_by: Option<i64>,
    ) -> anyhow::Result<()> {
        self.conn().execute(
            "INSERT INTO review_requests (issue_id, user_id, requested_by, created)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (issue_id, user_id) DO UPDATE
               SET requested_by = excluded.requested_by, created = excluded.created",
            params![issue_id, user_id, requested_by, crate::forge::now()],
        )?;
        Ok(())
    }

    /// Who was asked to review and has not yet, oldest request first.
    pub(crate) fn review_requests(&self, issue_id: i64) -> anyhow::Result<Vec<User>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT u.id, u.login, u.full_name, u.email, u.is_admin, u.created, u.is_bot,
                    u.matrix_id
             FROM review_requests q JOIN users u ON u.id = q.user_id
             WHERE q.issue_id = ?1 ORDER BY q.created, u.lower_login",
        )?;
        let rows = stmt.query_map([issue_id], user_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub(crate) fn drop_review_request(&self, issue_id: i64, user_id: i64) -> anyhow::Result<bool> {
        Ok(self.conn().execute(
            "DELETE FROM review_requests WHERE issue_id = ?1 AND user_id = ?2",
            params![issue_id, user_id],
        )? > 0)
    }
}
