//! `GET /ci/jobs/{id}/log`: a job's log, from where the page left off.

use super::answer::{Answer, Asked};
use super::{Page, Shared};
use crate::ci::dispatch::Ci;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_ci_core::page::{Asker, Denied};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub(super) struct LogQuery {
    #[serde(default)]
    from: u64,
}

impl Page {
    pub(super) async fn log(
        ci: Shared,
        req: HttpRequest,
        path: web::Path<i64>,
        query: web::Query<LogQuery>,
    ) -> HttpResponse {
        let who = Self::asker(&req);
        let (id, from) = (path.into_inner(), query.from);
        let ci = ci.get_ref().clone();
        let read = Answer::blocking(move || Self::log_from(&ci, &who, id, from));
        Answer::asked(read.await)
    }

    fn log_from(ci: &Ci, who: &Asker, id: i64, from: u64) -> Asked {
        let Some(job) = ci.store().job(id)? else {
            return Ok(Err(Denied::NoJob));
        };
        let Some(run) = ci.store().run(job.run_id())? else {
            return Ok(Err(Denied::NoJob));
        };
        let rights = Self::rights(ci, who, run.owner(), run.repo());
        if let Err(why) = rights.to_read(Denied::NoJob) {
            return Ok(Err(why));
        }
        // The stored job's id, not the one in the address: the log's path
        // is built only from what the database holds.
        let text = ci.read_log(job.id(), from);
        Ok(Ok(json!({
            "state": job.state(),
            "from": from,
            "next": from + text.len() as u64,
            "text": text,
        })))
    }
}
