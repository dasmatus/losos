//! The runner socket: `losos-ci runner` (as `shared`) claims work, reports
//! on it and hands in the artifacts its jobs upload.

use super::artifacts::Artifacts;
use super::{blocking, failed, Shared};
use crate::ci::net::Report;
use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub(super) struct ClaimReq {
    #[serde(default)]
    pub(super) wait: u32,
}

#[derive(Deserialize)]
struct ReportReq {
    kind: String,
    id: String,
    #[serde(flatten)]
    report: Report,
}

/// The routes of the runner socket.
pub(super) struct Runner;

impl Runner {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/runner/claim", web::post().to(Runner::claim))
            .route("/runner/report", web::post().to(Runner::report))
            .route("/runner/artifact", web::post().to(Artifacts::keep));
    }

    async fn claim(ci: Shared, body: web::Json<ClaimReq>) -> HttpResponse {
        use base64::Engine as _;
        let ci = ci.get_ref().clone();
        let wait = body.wait.min(30);
        match blocking(move || ci.claim(wait)).await {
            Ok(Some(w)) => HttpResponse::Ok().json(json!({
                "kind": w.kind,
                "id": w.id,
                "origin": w.origin,
                "name": w.name,
                "payload": w.payload,
                "timeoutSecs": w.timeout_secs,
                "archive": base64::engine::general_purpose::STANDARD.encode(&w.archive),
            })),
            Ok(None) => HttpResponse::NoContent().finish(),
            Err(e) => failed(&e),
        }
    }

    async fn report(ci: Shared, body: web::Json<ReportReq>) -> HttpResponse {
        let ci = ci.get_ref().clone();
        let body = body.into_inner();
        match blocking(move || ci.report(&body.kind, &body.id, &body.report)).await {
            Ok(stop) => HttpResponse::Ok().json(json!({ "stop": stop })),
            Err(e) => failed(&e),
        }
    }
}
