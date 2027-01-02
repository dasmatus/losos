//! How far each import from another forge is, and the rows it writes. What is
//! brought over keeps its number, its author's name and its dates.

use super::{params, Store};
use losos_db::OptionalExtension;
use losos_forge_core::import::{Phase, Progress, Source, Trouble};

mod rows;

pub(crate) use rows::Rows;

impl Store {
    pub(crate) fn start_import(&self, repo_id: i64, source: &Source) -> anyhow::Result<()> {
        self.conn().execute(
            "INSERT INTO imports (repo_id, source, phase, created) VALUES (?1, ?2, ?3, ?4)",
            params![
                repo_id,
                source.text(),
                Phase::Waiting.as_str(),
                crate::forge::now()
            ],
        )?;
        Ok(())
    }

    pub(crate) fn set_import(&self, repo_id: i64, phase: Phase) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE imports SET phase = ?2 WHERE repo_id = ?1",
            params![repo_id, phase.as_str()],
        )?;
        Ok(())
    }

    pub(crate) fn stop_import(&self, repo_id: i64, trouble: Trouble) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE imports SET phase = ?2, trouble = ?3 WHERE repo_id = ?1",
            params![repo_id, Phase::Failed.as_str(), trouble.as_str()],
        )?;
        Ok(())
    }

    /// The imports that were running when the box went down have stopped.
    pub(crate) fn stop_imports(&self) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE imports SET phase = ?1, trouble = ?2 WHERE phase NOT IN (?1, ?3)",
            params![
                Phase::Failed.as_str(),
                Trouble::Restart.as_str(),
                Phase::Done.as_str()
            ],
        )?;
        Ok(())
    }

    /// How far the import of a repository is; `None` when it was not
    /// imported, or all of it is here.
    pub(crate) fn import_of(&self, repo_id: i64) -> anyhow::Result<Option<Progress>> {
        let conn = self.conn();
        let found = conn.query_row(
            "SELECT source, phase, count, trouble FROM imports WHERE repo_id = ?1 AND phase <> ?2",
            params![repo_id, Phase::Done.as_str()],
            |row| {
                let (phase, trouble): (String, Option<String>) = (row.get(1)?, row.get(3)?);
                let source: String = row.get(0)?;
                Ok(Progress::build()
                    .site(Source::called_in(&source).into())
                    .source(source)
                    .phase(Phase::parse(&phase).unwrap_or(Phase::Failed))
                    .count(row.get(2)?)
                    .trouble(trouble.as_deref().map(Trouble::parse))
                    .done())
            },
        );
        Ok(found.optional()?)
    }
}
