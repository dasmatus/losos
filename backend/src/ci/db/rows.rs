//! A row of the tables as a run or a job.

use super::{Job, Run, Store};
use losos_db::Row;
use losos_states::State;
use serde_json::Value;
use std::fmt;

/// The columns a query reads, in the order the rows below take them.
pub(super) enum Columns {
    Run,
    Job,
}

impl fmt::Display for Columns {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Run => {
                "id, owner, repo, private, workflow_file, workflow_name, workflow_text, \
     number, event, event_json, sha, git_ref, title, actor, state, message, created, started, finished"
            }
            Self::Job => {
                "id, run_id, job_key, name, matrix_json, state, placement, edge_id, runner, \
     exit_code, outputs_json, payload_json, continue_on_error, log_len, created, started, finished"
            }
        })
    }
}

impl Store {
    pub(super) fn run_row(row: &Row<'_>) -> losos_db::Result<Run> {
        Ok(Run::build()
            .id(row.get(0)?)
            .owner(row.get(1)?)
            .repo(row.get(2)?)
            .private(row.get(3)?)
            .workflow_file(row.get(4)?)
            .workflow_name(row.get(5)?)
            .workflow_text(row.get(6)?)
            .number(row.get(7)?)
            .event(row.get(8)?)
            .event_json(row.get(9)?)
            .sha(row.get(10)?)
            .git_ref(row.get(11)?)
            .title(row.get(12)?)
            .actor(row.get(13)?)
            .state(State::read(&row.get::<_, String>(14)?))
            .message(row.get(15)?)
            .created(row.get(16)?)
            .started(row.get(17)?)
            .finished(row.get(18)?)
            .done())
    }

    pub(super) fn job_row(row: &Row<'_>) -> losos_db::Result<Job> {
        Ok(Job::build()
            .id(row.get(0)?)
            .run_id(row.get(1)?)
            .key(row.get(2)?)
            .name(row.get(3)?)
            .matrix(Job::object(&row.get::<_, String>(4)?))
            .state(State::read(&row.get::<_, String>(5)?))
            .placement(row.get(6)?)
            .edge_id(row.get(7)?)
            .runner(row.get(8)?)
            .exit_code(row.get(9)?)
            .outputs(Job::object(&row.get::<_, String>(10)?))
            .payload(serde_json::from_str(&row.get::<_, String>(11)?).unwrap_or(Value::Null))
            .continue_on_error(row.get(12)?)
            .log_len(row.get(13)?)
            .created(row.get(14)?)
            .started(row.get(15)?)
            .finished(row.get(16)?)
            .done())
    }
}
