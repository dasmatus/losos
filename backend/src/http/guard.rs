//! Who may call a route, and how the audit log names it.

use super::{Api, Principal};
use crate::edge::What;
use crate::gateway_log::GatewayLog;
use crate::http::gate::Gate;
use crate::http::identity::Identity;
use actix_web::{HttpRequest, HttpResponse};
use losos_admission_core::audit::Line;
use std::future::{ready, Ready};

/// Who may call a route, and how the audit log names it.
pub(super) struct Guard;

impl Guard {
    /// Authenticate, throttle and audit one request, then run `f`.
    // Failed authentication is counted per remote address; past a small free
    // budget the address is answered `429` with `Retry-After` for an
    // exponentially growing (capped) window, and a correct token clears the
    // count. `mutating` routes additionally append one audit record per attempt:
    // the outcome of the command, or why the attempt never got that far.
    pub(super) fn guarded(
        api: &Api,
        req: &HttpRequest,
        route: &str,
        mutating: bool,
        answer: impl FnOnce() -> HttpResponse,
    ) -> Ready<HttpResponse> {
        Self::guarded_as(api, req, route, mutating, |_| answer())
    }

    /// [`guarded`], for a handler that needs to know who called.
    // After authentication the route's section (`crate::sections`) is checked
    // against the person's groups: a person outside it gets `403` with the
    // section named, so the page can say what is missing. The spare key passes
    // every section.
    pub(super) fn guarded_as(
        api: &Api,
        req: &HttpRequest,
        route: &str,
        mutating: bool,
        answer: impl FnOnce(&Principal) -> HttpResponse,
    ) -> Ready<HttpResponse> {
        ready(Self::guarded_at(api, req, route, None, mutating, answer))
    }

    /// [`guarded_as`] for a route actix did not match itself, a plugin's: the
    /// section is looked up under `pattern`, the manifest's route.
    pub(super) fn guarded_at(
        api: &Api,
        req: &HttpRequest,
        route: &str,
        pattern: Option<&str>,
        mutating: bool,
        answer: impl FnOnce(&Principal) -> HttpResponse,
    ) -> HttpResponse {
        let who = match Gate::gate_at(api, req, route, pattern, mutating) {
            Ok(who) => who,
            Err(refused) => return *refused,
        };
        let resp = answer(&who);
        if mutating {
            Self::audit_outcome(api, req, route, &resp, &who);
        }
        resp
    }

    /// Record a mutating call's outcome by its status.
    pub(super) fn audit_outcome(
        api: &Api,
        req: &HttpRequest,
        route: &str,
        resp: &HttpResponse,
        who: &Principal,
    ) {
        let outcome = Line::outcome_of(resp.status().as_u16());
        // `POST /api/site` adds its options by name (`system::config`).
        if matches!(who, Principal::Edge) && route != "/api/site" {
            let made = What::Call {
                route: format!("{} {route}", req.method()),
                outcome: outcome.to_string(),
            };
            GatewayLog::add(&api.backend, vec![(GatewayLog::admin(req), made)]);
        }
        api.audit.record_as(
            route,
            outcome,
            &Identity::remote_addr(req),
            Some(who.audit_name()),
        );
    }
}
