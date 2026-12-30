//! Every option, the site and the configuration's repository.

use crate::edge::{GatewayAdmin, What};
use crate::gateway_log::GatewayLog;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::http::Principal;
use crate::losos::{cmd_config, cmd_options};
use crate::site::Scope;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Every option, the site and the configuration's repository.
pub(in crate::http) struct ConfigRoutes;

impl ConfigRoutes {
    /// `GET /api/options`: every `losos.*` option the box declares, with its
    /// editor kind and what `overrides.nix` sets (`crate::options`). The
    /// Advanced pane is drawn from this. A box without the document answers
    /// `available: false`, deliberately not 404, which the SPA latches.
    pub(in crate::http) async fn get_options(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/options", false, || {
            Reply::run(&api, cmd_options)
        })
        .await
    }

    /// What the caller may set there: the gateway this box joined, every
    /// managed option; anyone else, the apps' own.
    fn scope(who: &Principal) -> Scope {
        match who {
            Principal::Edge => Scope::Gateway,
            _ => Scope::Apps,
        }
    }

    /// Each option the gateway set, with the admin it names under `by`.
    fn logged(
        changes: Vec<(String, Option<String>)>,
        body: &[u8],
    ) -> Vec<(Option<GatewayAdmin>, What)> {
        let sent = serde_json::from_slice::<serde_json::Value>(body).unwrap_or_default();
        let entry = |(name, value): (String, Option<String>)| {
            let by = sent["by"][&name].as_str().and_then(GatewayAdmin::named);
            (by, What::Option { name, value })
        };
        changes.into_iter().map(entry).collect()
    }

    /// `GET /api/site`: the settings the apps section, or the gateway this box
    /// joined, may change (`crate::site`). Neither may read every option.
    pub(in crate::http) async fn get_site(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/site", false, |who| {
            let scope = Self::scope(who);
            Reply::run(&api, |l| crate::losos::cmd_site(l, scope))
        })
        .await
    }

    /// `POST /api/site`: `{"set": {"cloud.trashDays": "30",
    /// "repos.site.pushCreate": null}}`: each value a Nix literal, or null to
    /// go back to the default. Only those lines of `overrides.nix` change; the
    /// rest is an apply.
    pub(in crate::http) async fn post_site(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/site", true, |who| {
            let set = serde_json::from_slice::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("set").and_then(|s| s.as_object()).cloned());
            let Some(set) = set else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"set": {"<option>": "<Nix literal>" | null}}"#,
                );
            };
            let mut changes = Vec::with_capacity(set.len());
            for (name, value) in set {
                match value {
                    serde_json::Value::Null => changes.push((name, None)),
                    serde_json::Value::String(raw) => changes.push((name, Some(raw))),
                    _ => {
                        return Reply::err(
                            StatusCode::BAD_REQUEST,
                            "each value must be a Nix literal as a string, or null",
                        )
                    }
                }
            }
            let reply = Reply::run(&api, |l| {
                crate::losos::cmd_site_set(l, &changes, Self::scope(who))
            });
            if matches!(who, Principal::Edge) && reply.status().is_success() {
                GatewayLog::add(&api.backend, Self::logged(changes, &body));
            }
            reply
        })
        .await
    }

    /// `GET /api/config`: the configuration repository as the History pane
    /// shows it (`crate::config_repo`).
    pub(in crate::http) async fn get_config(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/config", false, || {
            Reply::run(&api, cmd_config)
        })
        .await
    }

    /// `POST /api/config/sync`: one sync, then the same document. Audited.
    pub(in crate::http) async fn post_config_sync(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/config/sync", true, || {
            match api.backend.sync_config() {
                Ok(document) => HttpResponse::Ok().json(document),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/config/update`: **Update now** on the History pane: take the
    /// published branch's newest tree, as the nightly update does, and rebuild
    /// when that took something new (`crate::losos::cmd_config_update_now`).
    /// Mutating (it commits to /etc/nixos and can queue a rebuild), so audited.
    pub(in crate::http) async fn post_config_update(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/config/update", true, || {
            Reply::run(&api, crate::losos::cmd_config_update_now)
        })
        .await
    }
}
