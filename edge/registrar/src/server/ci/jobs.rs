//! `POST /ci/jobs`: a box asks how the jobs it sent are doing.

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use super::{busy, member, AppState, Auth};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Wanted {
    id: String,
    #[serde(default)]
    log_from: usize,
}

/// The question: the asking box and its jobs.
#[derive(Debug, Deserialize)]
pub(super) struct JobsReq {
    #[serde(flatten)]
    auth: Auth,
    jobs: Vec<Wanted>,
}

impl JobsReq {
    /// Answers with each job's state and the rest of its log, one question
    /// per box at a time.
    pub(super) async fn answer(State(st): State<AppState>, Json(req): Json<Self>) -> Response {
        let ci = match member(&st, &req.auth).await {
            Ok(ci) => ci,
            Err(refusal) => return *refusal,
        };
        let origin = &req.auth.appliance_id;
        let Some(_asking) = ci.ask(origin) else {
            return busy();
        };
        let wanted: Vec<(String, usize)> = req
            .jobs
            .into_iter()
            .map(|job| (job.id, job.log_from))
            .collect();
        let views = ci.jobs(origin, &wanted).await;
        Json(serde_json::json!({ "jobs": views })).into_response()
    }
}
