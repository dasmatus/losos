//! `GET /ci/runs` and `GET /ci/runs/{id}`: the runs someone may see.

use super::super::db::Run;
use super::answer::{Answer, Asked};
use super::{Page, Shared};
use crate::ci::dispatch::Ci;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_ci_core::page::{Asker, Denied, RunsAsked};
use serde_json::{json, Value};

impl Page {
    pub(super) async fn runs(
        ci: Shared,
        req: HttpRequest,
        asked: web::Query<RunsAsked>,
    ) -> HttpResponse {
        let who = Self::asker(&req);
        let ci = ci.get_ref().clone();
        let read = Answer::blocking(move || Self::newest(&ci, &who, &asked));
        Answer::json(read.await)
    }

    /// The page `asked` for, without the runs `who` may not read.
    fn newest(ci: &Ci, who: &Asker, asked: &RunsAsked) -> anyhow::Result<Value> {
        let mut page = asked.page();
        while let Some((before, limit)) = page.next_read() {
            let runs = ci.store().runs(asked.repository(), before, limit)?;
            for run in &runs {
                let (owner, repo) = (run.owner(), run.repo());
                let look = || Self::rights(ci, who, owner, repo).can_read();
                if !page.may_read(owner, repo, look) {
                    continue;
                }
                let jobs = ci.store().jobs(run.id())?;
                let jobs = jobs.iter().map(
                    |job| json!({ "name": job.name(), "state": job.state(), "runner": job.runner() }),
                );
                let mut shown = serde_json::to_value(run)?;
                shown["jobs"] = jobs.collect();
                page.keep(shown);
            }
            page.after(runs.last().map(Run::id));
        }
        Ok(json!({ "runs": page.runs() }))
    }

    pub(super) async fn run(ci: Shared, req: HttpRequest, path: web::Path<i64>) -> HttpResponse {
        let who = Self::asker(&req);
        let id = path.into_inner();
        let ci = ci.get_ref().clone();
        let read = Answer::blocking(move || Self::whole(&ci, &who, id));
        Answer::asked(read.await)
    }

    /// A run with its jobs and artifacts.
    fn whole(ci: &Ci, who: &Asker, id: i64) -> Asked {
        let Some(run) = ci.store().run(id)? else {
            return Ok(Err(Denied::NoRun));
        };
        let rights = Self::rights(ci, who, run.owner(), run.repo());
        if let Err(why) = rights.to_read(Denied::NoRun) {
            return Ok(Err(why));
        }
        let mut shown = serde_json::to_value(&run)?;
        shown["jobs"] = serde_json::to_value(ci.store().jobs(id)?)?;
        shown["artifacts"] = serde_json::to_value(ci.run_artifacts(id)?)?;
        shown["canChange"] = json!(rights.can_write());
        Ok(Ok(shown))
    }
}
