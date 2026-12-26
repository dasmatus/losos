//! Buying USDC for an order with a card.

use crate::http::asked::Asked;
use crate::http::market::relay::MarketRelay;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};

/// Buying USDC for an order with a card.
pub(in crate::http) struct Onramp;

impl Onramp {
    /// `POST /api/market/onramp`: `{"address","euros"}`: a Binance order for
    /// USDC on Base to this box's wallet, with Binance's checkout link. The
    /// order is noted against the person who started it, so a finished
    /// purchase can mark them as an adult (`crate::pictures`).
    pub(in crate::http) async fn post_market_onramp(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        let (Some(address), Some(euros)) = (
            Asked::field_str(&doc, "address"),
            Asked::field_str(&doc, "euros"),
        ) else {
            return MarketRelay::post_market(api, req, body, "/api/market/onramp", |_| None).await;
        };
        let op = crate::market::Op::Onramp { address, euros };
        MarketRelay::relayed_then(
            &api,
            &req,
            "/api/market/onramp",
            true,
            move |b| crate::losos::cmd_market_op(b, &op),
            |api, who, order| {
                let (Some(person), Some(id)) = (who.person(), Asked::order_id_of(order)) else {
                    return;
                };
                if let Err(e) = api.pictures.order_started(person.name(), id) {
                    tracing::warn!(error = ?e, "a Binance order was not noted for the adult mark");
                }
            },
        )
        .await
    }

    /// `POST /api/market/onramp/status`: `{"order_id"}`: where that order is.
    /// A finished purchase marks whoever started it as an adult.
    pub(in crate::http) async fn post_market_onramp_status(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        let Some(order_id) = Asked::field_str(&doc, "order_id") else {
            return MarketRelay::post_market(api, req, body, "/api/market/onramp/status", |_| None)
                .await;
        };
        let op = crate::market::Op::OnrampStatus { order_id };
        MarketRelay::relayed_then(
        &api,
        &req,
        "/api/market/onramp/status",
        true,
        move |b| crate::losos::cmd_market_op(b, &op),
        |api, _, order| {
            let (Some(id), Some(stage)) = (
                Asked::order_id_of(order),
                order.get("stage").and_then(serde_json::Value::as_str),
            ) else {
                return;
            };
            match api.pictures.order_stage(id, stage) {
                Ok(Some(name)) => tracing::info!(person = %name, "marked as an adult by a finished Binance purchase"),
                Ok(None) => {}
                Err(e) => tracing::warn!(error = ?e, "a finished Binance order did not reach the adult mark"),
            }
        },
    )
    .await
    }
}
