//! What a joined computer says for itself.

use crate::guard::retry_after_secs;
use crate::http::guesses::Guesses;
use crate::http::identity::Identity;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use std::future::ready;
use std::time::Instant;

/// What a joined computer says for itself.
pub(in crate::http) struct LoginDevices;

impl LoginDevices {
    /// The joined computer behind a directory token (`crate::directory`), its
    /// id and name, or the answer that refuses the call. These routes are open
    /// beyond the LAN and past LosOS Login (`modules/identity.nix`), so the
    /// token is the whole of the check, and a wrong one counts against the
    /// address as a wrong spare key does.
    fn device_call(api: &Api, req: &HttpRequest) -> Result<(String, String), Box<HttpResponse>> {
        let remote = Identity::remote_addr(req);
        if let Err(wait) = api.throttle.check(&remote, Instant::now()) {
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
        let token = req
            .headers()
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(Identity::bearer_credentials)
            .filter(|t| crate::directory::is_directory_token(t));
        let now = i64::try_from(crate::login::now()).unwrap_or(i64::MAX);
        if let Some(computer) = token.and_then(|t| api.directory.check(t, now)) {
            api.throttle.record_success(&remote);
            Ok((computer.id().clone(), computer.into_device()))
        } else {
            api.throttle.record_failure(&remote, Instant::now());
            Err(Box::new(Reply::err(
                StatusCode::UNAUTHORIZED,
                "unauthorized",
            )))
        }
    }

    /// `POST /api/login-devices/self`: `{"onion"?}`. A computer checks in,
    /// with its own Tor address once it has one, and is told whether schizo
    /// mode is on, the duress code's hash while the full form is, a wipe order
    /// it has not confirmed, and, while schizo mode is on, the Tor addresses of
    /// the box and of the owner's other computers.
    pub(in crate::http) async fn post_login_device_self(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let (id, name) = match Self::device_call(&api, &req) {
            Ok(found) => found,
            Err(refused) => return *refused,
        };
        let onion = serde_json::from_slice::<serde_json::Value>(&body)
            .ok()
            .and_then(|d| d.get("onion")?.as_str().map(str::to_string));
        let box_onion =
            crate::schizo::Schizo::box_onion(std::path::Path::new(Self::hidden_addresses()));
        ready(
            match api.schizo.policy(
                &id,
                &name,
                onion.as_deref(),
                box_onion.as_deref(),
                crate::login::now(),
            ) {
                Ok(p) => HttpResponse::Ok().json(p),
                Err(e) => Reply::error_response(&e),
            },
        )
        .await
    }

    /// The box's Tor and I2P addresses (modules/hidden-lib.nix).
    fn hidden_addresses() -> &'static str {
        "/var/lib/losos-hidden/addresses.json"
    }

    /// `POST /api/login-devices/self/ack`: `{"wipe"}`. The computer heard the
    /// order and is carrying it out.
    pub(in crate::http) async fn post_login_device_ack(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let (id, _) = match Self::device_call(&api, &req) {
            Ok(found) => found,
            Err(refused) => return *refused,
        };
        let Some(wipe) = serde_json::from_slice::<serde_json::Value>(&body)
            .ok()
            .and_then(|d| d.get("wipe")?.as_str().map(str::to_string))
        else {
            return Reply::err(
                StatusCode::BAD_REQUEST,
                r#"body must be JSON: {"wipe": "..."}"#,
            );
        };
        ready(match api.schizo.ack(&id, &wipe, crate::login::now()) {
            Ok(known) => {
                HttpResponse::Ok().json(serde_json::json!({ "wipe": wipe, "known": known }))
            }
            Err(e) => Reply::error_response(&e),
        })
        .await
    }

    /// `POST /api/login-devices/self/duress`: `{"code"}`. Someone typed this at
    /// the computer's login. The box checks it against its own hash, and a
    /// match orders every other computer of the owner's to wipe itself.
    pub(in crate::http) async fn post_login_device_duress(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let (id, _) = match Self::device_call(&api, &req) {
            Ok(found) => found,
            Err(refused) => return *refused,
        };
        let Some(code) = serde_json::from_slice::<serde_json::Value>(&body)
            .ok()
            .and_then(|d| d.get("code")?.as_str().map(str::to_string))
            .and_then(|c| crate::signin::validate_candidate(&c).ok())
        else {
            return Reply::err(
                StatusCode::BAD_REQUEST,
                r#"body must be JSON: {"code": "..."}"#,
            );
        };
        let guesses = Guesses::Code(&id);
        if let Err(wait) = guesses.spend(&api) {
            return *wait;
        }
        let reported = api.schizo.report(&id, &code, crate::login::now());
        if !matches!(reported, Ok(crate::schizo::Reported::Wrong) | Err(_)) {
            guesses.found(&api);
        }
        ready(match reported {
            Ok(crate::schizo::Reported::Wipe) => {
                // Every other computer of the owner's hears of it at its next
                // check-in. What the box itself removes of the owner's is not
                // decided yet; until it is, the box keeps everything.
                tracing::warn!(device = %id, "a duress code was entered: the owner's computers are told to wipe");
                HttpResponse::Ok().json(serde_json::json!({ "wipe": true }))
            }
            Ok(crate::schizo::Reported::Already) => {
                HttpResponse::Ok().json(serde_json::json!({ "wipe": true }))
            }
            // The same answer as a right code that came too late: whoever holds
            // the token learns nothing about the code from it.
            Ok(crate::schizo::Reported::Wrong) => {
                HttpResponse::Ok().json(serde_json::json!({ "wipe": false }))
            }
            Err(e) => Reply::error_response(&e),
        }).await
    }
}
