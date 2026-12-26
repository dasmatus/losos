//! Whether a caller may use a route at all.

use crate::guard::retry_after_secs;
use crate::http::identity::Identity;
use crate::http::principal::Principal;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{HttpRequest, HttpResponse};
use std::time::Instant;

/// Whether a caller may use a route at all.
pub(in crate::http) struct Gate;

impl Gate {
    /// The checks of [`guarded_at`] before the handler runs: the caller, or the
    /// answer that refuses them, audited when `mutating`.
    pub(in crate::http) fn gate_at(
        api: &Api,
        req: &HttpRequest,
        route: &str,
        pattern: Option<&str>,
        mutating: bool,
    ) -> Result<Principal, Box<HttpResponse>> {
        let remote = Identity::remote_addr(req);
        let audit = |outcome: &str, who: Option<&str>| {
            if mutating {
                api.audit.record_as(route, outcome, &remote, who);
            }
        };
        if let Err(wait) = api.throttle.check(&remote, Instant::now()) {
            audit("throttled", None);
            let mut resp = Reply::err(
                StatusCode::TOO_MANY_REQUESTS,
                "too many failed attempts; slow down",
            );
            resp.headers_mut().insert(
                actix_web::http::header::RETRY_AFTER,
                retry_after_secs(wait).to_string().parse().expect("digits"),
            );
            return Err(Box::new(resp));
        }
        let Some(who) = Identity::identify(api, req) else {
            // LosOS Login let someone through whom the people file no longer
            // lists (removed or disabled since they signed in). A 401 would
            // send the page back to LosOS Login, which would send it straight
            // back here; a 403 stops that loop.
            let named = req
                .headers()
                .get("remote-user")
                .and_then(|v| v.to_str().ok())
                .filter(|v| !v.is_empty());
            if let (true, Some(name)) = (api.people.headers(), named) {
                audit("no account", None);
                if let Some(hold) = api.moderation.suspended(name, crate::login::now()) {
                    return Err(Box::new(HttpResponse::Forbidden().json(
                        serde_json::json!({
                            "error": "a moderator has suspended your account",
                            "noAccount": true,
                            "suspended": hold,
                        }),
                    )));
                }
                return Err(Box::new(HttpResponse::Forbidden().json(
                    serde_json::json!({
                        "error": "your account is not on this box any more",
                        "noAccount": true,
                    }),
                )));
            }
            api.throttle.record_failure(&remote, Instant::now());
            audit("unauthorized", None);
            return Err(Box::new(Reply::err(
                StatusCode::UNAUTHORIZED,
                "unauthorized",
            )));
        };
        api.throttle.record_success(&remote);
        let method = req.method().as_str();
        // Schizo mode takes the owner off the market (`crate::schizo`). A read
        // is the market's own "not offered here", which every pane already
        // shows; anything else is refused.
        if crate::schizo::MarketRoute::covers(req.path()) && api.schizo.on() {
            audit("schizo", Some(who.audit_name()));
            return Err(Box::new(if method == "GET" {
                HttpResponse::Ok().json(serde_json::json!({ "available": false, "schizo": true }))
            } else {
                HttpResponse::Forbidden().json(serde_json::json!({
                    "error": "schizo mode is on: nothing is bought or sold with this box",
                    "schizo": true,
                }))
            }));
        }
        let pattern = pattern
            .map(str::to_string)
            .or_else(|| req.match_pattern())
            .unwrap_or_else(|| req.path().to_string());
        let section = crate::sections::section(method, &pattern);
        let asked = crate::http::reach::Asked::build()
            .api(api)
            .req(req)
            .method(method)
            .pattern(&pattern)
            .section(section)
            .done();
        if let Some(refused) = who.refusal(&asked) {
            audit(refused.outcome(), Some(refused.name()));
            return Err(Box::new(refused.into_answer()));
        }
        Ok(who)
    }
}
