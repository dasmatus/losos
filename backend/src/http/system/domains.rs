//! The owner's public names.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// The owner's public names.
pub(in crate::http) struct DomainRoutes;

impl DomainRoutes {
    /// `GET /api/domains`: this box's own domains on the edge, and the records
    /// to create for them; `{"available": false}` when no official edge offers
    /// them. Relayed like the market, for the same reasons.
    pub(in crate::http) async fn get_domains(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/domains", false, || {
            Reply::run(&api, crate::losos::cmd_domains)
        })
        .await
    }

    async fn post_domain(
        api: &Api,
        req: &HttpRequest,
        body: &[u8],
        route: &'static str,
        build: fn(String) -> crate::market::Op,
    ) -> HttpResponse {
        Guard::guarded(api, req, route, true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(body).unwrap_or_default();
            // Lowercased and trimmed here so "Cloud.Example.org " is not a 400.
            match Asked::field_str(&doc, "domain") {
                Some(d) => {
                    let d = d.trim().trim_end_matches('.').to_ascii_lowercase();
                    let op = build(d);
                    Reply::run(api, |b| crate::losos::cmd_domain_op(b, &op))
                }
                None => Reply::err(
                    StatusCode::BAD_REQUEST,
                    "the request body is missing a required field",
                ),
            }
        })
        .await
    }

    /// `POST /api/domains` `{"domain": ...}`: claim a domain for this box.
    pub(in crate::http) async fn post_domain_add(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::post_domain(&api, &req, &body, "/api/domains", |domain| {
            crate::market::Op::DomainAdd { domain }
        })
        .await
    }

    /// `POST /api/domains/remove` `{"domain": ...}`: give one up.
    pub(in crate::http) async fn post_domain_remove(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::post_domain(&api, &req, &body, "/api/domains/remove", |domain| {
            crate::market::Op::DomainRemove { domain }
        })
        .await
    }

    /// `POST /api/domains/wallet` `{"address": "0x…", "signature": "0x…"}` —
    /// publish the box's wallet at its names on the edge, so wallets that send
    /// to ENS names pay it by name; `{}` takes it off.
    pub(in crate::http) async fn post_domain_wallet(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(
            &api,
            &req,
            "/api/domains/wallet",
            true,
            || {
                // `{}` unbinds, so anything that is not an object of strings is a
                // 400 rather than read as one.
                let shape = r#"body must be JSON: {"address": "0x…", "signature": "0x…"} to bind, or {} to unbind"#;
                let Ok(serde_json::Value::Object(doc)) = serde_json::from_slice(&body) else {
                    return Reply::err(StatusCode::BAD_REQUEST, shape);
                };
                let text = |key: &str| match doc.get(key) {
                    None => Ok(None),
                    Some(serde_json::Value::String(v)) => Ok(Some(v.trim().to_string())),
                    Some(_) => Err(()),
                };
                let (Ok(address), Ok(signature)) = (text("address"), text("signature")) else {
                    return Reply::err(StatusCode::BAD_REQUEST, shape);
                };
                let op = crate::market::Op::DomainWallet {
                    address: address.map(|a| a.to_ascii_lowercase()),
                    signature,
                };
                Reply::run(&api, |b| crate::losos::cmd_domain_op(b, &op))
            },
        ).await
    }
}
