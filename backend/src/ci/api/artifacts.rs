//! The artifact routes: the runner's `POST /runner/artifact`, which keeps
//! a build output with its run, and the page's
//! `GET /ci/runs/{id}/artifacts/{name}`, which hands it to someone who may
//! read the repository.

use super::answer::{Answer, Asked};
use super::{Page, Shared};
use crate::ci::dispatch::Ci;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_ci_core::page::{Asker, Denied};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct KeepReq {
    kind: String,
    id: String,
    name: String,
    /// The gzipped tar, base64.
    data: String,
}

/// The artifact routes.
pub(super) struct Artifacts;

impl Artifacts {
    /// The runner hands over an artifact of the job it runs.
    pub(super) async fn keep(ci: Shared, body: web::Json<KeepReq>) -> HttpResponse {
        use base64::Engine as _;
        let ci = ci.get_ref().clone();
        let body = body.into_inner();
        let Ok(data) = base64::engine::general_purpose::STANDARD.decode(body.data.as_bytes())
        else {
            return Answer::say(StatusCode::BAD_REQUEST, "The artifact is base64.");
        };
        match Answer::blocking(move || ci.keep_artifact(&body.kind, &body.id, &body.name, &data))
            .await
        {
            Ok(()) => HttpResponse::NoContent().finish(),
            Err(e) => Answer::say(StatusCode::BAD_REQUEST, &format!("{e:#}")),
        }
    }

    /// One artifact of a run, as the gzipped tar it is kept as.
    pub(super) async fn download(
        ci: Shared,
        req: HttpRequest,
        path: web::Path<(i64, String)>,
    ) -> HttpResponse {
        let who = Page::asker(&req);
        let (id, name) = path.into_inner();
        let ci = ci.get_ref().clone();
        match Answer::blocking(move || Self::kept(&ci, &who, id, &name)).await {
            Ok(Ok(bytes)) => HttpResponse::Ok()
                .content_type("application/gzip")
                .body(bytes),
            Ok(Err(why)) => Answer::denied(why),
            Err(e) => Answer::failed(&e),
        }
    }

    fn kept(ci: &Ci, who: &Asker, id: i64, name: &str) -> Asked<Vec<u8>> {
        let Some(run) = ci.store().run(id)? else {
            return Ok(Err(Denied::NoArtifact));
        };
        let rights = Page::rights(ci, who, run.owner(), run.repo());
        if let Err(why) = rights.to_read(Denied::NoArtifact) {
            return Ok(Err(why));
        }
        let kept = ci.run_artifacts(id)?;
        let Some(artifact) = kept.iter().find(|artifact| *artifact.name() == name) else {
            return Ok(Err(Denied::NoArtifact));
        };
        let path = ci.artifacts().path(artifact.job(), artifact.name());
        let bytes = path.map(std::fs::read).transpose()?;
        Ok(bytes.ok_or(Denied::NoArtifact))
    }
}
