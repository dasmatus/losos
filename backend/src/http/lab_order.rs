//! Ordering the parts of a diagram.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Ordering the parts of a diagram.
pub(in crate::http) struct LabOrder;

impl LabOrder {
    /// `losos.lab.ordering.enable`, which modules/daemon.nix passes as
    /// `LOSOS_LAB_ORDERING=1`.
    fn lab_ordering() -> bool {
        std::env::var("LOSOS_LAB_ORDERING").is_ok_and(|v| v == "1")
    }

    /// `GET /api/lab/order`: whether the Lab shows its order button, and the
    /// official edge's catalogue when it does. A 200 in every case.
    pub(in crate::http) async fn get_lab_order(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/lab/order", false, || {
            Reply::run(&api, |b| {
                crate::losos::cmd_lab_order(b, Self::lab_ordering())
            })
        })
        .await
    }

    /// `POST /api/lab/order`: `{"items":[{"sku","quantity"}],"ship":{..},"from"}`
    /// to the official edge; the answer is its USDC invoice.
    pub(in crate::http) async fn post_lab_order(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(
            &api,
            &req,
            "/api/lab/order",
            true,
            || match serde_json::from_slice::<crate::market::HardwareOrder>(&body) {
                Ok(order) => Reply::run(&api, |b| {
                    let op = crate::market::Op::HardwareOrder(order);
                    crate::losos::cmd_lab_order_op(b, Self::lab_ordering(), &op)
                }),
                Err(_) => Reply::err(
                    StatusCode::BAD_REQUEST,
                    "the request body is missing a required field",
                ),
            },
        )
        .await
    }

    /// `POST /api/lab/order/pay`: `{"order_id","tx","network"}`: the mined
    /// USDC transfer that paid a hardware order.
    pub(in crate::http) async fn post_lab_order_pay(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/lab/order/pay", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let op = Asked::field_str(&doc, "order_id")
                .zip(Asked::field_str(&doc, "tx"))
                .map(|(order_id, tx)| crate::market::Op::HardwarePay {
                    order_id,
                    tx,
                    network: Asked::field_str(&doc, "network"),
                });
            match op {
                Some(op) => Reply::run(&api, |b| {
                    crate::losos::cmd_lab_order_op(b, Self::lab_ordering(), &op)
                }),
                None => Reply::err(
                    StatusCode::BAD_REQUEST,
                    "the request body is missing a required field",
                ),
            }
        })
        .await
    }
}
