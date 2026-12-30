//! Pull requests that are not ready yet.

use super::Store;
use losos_db::params;

impl Store {
    pub(crate) fn set_draft(&self, issue_id: i64, draft: bool) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE issues SET draft = ?2, updated = ?3 WHERE id = ?1 AND is_pull",
            params![issue_id, draft, crate::forge::now()],
        )?;
        Ok(())
    }
}
