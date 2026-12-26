//! Models on lent memory: their price and the taps that pay for them.

// Pay as you go through the edge (`edge/registrar/src/server/llm.rs`): the
// pane quotes a meter, the owner's wallet opens its taps in the escrow, and
// each answer is billed per token. Field names are the edge's own.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::market::relay::MarketRelay;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};

/// Models on lent memory: their price and the taps that pay for them.
pub(in crate::http) struct ModelTaps;

impl ModelTaps {
    /// `POST /api/market/llm/models` `{network?}`: the models, this box's
    /// meters, balances and lending, or `{"available": false}`.
    pub(in crate::http) async fn post_market_llm_models(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        let network = Asked::field_str(&doc, "network");
        if crate::ai::disable() {
            return Guard::guarded(&api, &req, "/api/market/llm/models", false, || {
                HttpResponse::Ok().json(serde_json::json!({ "available": false }))
            })
            .await;
        }
        MarketRelay::relayed(&api, &req, "/api/market/llm/models", false, move |b| {
            crate::losos::cmd_llm_models(b, network)
        })
        .await
    }

    /// `POST /api/market/taps` `{model, network?, spendPerHour}`: quote a meter.
    pub(in crate::http) async fn post_market_taps(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/taps", |d| {
            Some(crate::market::Op::TapQuote {
                model: Asked::field_str(d, "model")?,
                network: Asked::field_str(d, "network"),
                spend_per_hour: Asked::field_units(d, "spendPerHour")?,
            })
        })
        .await
    }

    /// `POST /api/market/taps/confirm` `{meter, wallet}`: `wallet` opened the
    /// taps.
    pub(in crate::http) async fn post_market_taps_confirm(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/taps/confirm", |d| {
            Some(crate::market::Op::TapConfirm {
                meter: Asked::field_str(d, "meter")?,
                wallet: Asked::field_str(d, "wallet")?,
            })
        })
        .await
    }

    /// `POST /api/market/taps/stop` `{meter, wallet?}`: stop a meter.
    pub(in crate::http) async fn post_market_taps_stop(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/taps/stop", |d| {
            let wallet = match d.get("wallet") {
                None | Some(serde_json::Value::Null) => None,
                Some(w) => Some(w.as_str()?.to_string()),
            };
            Some(crate::market::Op::TapStop {
                meter: Asked::field_str(d, "meter")?,
                wallet,
            })
        })
        .await
    }
}
