//! Listings, orders and their money.

use crate::http::asked::Asked;
use crate::http::market::relay::MarketRelay;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};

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
                kind: Asked::field_str(d, "kind")?,
                unit_price: Asked::field_u64(d, "unit_price")?,
                capacity: Asked::field_u64(d, "capacity")?,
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
                listing_id: Asked::field_str(d, "listing_id")?,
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
                listing_id: Asked::field_str(d, "listing_id")?,
                quantity: Asked::field_u64(d, "quantity")?,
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
                address: Asked::field_str(d, "address")?,
                signature: Asked::field_str(d, "signature")?,
                family: Asked::field_str(d, "family"),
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
                order_id: Asked::field_str(d, "order_id")?,
                tx: Asked::field_str(d, "tx")?,
                network: Asked::field_str(d, "network"),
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
                tx: Asked::field_str(d, "tx")?,
                network: Asked::field_str(d, "network"),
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
                coin: Asked::field_str(d, "coin")?,
                key: Asked::field_str(d, "key")?,
                view_key: Asked::field_str(d, "view_key"),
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
                order_id: Asked::field_str(d, "order_id")?,
                coin: Asked::field_str(d, "coin")?,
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
            let method = Asked::field_str(d, "method")?;
            let params = d.get("params")?.to_string();
            Some(crate::market::Op::Rpc {
                method,
                params,
                network: Asked::field_str(d, "network"),
            })
        })
        .await
    }
}
