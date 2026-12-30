//! The pull requests one says it replaces, and who wrote so.

use super::{params, Store};

/// One pull request to close, where it is, and who said so.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub(crate) struct Said {
    replaced_id: i64,
    repo_id: i64,
    number: i64,
    writer_id: i64,
}

impl Store {
    pub(crate) fn replacements(&self, pull_id: i64) -> anyhow::Result<Vec<Said>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT r.replaced_id, i.repo_id, i.number, r.said_by
             FROM pull_replacements r JOIN issues i ON i.id = r.replaced_id
             WHERE r.pull_id = ?1 ORDER BY r.replaced_id",
        )?;
        let rows = stmt.query_map([pull_id], |row| {
            Ok(Said::build()
                .replaced_id(row.get(0)?)
                .repo_id(row.get(1)?)
                .number(row.get(2)?)
                .writer_id(row.get(3)?)
                .done())
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// What `pull_id` replaces from now on, `(pull request, who wrote it)`,
    /// in place of what it said before.
    pub(crate) fn set_replacements(&self, pull_id: i64, said: &[(i64, i64)]) -> anyhow::Result<()> {
        let mut conn = self.conn();
        let tx = conn.write()?;
        tx.execute(
            "DELETE FROM pull_replacements WHERE pull_id = ?1",
            [pull_id],
        )?;
        for (replaced_id, writer_id) in said {
            tx.execute(
                "INSERT INTO pull_replacements (pull_id, replaced_id, said_by)
                 VALUES (?1, ?2, ?3)",
                params![pull_id, replaced_id, writer_id],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}
