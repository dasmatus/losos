//! Which labels a pull request has, and who it is given to.

use super::Store;
use losos_db::params;
use losos_forge_core::tracker::LabelColor;

impl Store {
    /// Exactly these labels, by name; one the repository lacks is made.
    pub(crate) fn set_issue_labels(
        &self,
        (repo_id, issue_id): (i64, i64),
        names: &[String],
    ) -> anyhow::Result<()> {
        let mut conn = self.conn();
        let tx = conn.write()?;
        tx.execute("DELETE FROM issue_labels WHERE issue_id = ?1", [issue_id])?;
        for name in names {
            tx.execute(
                "INSERT INTO labels (repo_id, name, color)
                 SELECT ?1, ?2, ?3 WHERE NOT EXISTS
                   (SELECT 1 FROM labels WHERE repo_id = ?1 AND lower(name) = lower(?2))",
                params![repo_id, name, LabelColor::of(name)],
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO issue_labels (issue_id, label_id)
                 SELECT ?1, MIN(id) FROM labels WHERE repo_id = ?2 AND lower(name) = lower(?3)",
                params![issue_id, repo_id, name],
            )?;
        }
        tx.execute(
            "UPDATE issues SET updated = ?2 WHERE id = ?1",
            params![issue_id, crate::forge::now()],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Given to exactly these people.
    pub(crate) fn set_issue_assignees(
        &self,
        issue_id: i64,
        user_ids: &[i64],
    ) -> anyhow::Result<()> {
        let mut conn = self.conn();
        let tx = conn.write()?;
        tx.execute(
            "DELETE FROM issue_assignees WHERE issue_id = ?1",
            [issue_id],
        )?;
        for user_id in user_ids {
            tx.execute(
                "INSERT OR IGNORE INTO issue_assignees (issue_id, user_id) VALUES (?1, ?2)",
                params![issue_id, user_id],
            )?;
        }
        tx.execute(
            "UPDATE issues SET updated = ?2 WHERE id = ?1",
            params![issue_id, crate::forge::now()],
        )?;
        tx.commit()?;
        Ok(())
    }
}
