//! The artifact routes: the runner's `POST /runner/artifact`, which keeps
//! a build output with its run, and the page's
//! `GET /ci/runs/{id}/artifacts/{name}`, which hands it to someone who may
//! read the repository.

use super::{access, blocking, failed, person, say, Shared};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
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
            return say(StatusCode::BAD_REQUEST, "The artifact is base64.");
        };
        match blocking(move || ci.keep_artifact(&body.kind, &body.id, &body.name, &data)).await {
            Ok(()) => HttpResponse::NoContent().finish(),
            Err(e) => say(StatusCode::BAD_REQUEST, &format!("{e:#}")),
        }
    }

    /// One artifact of a run, as the gzipped tar it is kept as.
    pub(super) async fn download(
        ci: Shared,
        req: HttpRequest,
        path: web::Path<(i64, String)>,
    ) -> HttpResponse {
        let who = person(&req);
        let (id, name) = path.into_inner();
        let ci = ci.get_ref().clone();
        let file = blocking(move || {
            let Some(run) = ci.store.run(id)? else {
                return Ok(None);
            };
            if !access(&ci, &who, &run.owner, &run.repo).0 {
                return Ok(None);
            }
            let kept = ci.run_artifacts(id)?;
            let Some(a) = kept.iter().find(|a| a.name == name) else {
                return Ok(None);
            };
            let path = ci.artifacts().path(a.job, &a.name);
            Ok(path.map(std::fs::read).transpose()?)
        })
        .await;
        match file {
            Ok(Some(bytes)) => HttpResponse::Ok()
                .content_type("application/gzip")
                .body(bytes),
            Ok(None) => say(StatusCode::NOT_FOUND, "There is no such artifact."),
            Err(e) => failed(&e),
        }
    }
}
