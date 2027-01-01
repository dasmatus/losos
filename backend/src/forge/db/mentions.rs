//! Pull requests that name an issue.

use super::Store;
use losos_db::params;

impl Store {
    /// The pull request still names the issue, but does not close it.
    pub(crate) fn only_mentions(
        &self,
        ticket_id: i64,
        repo_id: i64,
        number: i64,
    ) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE ticket_links SET closes = 0
             WHERE ticket_id = ?1 AND repo_id = ?2 AND kind = 'pull' AND target = ?3",
            params![ticket_id, repo_id, number.to_string()],
        )?;
        Ok(())
    }
}
