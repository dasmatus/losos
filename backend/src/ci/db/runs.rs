//! The table of runs.

use super::rows::Columns;
use super::{NewRun, Run, Store};
use losos_db::{params, OptionalExtension};
use losos_states::State;

impl Store {
    /// A new run, numbered after the last one of the same workflow.
    pub(crate) fn create_run(
        &self,
        new: &NewRun<'_>,
        state: State,
        message: &str,
    ) -> anyhow::Result<i64> {
        let conn = self.conn();
        let number: i64 = conn.query_row(
            "SELECT COALESCE(MAX(number), 0) + 1 FROM runs
             WHERE owner = ?1 AND repo = ?2 AND workflow_file = ?3",
            params![new.owner(), new.repo(), new.workflow_file()],
            |row| row.get(0),
        )?;
        let now = Self::now();
        let done = state.is_over().then_some(now);
        conn.execute(
            "INSERT INTO runs (owner, repo, private, workflow_file, workflow_name, workflow_text,
               number, event, event_json, sha, git_ref, title, actor, state, message, created, finished)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                new.owner(),
                new.repo(),
                new.private(),
                new.workflow_file(),
                new.workflow_name(),
                new.workflow_text(),
                number,
                new.event(),
                new.event_json(),
                new.sha(),
                new.git_ref(),
                new.title(),
                new.actor(),
                state.as_str(),
                message,
                now,
                done
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub(crate) fn run(&self, id: i64) -> anyhow::Result<Option<Run>> {
        Ok(self
            .conn()
            .query_row(
                &format!("SELECT {} FROM runs WHERE id = ?1", Columns::Run),
                params![id],
                Self::run_row,
            )
            .optional()?)
    }

    /// The newest runs first, `before` an id for the next page.
    pub(crate) fn runs(
        &self,
        repo: Option<(&str, &str)>,
        before: Option<i64>,
        limit: u32,
    ) -> anyhow::Result<Vec<Run>> {
        let conn = self.conn();
        let before = before.unwrap_or(i64::MAX);
        let mut out = Vec::new();
        if let Some((owner, name)) = repo {
            let mut stmt = conn.prepare(&format!(
                "SELECT {} FROM runs WHERE owner = ?1 AND repo = ?2 AND id < ?3
                 ORDER BY id DESC LIMIT ?4",
                Columns::Run
            ))?;
            for run in stmt.query_map(params![owner, name, before, limit], Self::run_row)? {
                out.push(run?);
            }
        } else {
            let mut stmt = conn.prepare(&format!(
                "SELECT {} FROM runs WHERE id < ?1 ORDER BY id DESC LIMIT ?2",
                Columns::Run
            ))?;
            for run in stmt.query_map(params![before, limit], Self::run_row)? {
                out.push(run?);
            }
        }
        Ok(out)
    }

    /// Runs that are not over yet, oldest first.
    pub(crate) fn active_runs(&self) -> anyhow::Result<Vec<Run>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {} FROM runs WHERE state IN ('queued', 'running') ORDER BY id",
            Columns::Run
        ))?;
        let rows = stmt.query_map([], Self::run_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub(crate) fn set_run_state(&self, id: i64, state: State, message: &str) -> anyhow::Result<()> {
        let now = Self::now();
        self.conn().execute(
            "UPDATE runs SET state = ?2, message = ?3,
               started = CASE WHEN ?2 = 'running' THEN COALESCE(started, ?4) ELSE started END,
               finished = CASE WHEN ?2 IN ('success','failure','cancelled','skipped','error')
                          THEN COALESCE(finished, ?4) ELSE NULL END
             WHERE id = ?1",
            params![id, state.as_str(), message, now],
        )?;
        Ok(())
    }

    /// Runs over and older than `before`, with their jobs, for the
    /// housekeeping pass. Returns the job ids, whose logs go too.
    pub(crate) fn forget_before(&self, before: i64) -> anyhow::Result<Vec<i64>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT jobs.id FROM jobs JOIN runs ON runs.id = jobs.run_id
             WHERE runs.finished IS NOT NULL AND runs.finished < ?1",
        )?;
        let ids = stmt
            .query_map(params![before], |row| row.get(0))?
            .collect::<Result<Vec<i64>, _>>()?;
        conn.execute(
            "DELETE FROM runs WHERE finished IS NOT NULL AND finished < ?1",
            params![before],
        )?;
        Ok(ids)
    }
}
