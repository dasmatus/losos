//! `GET /ci/workflows` and `POST /ci/dispatch`: the Run button.

use super::answer::{Answer, Asked};
use super::{Page, Shared};
use crate::ci::dispatch::Ci;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_ci_core::page::{Asker, Denied};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub(super) struct RepoQuery {
    owner: String,
    repo: String,
    #[serde(default, rename = "ref")]
    git_ref: String,
}

#[derive(Deserialize)]
pub(super) struct DispatchReq {
    owner: String,
    repo: String,
    workflow: String,
    #[serde(default, rename = "ref")]
    git_ref: Option<String>,
}

impl Page {
    pub(super) async fn workflows(
        ci: Shared,
        req: HttpRequest,
        query: web::Query<RepoQuery>,
    ) -> HttpResponse {
        let who = Self::asker(&req);
        let ci = ci.get_ref().clone();
        let read = Answer::blocking(move || Self::startable(&ci, &who, &query));
        Answer::asked(read.await)
    }

    /// The workflows of a commit that have a Run button.
    fn startable(ci: &Ci, who: &Asker, asked: &RepoQuery) -> Asked {
        let (owner, repo) = (&asked.owner, &asked.repo);
        let info = ci
            .forge()
            .info(owner, repo, who.account(), &asked.git_ref)?;
        let rights = who.rights(Some(&info));
        if let Err(why) = rights.to_read(Denied::NoRepository) {
            return Ok(Err(why));
        }
        let list = match info.sha() {
            Some(sha) => Ci::dispatchable(&ci.forge().archive(owner, repo, sha)?),
            None => Vec::new(),
        };
        let list = list
            .into_iter()
            .map(|(file, name)| json!({ "file": file, "name": name }));
        Ok(Ok(json!({
            "ref": info.r#ref(),
            "sha": info.sha(),
            "canRun": rights.can_write(),
            "workflows": list.collect::<Value>(),
        })))
    }

    pub(super) async fn dispatch(
        ci: Shared,
        req: HttpRequest,
        body: web::Json<DispatchReq>,
    ) -> HttpResponse {
        let who = Self::asker(&req);
        let ci = ci.get_ref().clone();
        let started = Answer::blocking(move || Self::start(&ci, &who, &body)).await;
        // Whatever stops a start is about what was asked for.
        started.map_or_else(
            |error| Answer::say(StatusCode::BAD_REQUEST, &format!("{error:#}")),
            |started| Answer::asked(Ok(started)),
        )
    }

    fn start(ci: &Ci, who: &Asker, asked: &DispatchReq) -> Asked {
        let (owner, repo) = (&asked.owner, &asked.repo);
        let rights = Self::rights(ci, who, owner, repo);
        if let Err(why) = rights.to_change(Denied::NoRepository, Denied::RepositoryReadOnly) {
            return Ok(Err(why));
        }
        let git_ref = asked.git_ref.as_deref().unwrap_or_default();
        let id = ci.dispatch(owner, repo, &asked.workflow, git_ref, who.named("admin"))?;
        Ok(Ok(json!({ "id": id })))
    }
}
