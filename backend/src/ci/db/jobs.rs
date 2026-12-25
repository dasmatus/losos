//! The table of jobs.

use super::rows::Columns;
use super::{Job, NewJob, Store};
use losos_db::{params, OptionalExtension};
use losos_states::State;
use serde_json::{Map, Value};

impl Store {
    /// A job of `run`, in the state it starts in.
    pub(crate) fn add_job(&self, run: i64, job: &NewJob<'_>) -> anyhow::Result<i64> {
        let NewJob {
            key,
            name,
            matrix,
            state,
            placement,
            payload,
            continue_on_error,
        } = *job;
        let conn = self.conn();
        let now = Self::now();
        conn.execute(
            "INSERT INTO jobs (run_id, job_key, name, matrix_json, state, placement, payload_json,
               continue_on_error, created, finished)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                run,
                key,
                name,
                serde_json::to_string(matrix)?,
                state.as_str(),
                placement,
                serde_json::to_string(payload)?,
                continue_on_error,
                now,
                state.is_over().then_some(now)
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub(crate) fn job(&self, id: i64) -> anyhow::Result<Option<Job>> {
        Ok(self
            .conn()
            .query_row(
                &format!("SELECT {} FROM jobs WHERE id = ?1", Columns::Job),
                params![id],
                Self::job_row,
            )
            .optional()?)
    }

    pub(crate) fn jobs(&self, run: i64) -> anyhow::Result<Vec<Job>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {} FROM jobs WHERE run_id = ?1 ORDER BY id",
            Columns::Job
        ))?;
        let rows = stmt.query_map(params![run], Self::job_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The oldest job waiting for this box's own runner.
    pub(crate) fn take_box_job(&self, runner: &str) -> anyhow::Result<Option<Job>> {
        self.take_placed_job("box", runner)
    }

    /// The oldest queued job placed `placement`, marked running on `runner`
    /// in the same statement so two runners never take one job.
    pub(crate) fn take_placed_job(
        &self,
        placement: &str,
        runner: &str,
    ) -> anyhow::Result<Option<Job>> {
        let conn = self.conn();
        let id: Option<i64> = conn
            .query_row(
                "UPDATE jobs SET state = 'running', runner = ?2, started = ?3
                 WHERE id = (SELECT id FROM jobs WHERE state = 'queued' AND placement = ?1
                             ORDER BY id LIMIT 1)
                 RETURNING id",
                params![placement, runner, Self::now()],
                |row| row.get(0),
            )
            .optional()?;
        drop(conn);
        match id {
            Some(id) => self.job(id),
            None => Ok(None),
        }
    }

    /// What the edge or the runner said about a job.
    pub(crate) fn set_job_state(
        &self,
        id: i64,
        state: State,
        runner: Option<&str>,
        exit_code: Option<i64>,
        outputs: Option<&Map<String, Value>>,
    ) -> anyhow::Result<()> {
        let now = Self::now();
        let outputs = outputs.map(serde_json::to_string).transpose()?;
        self.conn().execute(
            "UPDATE jobs SET state = ?2,
               runner = COALESCE(?3, runner),
               exit_code = COALESCE(?4, exit_code),
               outputs_json = COALESCE(?5, outputs_json),
               started = CASE WHEN ?2 = 'running' THEN COALESCE(started, ?6) ELSE started END,
               finished = CASE WHEN ?2 IN ('success','failure','cancelled','skipped','error')
                          THEN COALESCE(finished, ?6) ELSE NULL END
             WHERE id = ?1",
            params![id, state.as_str(), runner, exit_code, outputs, now],
        )?;
        Ok(())
    }

    pub(crate) fn set_job_edge_id(&self, id: i64, edge_id: &str) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE jobs SET edge_id = ?2 WHERE id = ?1",
            params![id, edge_id],
        )?;
        Ok(())
    }

    pub(crate) fn set_placement(&self, id: i64, placement: &str) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE jobs SET placement = ?2 WHERE id = ?1",
            params![id, placement],
        )?;
        Ok(())
    }

    /// Jobs on the edge's queue that are not over, whatever their run.
    pub(crate) fn open_mesh_jobs(&self) -> anyhow::Result<Vec<Job>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {} FROM jobs WHERE placement = 'mesh' AND edge_id IS NOT NULL
               AND state IN ('queued', 'running') ORDER BY id",
            Columns::Job
        ))?;
        let rows = stmt.query_map([], Self::job_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub(crate) fn set_log_len(&self, id: i64, len: i64) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE jobs SET log_len = ?2 WHERE id = ?1",
            params![id, len],
        )?;
        Ok(())
    }
}
