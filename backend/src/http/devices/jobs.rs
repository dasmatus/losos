//! Jobs a joined computer hands to Mesh CI.

use crate::http::gate::Gate;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// Jobs a joined computer hands to Mesh CI.
pub(in crate::http) struct ComputerJobs;

impl ComputerJobs {
    /// Where `losos-ci` answers lososd (`backend/src/ci/api.rs`'s page socket).
    fn ci_socket() -> std::path::PathBuf {
        std::env::var_os("LOSOS_CI_SOCKET")
            .map_or_else(|| "/run/losos-ci/api.sock".into(), Into::into)
    }

    /// `POST /api/directory/jobs/claim` and `/report`: a joined computer's
    /// Mesh CI jobs (`runs-on: [losos-desktop, <computer>]`), relayed to
    /// `losos-ci` as that computer. Only the computer's own token: the
    /// computer's name comes from the token lososd checked, never from the
    /// request. A claim waits up to 15 s for work, off lososd's workers.
    pub(in crate::http) async fn post_directory_jobs(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let (route, target) = if req.path() == crate::directory::JOBS_CLAIM_ROUTE {
            (crate::directory::JOBS_CLAIM_ROUTE, "/ci/desktop/claim")
        } else {
            (crate::directory::JOBS_REPORT_ROUTE, "/ci/desktop/report")
        };
        let computer = match Gate::gate_at(&api, &req, route, None, false) {
            Ok(Principal::Directory(computer)) => computer.device().clone(),
            Ok(_) => {
                return Reply::err(
                    StatusCode::FORBIDDEN,
                    "only a joined computer asks for its own jobs",
                )
            }
            Err(refused) => return *refused,
        };
        let body = if target == "/ci/desktop/claim" {
            serde_json::json!({ "wait": 15 }).to_string().into_bytes()
        } else {
            body.to_vec()
        };
        let answer = web::block(move || {
            crate::ci::net::Unix::unix_http_with(
                &Self::ci_socket(),
                "POST",
                target,
                &[
                    ("Content-Type", "application/json"),
                    ("X-Losos-Desktop", &computer),
                ],
                &body,
                1024 * 1024,
                std::time::Duration::from_secs(40),
            )
        })
        .await;
        match answer {
            Ok(Ok((204, _))) => HttpResponse::NoContent().finish(),
            Ok(Ok((code, body))) => {
                HttpResponse::build(StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY))
                    .content_type("application/json")
                    .body(body)
            }
            // No socket: this box runs no Mesh CI, so there is never work.
            Ok(Err(e)) => {
                tracing::debug!("losos-ci did not answer: {e:#}");
                HttpResponse::NoContent().finish()
            }
            Err(e) => Reply::err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }
}
