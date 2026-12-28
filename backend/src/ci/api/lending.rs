//! `GET /ci` and `PUT /ci/runner`: what this box runs for the mesh.

use super::answer::Answer;
use super::{Page, Shared};
use crate::ci::dispatch::Lend;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_ci_core::page::Denied;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub(super) struct LendReq {
    lend: String,
}

impl Page {
    pub(super) async fn overview(ci: Shared, req: HttpRequest) -> HttpResponse {
        let who = Self::asker(&req);
        let ci = ci.get_ref().clone();
        let read = Answer::blocking(move || {
            let window = ci.window().as_ref();
            Ok(json!({
                "box": ci.box_id(),
                "lend": ci.lend().as_str(),
                "lendingNow": ci.lending_now(),
                "window": window.map(|(start, end)| json!({ "start": start, "end": end })),
                "mesh": ci.mesh().reachable(),
                "privateOnMesh": ci.private_on_mesh(),
                "canChange": who.admin(),
            }))
        });
        Answer::json(read.await)
    }

    pub(super) async fn set_lend(
        ci: Shared,
        req: HttpRequest,
        body: web::Json<LendReq>,
    ) -> HttpResponse {
        if !Self::asker(&req).admin() {
            return Answer::denied(Denied::LendingNotYours);
        }
        let Some(lend) = Lend::parse(&body.lend) else {
            return Answer::say(StatusCode::BAD_REQUEST, "lend is always, window or never.");
        };
        let ci = ci.get_ref().clone();
        let set = Answer::blocking(move || {
            ci.set_lend(lend)?;
            Ok(json!({ "lend": lend.as_str() }))
        });
        Answer::json(set.await)
    }
}
