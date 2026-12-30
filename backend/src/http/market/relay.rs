//! Passing a market call on to the edge.

use crate::http::gate::Gate;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::io_backend::IoLosos;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// Passing a market call on to the edge.
pub(in crate::http) struct MarketRelay;

impl MarketRelay {
    /// `GET /api/market`: the market as this box sees it: the shelf and its own
    /// account, or `{"available": false}` when it is not offered here.
    // Relayed to the edge because the pages cannot call it themselves; see
    // `backend/src/market.rs`. Unavailable is a 200, not a 404, because the SPA
    // latches a 404 as "this box does not serve the route" for the whole session.
    pub(in crate::http) async fn get_market(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Self::relayed(&api, &req, "/api/market", false, crate::losos::cmd_market).await
    }

    /// A call the box relays to its edge, run on a blocking thread and outside the
    /// state lock. It only reads the box's edge status and asks the edge, and the
    /// edge can take its time (a tap confirm reads the chain): held under the lock
    /// on a request thread, it kept every other call waiting until actix gave
    /// them a 408.
    pub(in crate::http) async fn relayed(
        api: &web::Data<Api>,
        req: &HttpRequest,
        route: &str,
        mutating: bool,
        work: impl FnOnce(&mut IoLosos) -> anyhow::Result<serde_json::Value> + Send + 'static,
    ) -> HttpResponse {
        Self::relayed_then(api, req, route, mutating, work, |_, _, _| {}).await
    }

    /// [`Self::relayed`], with `then` shown the caller and the edge's answer before
    /// it goes back.
    pub(in crate::http) async fn relayed_then(
        api: &web::Data<Api>,
        req: &HttpRequest,
        route: &str,
        mutating: bool,
        work: impl FnOnce(&mut IoLosos) -> anyhow::Result<serde_json::Value> + Send + 'static,
        then: impl FnOnce(&Api, &Principal, &serde_json::Value),
    ) -> HttpResponse {
        let who = match Gate::gate_at(api, req, route, None, mutating) {
            Ok(who) => who,
            Err(refused) => return *refused,
        };
        let worker = api.clone();
        let resp = match web::block(move || work(&mut worker.backend.clone())).await {
            Ok(Ok(v)) => {
                then(api, &who, &v);
                HttpResponse::Ok().json(v)
            }
            Ok(Err(e)) => Reply::error_response(&e),
            Err(e) => {
                tracing::error!(error = %e, "the edge call did not finish");
                Reply::err(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
            }
        };
        if mutating {
            Guard::audit_outcome(api, req, route, &resp, &who);
        }
        resp
    }

    /// The `POST /api/market/*` actions. The body is parsed by hand and the 400s
    /// name the field, never echoing what was sent.
    pub(in crate::http) async fn post_market(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
        route: &'static str,
        build: fn(&serde_json::Value) -> Option<crate::market::Op>,
    ) -> HttpResponse {
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        match build(&doc) {
            Some(op) => {
                Self::relayed(&api, &req, route, true, move |b| {
                    crate::losos::cmd_market_op(b, &op)
                })
                .await
            }
            None => {
                Guard::guarded(&api, &req, route, true, || {
                    Reply::err(
                        StatusCode::BAD_REQUEST,
                        "the request body is missing a required field",
                    )
                })
                .await
            }
        }
    }
}
