//! A repository's rows going away, and the project that was only its own.

use super::{params, Store};
use losos_db::{OptionalExtension, Transaction};
use losos_forge_core::tracker::records::NewTicket;
use std::collections::BTreeMap;

impl Store {
    /// Delete a repository's rows. The project of its issues goes too, unless
    /// it has another name, another repository or issues of its own: somebody
    /// works in that one.
    pub(crate) fn delete_repo(&self, id: i64) -> anyhow::Result<()> {
        let mut conn = self.conn();
        let tx = conn.write()?;
        let project: Option<i64> = tx
            .query_row(
                "SELECT p.id FROM projects p
                 JOIN project_repos l ON l.project_id = p.id
                 JOIN repos r ON r.id = l.repo_id
                 WHERE r.id = ?1 AND p.name = r.name
                   AND NOT EXISTS (SELECT 1 FROM project_repos o
                                   WHERE o.project_id = p.id AND o.repo_id <> ?1)",
                [id],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(project) = project {
            if Self::holds_only(&tx, project, id)? {
                // The issues first: each one points at a state of the project.
                tx.execute("DELETE FROM tickets WHERE project_id = ?1", [project])?;
                tx.execute("DELETE FROM projects WHERE id = ?1", [project])?;
            }
        }
        tx.execute("DELETE FROM repos WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(())
    }

    /// Whether every issue of `project` has a number of the repository, or
    /// was made for one of its pull requests.
    fn holds_only(tx: &Transaction<'_>, project: i64, repo: i64) -> anyhow::Result<bool> {
        let mut stmt = tx.prepare(
            "SELECT t.id, t.body, k.target FROM tickets t
             LEFT JOIN issues i ON i.id = t.issue_id AND i.repo_id = ?2
             LEFT JOIN ticket_links k ON k.ticket_id = t.id AND k.repo_id = ?2 AND k.kind = 'pull'
             WHERE t.project_id = ?1 AND i.id IS NULL",
        )?;
        let rows = stmt.query_map(params![project, repo], |row| {
            let (body, pull): (String, Option<String>) = (row.get(1)?, row.get(2)?);
            let number = pull.and_then(|number| number.parse().ok());
            let made = number.is_some_and(|number| body == NewTicket::pull_words(number));
            Ok((row.get::<_, i64>(0)?, made))
        })?;
        let mut made_for_a_pull = BTreeMap::new();
        for row in rows {
            let (ticket, made) = row?;
            *made_for_a_pull.entry(ticket).or_insert(false) |= made;
        }
        Ok(made_for_a_pull.into_values().all(|made| made))
    }
}

#[cfg(test)]
mod tests;
