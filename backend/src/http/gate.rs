//! Whether a caller may use a route at all.

use crate::http::house::Here;
use crate::http::identity::Identity;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::{HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;
use losos_admission_core::reach::{Asked, Refused};
use losos_admission_core::throttle::Wait;
use losos_admission_core::turned::Turned;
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
        let who = Self::caller(api, req, &remote).map_err(|turned| {
            audit(turned.outcome(), None);
            Box::new(Reply::said(turned.answer()))
        })?;
        let method = req.method().as_str();
        // Schizo mode takes the owner off the market (`crate::schizo`).
        if crate::schizo::MarketRoute::covers(req.path()) && api.schizo.on() {
            let turned = Turned::Schizo {
                reads: method == "GET",
            };
            audit(turned.outcome(), Some(who.audit_name()));
            return Err(Box::new(Reply::said(turned.answer())));
        }
        let pattern = pattern
            .map(str::to_string)
            .or_else(|| req.match_pattern())
            .unwrap_or_else(|| req.path().to_string());
        let confirm = req.headers().get("x-losos-confirm");
        let asked = Asked::build()
            .method(method)
            .path(req.path())
            .pattern(&pattern)
            .section(crate::sections::section(method, &pattern))
            .confirm(confirm.and_then(|value| value.to_str().ok()))
            .done();
        if let Some(refused) = Refused::of(&who, &asked, &Here::new(api)) {
            audit(refused.outcome(), Some(refused.name()));
            return Err(Box::new(Reply::said(refused.into_answer())));
        }
        Ok(who)
    }

    /// The caller, unless this address has to wait or nobody is named.
    fn caller(api: &Api, req: &HttpRequest, remote: &str) -> Result<Principal, Turned> {
        api.throttle
            .check(remote, Instant::now())
            .map_err(|wait| Turned::Throttled(Wait::secs(wait)))?;
        if let Some(who) = Identity::identify(api, req) {
            api.throttle.record_success(remote);
            return Ok(who);
        }
        // LosOS Login let someone through whom the people file no longer
        // lists (removed or disabled since they signed in).
        let named = req
            .headers()
            .get("remote-user")
            .and_then(|value| value.to_str().ok())
            .filter(|name| !name.is_empty() && api.people.headers());
        let Some(name) = named else {
            api.throttle.record_failure(remote, Instant::now());
            return Err(Turned::Unknown);
        };
        let hold = api.moderation.suspended(name, crate::login::now());
        Err(hold.map_or(Turned::NoAccount, |hold| {
            Turned::Suspended(serde_json::json!(hold))
        }))
    }
}
