//! `/api/market/jobs`: jobs rented from the mesh, relayed to the edge.

use super::Api;
use crate::http::asked::Asked;
use crate::http::market::relay::MarketRelay;
use crate::market::{Compute, Op};
use crate::sent::Sent;
use actix_web::{web, HttpRequest, HttpResponse};

impl super::Routes {
    /// The jobs this box rents on the mesh.
    pub(super) fn market_jobs(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/market/jobs", web::get().to(Self::get_rented))
            .route("/api/market/jobs", web::post().to(Self::post_rent))
            .route(
                "/api/market/jobs/logs",
                web::post().to(Self::post_rented_logs),
            )
            .route(
                "/api/market/jobs/stop",
                web::post().to(Self::post_rented_stop),
            );
    }

    async fn get_rented(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        MarketRelay::relayed(&api, &req, "/api/market/jobs", false, |losos| {
            crate::losos::cmd_market_op(losos, &Op::Compute(Compute::Jobs))
        })
        .await
    }

    async fn post_rent(api: web::Data<Api>, req: HttpRequest, body: web::Bytes) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/jobs", |doc| {
            Some(Op::Compute(Compute::Rent {
                ask: Sent::read(doc.clone()).ok()?,
                paid: doc["paid"].as_bool().unwrap_or(false),
            }))
        })
        .await
    }

    async fn post_rented_logs(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/jobs/logs", |doc| {
            let job = Asked::field_str(doc, "job")?;
            Some(Op::Compute(Compute::Logs { job }))
        })
        .await
    }

    async fn post_rented_stop(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/jobs/stop", |doc| {
            let job = Asked::field_str(doc, "job")?;
            Some(Op::Compute(Compute::Stop { job }))
        })
        .await
    }
}
