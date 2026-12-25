//! `POST /ci/runs/{id}/{cancel,rerun}`: stopping a run, or starting it
//! again.

use super::answer::{Answer, Asked};
use super::{Page, Shared};
use crate::ci::dispatch::Ci;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_ci_core::page::{Asker, Denied};
use serde_json::json;

/// What happens to the run.
#[derive(Clone, Copy)]
enum Change {
    Cancel,
    Rerun,
}

impl Page {
    pub(super) async fn cancel(ci: Shared, req: HttpRequest, path: web::Path<i64>) -> HttpResponse {
        Self::change(ci, req, path.into_inner(), Change::Cancel).await
    }

    pub(super) async fn rerun(ci: Shared, req: HttpRequest, path: web::Path<i64>) -> HttpResponse {
        Self::change(ci, req, path.into_inner(), Change::Rerun).await
    }

    async fn change(ci: Shared, req: HttpRequest, id: i64, change: Change) -> HttpResponse {
        let who = Self::asker(&req);
        let ci = ci.get_ref().clone();
        let changed = Answer::blocking(move || change.make(&ci, &who, id));
        Answer::asked(changed.await)
    }
}

impl Change {
    fn make(self, ci: &Ci, who: &Asker, id: i64) -> Asked {
        let Some(run) = ci.store().run(id)? else {
            return Ok(Err(Denied::NoRun));
        };
        let rights = Page::rights(ci, who, run.owner(), run.repo());
        if let Err(why) = rights.to_change(Denied::NoRun, Denied::RunReadOnly) {
            return Ok(Err(why));
        }
        let by = who.named("the administrator");
        let id = match self {
            Self::Rerun => ci.rerun(id, by)?,
            Self::Cancel => {
                ci.cancel_run(id, by)?;
                id
            }
        };
        Ok(Ok(json!({ "id": id })))
    }
}
