//! The box's state and settings, and changing them.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::losos::{
    cmd_apply, cmd_change, cmd_factory_reset, cmd_recovery, cmd_settings, cmd_state, cmd_status,
};
use crate::model::Mode;
use crate::overrides::Overrides;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use std::future::{ready, Ready};

/// The box's state and settings, and changing them.
pub(in crate::http) struct BoxState;

impl BoxState {
    pub(in crate::http) fn health() -> Ready<HttpResponse> {
        ready(HttpResponse::Ok().json(serde_json::json!({ "ok": true })))
    }

    pub(in crate::http) async fn get_state(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/state", false, || {
            Reply::run(&api, cmd_state)
        })
        .await
    }

    pub(in crate::http) async fn get_settings(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/settings", false, || {
            Reply::run(&api, cmd_settings)
        })
        .await
    }

    pub(in crate::http) async fn get_status(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/status", false, || {
            Reply::run(&api, cmd_status)
        })
        .await
    }

    pub(in crate::http) async fn post_change(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/change", true, || {
            Self::post_change_inner(&api, &body)
        })
        .await
    }

    fn post_change_inner(api: &Api, body: &[u8]) -> HttpResponse {
        let mode = serde_json::from_slice::<serde_json::Value>(body)
            .ok()
            .and_then(|v| v.get("mode").and_then(|m| m.as_str()).map(str::to_string));
        let Some(mode) = mode else {
            return Reply::err(
                StatusCode::BAD_REQUEST,
                r#"body must be JSON: {"mode": "local|mesh"}"#,
            );
        };
        let Some(mode) = Mode::parse(&mode) else {
            return Reply::err(StatusCode::BAD_REQUEST, "mode must be 'local' or 'mesh'");
        };
        Reply::run(api, |b| cmd_change(b, mode))
    }

    pub(in crate::http) async fn post_apply(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/apply", true, || {
            Self::post_apply_inner(&api, &body)
        })
        .await
    }

    fn post_apply_inner(api: &Api, body: &[u8]) -> HttpResponse {
        let Ok(text) = String::from_utf8(body.to_vec()) else {
            return Reply::err(StatusCode::BAD_REQUEST, "body must be UTF-8 Nix code");
        };
        match Overrides::new(&text).check_apply() {
            Err(e) => Reply::err(StatusCode::BAD_REQUEST, e),
            Ok(code) => {
                let code = code.to_string();
                Reply::run(api, |b| cmd_apply(b, &code))
            }
        }
    }

    pub(in crate::http) async fn post_factory_reset(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/factory-reset", true, || {
            Reply::run(&api, cmd_factory_reset)
        })
        .await
    }

    /// The appliance recovery code.
    ///
    /// `GET`, and there is no route that rotates it: see [`cmd_recovery`] for why
    /// replacing the code is not an operation this API offers.
    // Gated by the same Bearer token as everything else and no harder, which is a
    // decision rather than an oversight: the token that would be needed to read
    // this already authorises `POST /api/apply`, which writes arbitrary Nix and
    // runs `nixos-rebuild switch` as root. A second factor in front of the code
    // would cost the owner a step and cost an attacker who already holds the token
    // nothing. The reasoning is written out in `backend/src/recovery.rs`.
    pub(in crate::http) async fn get_recovery(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/recovery", false, || {
            Reply::run(&api, cmd_recovery)
        })
        .await
    }
}
