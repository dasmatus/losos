//! Listings, orders and their money.

use crate::http::market::relay::MarketRelay;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_wire_core::field::Field;

/// Listings, orders and their money.
pub(in crate::http) struct MarketOrders;

impl MarketOrders {
    pub(in crate::http) async fn post_market_listing(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/listings", |d| {
            Some(crate::market::Op::List {
                kind: Field::text(d, "kind")?,
                unit_price: Field::number(d, "unit_price")?,
                capacity: Field::number(d, "capacity")?,
            })
        })
        .await
    }

    pub(in crate::http) async fn post_market_close(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/listings/close", |d| {
            Some(crate::market::Op::Close {
                listing_id: Field::text(d, "listing_id")?,
            })
        })
        .await
    }

    pub(in crate::http) async fn post_market_release(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/release", |_| {
            Some(crate::market::Op::Release)
        })
        .await
    }

    pub(in crate::http) async fn post_market_order(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/orders", |d| {
            Some(crate::market::Op::Order {
                listing_id: Field::text(d, "listing_id")?,
                quantity: Field::number(d, "quantity")?,
            })
        })
        .await
    }

    pub(in crate::http) async fn post_market_payout(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/payout", |d| {
            Some(crate::market::Op::Payout {
                address: Field::text(d, "address")?,
                signature: Field::text(d, "signature")?,
                family: Field::text(d, "family"),
                box_uuid: None,
            })
        })
        .await
    }

    pub(in crate::http) async fn post_market_confirm(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/confirm", |d| {
            Some(crate::market::Op::Confirm {
                order_id: Field::text(d, "order_id")?,
                tx: Field::text(d, "tx")?,
                network: Field::text(d, "network"),
            })
        })
        .await
    }

    pub(in crate::http) async fn post_market_fees_pay(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/fees/pay", |d| {
            Some(crate::market::Op::FeePay {
                tx: Field::text(d, "tx")?,
                network: Field::text(d, "network"),
            })
        })
        .await
    }

    pub(in crate::http) async fn post_market_coin_key(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/coins/key", |d| {
            Some(crate::market::Op::CoinKey {
                coin: Field::text(d, "coin")?,
                key: Field::text(d, "key")?,
                view_key: Field::text(d, "view_key"),
                box_uuid: None,
            })
        })
        .await
    }

    pub(in crate::http) async fn post_market_coin_pay(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/coins/pay", |d| {
            Some(crate::market::Op::CoinPay {
                order_id: Field::text(d, "order_id")?,
                coin: Field::text(d, "coin")?,
            })
        })
        .await
    }

    pub(in crate::http) async fn post_market_rpc(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        MarketRelay::post_market(api, req, body, "/api/market/rpc", |d| {
            let method = Field::text(d, "method")?;
            let params = d.get("params")?.to_string();
            Some(crate::market::Op::Rpc {
                method,
                params,
                network: Field::text(d, "network"),
            })
        })
        .await
    }
}
