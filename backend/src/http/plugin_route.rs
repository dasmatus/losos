//! Plugin routes: lososd hands a request a plugin answers (its manifest's
//! routes) to the plugin, gated like every other route, and the answer back.

use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

use super::{audit_outcome, err, gate_at, remote_addr, Api, Principal};

/// The handler every plugin route goes through.
pub(super) struct PluginRoute;

impl PluginRoute {
    /// The caller as a plugin sees it.
    pub(super) fn caller(
        who: Option<&Principal>,
        remote: String,
        section: &str,
    ) -> crate::plugin::bindings::losos::plugin::types::Caller {
        use crate::plugin::bindings::losos::plugin::types as t;
        let principal = match who {
            None => t::Principal::Anonymous,
            Some(Principal::Spare) => t::Principal::Spare,
            Some(Principal::Edge) => t::Principal::Edge,
            // No plugin route is a companion route (`guarded_at` refuses it
            // before a plugin is asked), and a plugin's own calls would run
            // with this caller: nobody, then.
            Some(Principal::Companion(_) | Principal::Backups(_) | Principal::Directory(_)) => {
                t::Principal::Anonymous
            }
            Some(Principal::Person(p)) => t::Principal::Person(t::Person {
                name: p.name.clone(),
                display_name: p.display_name.clone(),
                groups: p.groups.clone(),
                admin: p.is_admin(),
            }),
        };
        t::Caller {
            principal,
            remote,
            section: section.to_string(),
        }
    }

    /// Headers a plugin never sees: the credentials this daemon already spent.
    fn passed_header(name: &str) -> bool {
        !matches!(name, "authorization" | "cookie" | "x-losos-edge")
    }

    /// Headers of a plugin's answer that are the transport's business.
    fn kept_header(name: &str) -> bool {
        !matches!(
            name,
            "content-length" | "transfer-encoding" | "connection" | "keep-alive" | "upgrade"
        )
    }

    /// A plugin's route. The plugin runs on the blocking pool, never on the
    /// worker: its host calls come back to this server over loopback, and a
    /// connection handed to the worker still running the plugin would wait
    /// for it until the forward timed out.
    pub(super) async fn serve(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let method = req.method().as_str().to_ascii_uppercase();
        let Some(matched) = api.plugins.route(&method, req.path()) else {
            return err(StatusCode::NOT_FOUND, "not found");
        };
        if body.len() > matched.route.max_body {
            return err(
                StatusCode::PAYLOAD_TOO_LARGE,
                "the request body is too large",
            );
        }
        let pattern = matched.route.path.clone();
        let section = crate::sections::section(&method, &pattern);
        let mutating = method != "GET";
        // nginx still asks LosOS Login about an unguarded route; this daemon
        // does not, because the browser cannot send it a token there.
        let who = if matched.route.unguarded || section == "public" {
            None
        } else {
            match gate_at(&api, &req, &pattern, Some(&pattern), mutating) {
                Ok(who) => Some(who),
                Err(refused) => return *refused,
            }
        };
        use crate::plugin::bindings::losos::plugin::types as t;
        let request = t::Request {
            method,
            path: req.path().to_string(),
            route: pattern.clone(),
            params: matched.params.clone(),
            query: req.query_string().to_string(),
            headers: req
                .headers()
                .iter()
                .filter(|(k, _)| Self::passed_header(k.as_str()))
                .map(|(k, v)| {
                    (
                        k.as_str().to_string(),
                        String::from_utf8_lossy(v.as_bytes()).into_owned(),
                    )
                })
                .collect(),
            body: body.to_vec(),
            caller: Self::caller(who.as_ref(), remote_addr(&req), section),
        };
        let plugins = api.plugins.clone();
        let plugin = matched.plugin.clone();
        let Ok(answer) = web::block(move || plugins.handle(&plugin, &request)).await else {
            return HttpResponse::ServiceUnavailable().finish();
        };
        let mut resp = HttpResponse::build(
            StatusCode::from_u16(answer.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        );
        for (k, v) in &answer.headers {
            if Self::kept_header(&k.to_ascii_lowercase()) {
                resp.append_header((k.as_str(), v.as_str()));
            }
        }
        let resp = resp.body(answer.body);
        if let (Some(who), true) = (&who, mutating) {
            audit_outcome(&api, &req, &pattern, &resp, who);
        }
        resp
    }
}
