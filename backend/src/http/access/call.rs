//! A call from the terminal, opened and sealed again.

use crate::guard::retry_after_secs;
use crate::http::access::view::AccessView;
use crate::http::identity::Identity;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use std::time::Instant;

/// A terminal call's answer, built off the worker. `HttpResponse` is not
/// `Send`, so the handler turns this into one.
pub(in crate::http) struct Called {
    status: u16,
    /// An armoured answer for the client's key, or a plain JSON refusal.
    sealed: bool,
    body: String,
}

impl Called {
    fn plain(status: u16, msg: &str) -> Called {
        Called {
            status,
            sealed: false,
            body: serde_json::json!({ "error": msg }).to_string(),
        }
    }
}

/// A call from the terminal, opened and sealed again.
pub(in crate::http) struct TerminalCall;

impl TerminalCall {
    /// `POST /api/access/call`: one terminal call. No Bearer: the envelope
    /// carries the token and the signature, and every refusal before the call
    /// runs counts against the same per-address throttle as a wrong Bearer.
    pub(in crate::http) async fn post_access_call(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let route = "/api/access/call";
        let remote = Identity::remote_addr(&req);
        if let Err(wait) = api.throttle.check(&remote, Instant::now()) {
            api.audit.record(route, "throttled", &remote);
            let mut resp = Reply::err(
                StatusCode::TOO_MANY_REQUESTS,
                "too many failed attempts; slow down",
            );
            resp.headers_mut().insert(
                actix_web::http::header::RETRY_AFTER,
                retry_after_secs(wait).to_string().parse().expect("digits"),
            );
            return resp;
        }
        if body.len() > crate::access::MAX_ENVELOPE_BYTES {
            return Reply::err(
                StatusCode::PAYLOAD_TOO_LARGE,
                "a terminal call is at most 1 MiB",
            );
        }
        if let Err(why) = AccessView::access_ready(&api) {
            return AccessView::access_off(why);
        }
        // Off the worker: the crypto is cheap but not free, and the inner call
        // comes back into this same server, which on a one-core box has one
        // worker to answer it with.
        let worker = api.clone();
        match web::block(move || Self::call(&worker, &remote, &body)).await {
            Ok(Called {
                status,
                sealed,
                body,
            }) => HttpResponse::build(
                StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            )
            .content_type(if sealed {
                "application/pgp-encrypted"
            } else {
                "application/json"
            })
            .body(body),
            Err(e) => {
                tracing::error!(error = %e, "terminal call did not finish");
                Reply::err(StatusCode::INTERNAL_SERVER_ERROR, "the call did not finish")
            }
        }
    }

    fn call(api: &Api, remote: &str, body: &[u8]) -> Called {
        let route = "/api/access/call";
        let crate::access::Access::Ready(ready) = &api.access else {
            return Called::plain(503, "terminal access is off on this box");
        };
        let now = losos_access::now_secs();
        let refuse = |r: losos_access::Refusal| {
            api.throttle.record_failure(remote, Instant::now());
            api.audit.record(route, "unauthorized", remote);
            Called::plain(r.status(), &r.to_string())
        };
        let opened = match losos_access::open(ready.host(), ready.ring(), body, ready.replay(), now)
        {
            Ok(o) => o,
            Err(r) => return refuse(r),
        };
        let token = match crate::access::authorize(ready, &opened, now) {
            Ok(t) => t,
            Err(r) => return refuse(r),
        };
        let token_id = token.id();
        api.throttle.record_success(remote);
        let r = opened.request();
        let route_only = r.path().split('?').next().unwrap_or(r.path());
        let audit_route = format!("{route} {token_id} {} {route_only}", r.method());
        let (status, answer) = match crate::access::Forward::forward(
            api.port,
            &api.token,
            remote,
            token.owner().as_deref(),
            r.method(),
            r.path(),
            r.body(),
        ) {
            Ok(inner) => (inner.status(), inner.into_body()),
            Err(e) => {
                tracing::error!(error = %e, path = route_only, "terminal call: the inner request failed");
                (
                    500,
                    serde_json::json!({ "error": "the call failed on the box" }),
                )
            }
        };
        match losos_access::Seal::seal(ready.host(), opened.signer(), r.nonce(), status, answer) {
            Ok(sealed) => {
                let outcome = match status {
                    0..=399 => "ok",
                    400..=499 => "rejected",
                    _ => "error",
                };
                api.audit.record(&audit_route, outcome, remote);
                Called {
                    status,
                    sealed: true,
                    body: sealed,
                }
            }
            Err(e) => {
                tracing::error!(error = %e, "terminal call: sealing the answer failed");
                api.audit.record(&audit_route, "error", remote);
                Called::plain(500, "the answer could not be sealed")
            }
        }
    }
}
