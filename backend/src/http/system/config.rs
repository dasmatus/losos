//! Every option, the site and the configuration's repository.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::losos::{cmd_config, cmd_options};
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

    /// `GET /api/site`: the settings of LosOS Cloud and LosOS Repos and the AI
    /// switches (`crate::site`), for the apps section and a managing edge, which may not
    /// read every option.
    pub(in crate::http) async fn get_site(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/site", false, || {
            Reply::run(&api, crate::losos::cmd_site)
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
        Guard::guarded(&api, &req, "/api/site", true, || {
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
            Reply::run(&api, |l| crate::losos::cmd_site_set(l, &changes))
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
