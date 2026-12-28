//! Joined LosOS Desktop computers, asking for jobs and reporting them
//! through lososd.

use super::super::net::Report;
use super::answer::Answer;
use super::Shared;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_ci_core::page::{ClaimWait, JobId};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub(super) struct DesktopReportReq {
    id: String,
    #[serde(flatten)]
    report: Report,
}

/// The runner routes of a computer.
pub(super) struct Desktop;

impl Desktop {
    /// The computer lososd relays for (`X-Losos-Desktop`, from the directory
    /// token it checked). The ci plugin never sends that header and always
    /// sends `X-Losos-Person`, so a person relayed through `/api/ci/*` is
    /// never taken for a computer.
    fn computer(req: &HttpRequest) -> Option<String> {
        if req.headers().contains_key("x-losos-person") {
            return None;
        }
        let name = req.headers().get("x-losos-desktop")?.to_str().ok()?.trim();
        (!name.is_empty()).then(|| name.to_string())
    }

    pub(super) async fn claim(
        ci: Shared,
        req: HttpRequest,
        body: web::Json<ClaimWait>,
    ) -> HttpResponse {
        let Some(computer) = Self::computer(&req) else {
            return Answer::say(StatusCode::FORBIDDEN, "only lososd asks for a computer");
        };
        let ci = ci.get_ref().clone();
        let wait = body.seconds();
        match Answer::blocking(move || ci.claim_desktop(&computer, wait)).await {
            Ok(Some(w)) => HttpResponse::Ok().json(json!({
                "id": w.id(),
                "name": w.name(),
                "payload": w.payload(),
                "timeoutSecs": w.timeout_secs(),
            })),
            Ok(None) => HttpResponse::NoContent().finish(),
            Err(e) => Answer::failed(&e),
        }
    }

    pub(super) async fn report(
        ci: Shared,
        req: HttpRequest,
        body: web::Json<DesktopReportReq>,
    ) -> HttpResponse {
        let Some(computer) = Self::computer(&req) else {
            return Answer::say(StatusCode::FORBIDDEN, "only lososd reports for a computer");
        };
        let body = body.into_inner();
        let Some(id) = JobId::read(&body.id) else {
            return Answer::say(StatusCode::BAD_REQUEST, "invalid job id");
        };
        let ci = ci.get_ref().clone();
        match Answer::blocking(move || ci.report_desktop(&computer, id, &body.report)).await {
            Ok(stop) => HttpResponse::Ok().json(json!({ "stop": stop })),
            Err(e) => Answer::say(StatusCode::FORBIDDEN, &format!("{e:#}")),
        }
    }
}
