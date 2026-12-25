//! A job as its buyer sees it. The box it runs on is left out, as it is
//! from the shelf.

use crate::market::ComputeDraw;
use losos_jobs::{Ask, Outcome, Rules, State};
use serde::Serialize;

use crate::market::RentedJob;

/// A buyer's jobs, and what this edge lets the next one use.
#[derive(Debug, Serialize, losos_fields::Fields)]
#[fields(new)]
pub(super) struct JobsView {
    rules: Rules,
    jobs: Vec<JobView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct JobView {
    id: String,
    state: State,
    outcome: Option<Outcome>,
    #[serde(flatten)]
    ask: Ask,
    created_at: u64,
    started_at: Option<u64>,
    ended_at: Option<u64>,
    exit_code: Option<i64>,
    why: Option<String>,
    /// The order that pays; none on the buyer's own box.
    order: Option<String>,
    vcpu_hours_drawn: u64,
    /// What it cost in the end, once it has ended.
    vcpu_hours_charged: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    logs: Option<String>,
}

impl JobView {
    pub(super) fn of(job: &RentedJob, logs: Option<String>) -> Self {
        let record = job.record();
        Self {
            id: record.id().clone(),
            state: record.state(),
            outcome: record.outcome(),
            ask: record.ask().clone(),
            created_at: record.created_at(),
            started_at: record.started_at(),
            ended_at: record.ended_at(),
            exit_code: record.exit_code(),
            why: record.why().clone(),
            order: job.paid().as_ref().map(|draw| draw.order_id().clone()),
            vcpu_hours_drawn: job.paid().as_ref().map_or(0, ComputeDraw::vcpu_hours),
            vcpu_hours_charged: job.charged(),
            logs,
        }
    }
}
