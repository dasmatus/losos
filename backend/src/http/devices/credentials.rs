//! A credential of one computer's own, for LosOS Cloud, Repos or its backups.

use crate::http::guard::Guard;
use crate::http::identity::Identity;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// A credential of one computer's own, for LosOS Cloud, Repos or its backups.
pub(in crate::http) struct DeviceCredentials;

impl DeviceCredentials {
    /// `POST /api/devices/backups`: LosOS Cloud and LosOS Repos credentials of one
    /// computer's own, for the backups LosOS Login signed in as a person
    /// (`crate::losos::cmd_device_backups`). No password: the token is the
    /// sign-in, with the person's second factor and consent behind it. A person
    /// signed in through LosOS Login in the browser may ask too, for their own.
    pub(in crate::http) async fn post_device_backups(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<crate::losos::device_backups::ask::Ask>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/devices/backups", true, |who| {
            let (Principal::Backups(person) | Principal::Person(person)) = who else {
                return Reply::err(
                    StatusCode::FORBIDDEN,
                    "backups sign in as a person, through LosOS Login",
                );
            };
            let (device, only) = (body.device().as_str(), body.only());
            if let Err(e) = crate::devices::validate_device(device) {
                return Reply::err(StatusCode::BAD_REQUEST, &e);
            }
            // A signed-in route lets a locked account through to its own pages;
            // credentials wait until LosOS Login's rules are met.
            if person.groups().iter().any(|g| g == crate::people::LOCKED) {
                return HttpResponse::Forbidden().json(serde_json::json!({
                    "error": "finish what LosOS Login asks of your account first",
                    "locked": true,
                }));
            }
            match api.backend.serialized(|l| {
                crate::losos::device_backups::Backups::mint(l, person, device, only)
            }) {
                Ok(v) => HttpResponse::Ok().json(v),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/devices/cloud` and `POST /api/devices/repos`: a credential of
    /// one computer's own for LosOS Cloud or LosOS Repos (`crate::devices`).
    // Bearer-gated like every other route, and on top of that the owner's
    // password, checked against LosOS Login's people file before either app
    // is asked. A wrong password is a 403 with `wrongPassword`, not the 401
    // of a bad token: the caller holds a good token, and a client that reads
    // 401 as "sign in again" would throw it away.
    pub(in crate::http) async fn post_device(
        api: web::Data<Api>,
        req: HttpRequest,
        kind: web::Path<String>,
        body: web::Bytes,
    ) -> HttpResponse {
        let route = format!("/api/devices/{kind}");
        Guard::guarded(&api, &req, &route, true, || {
            Self::post_device_inner(&api, &kind, &Identity::remote_addr(&req), &body)
        })
        .await
    }

    fn post_device_inner(api: &Api, kind: &str, client: &str, body: &[u8]) -> HttpResponse {
        let shape = r#"body must be JSON: {"password": "...", "device": "..."}"#;
        let Ok(doc) = serde_json::from_slice::<serde_json::Value>(body) else {
            return Reply::err(StatusCode::BAD_REQUEST, shape);
        };
        let (Some(password), Some(device)) = (
            doc.get("password").and_then(|p| p.as_str()),
            doc.get("device").and_then(|d| d.as_str()),
        ) else {
            return Reply::err(StatusCode::BAD_REQUEST, shape);
        };
        if let Err(e) = crate::signin::validate_candidate(password) {
            return Reply::err(StatusCode::BAD_REQUEST, &e);
        }
        if let Err(e) = crate::devices::validate_device(device) {
            return Reply::err(StatusCode::BAD_REQUEST, &e);
        }
        if !matches!(kind, "cloud" | "repos" | "git") {
            return Reply::err(StatusCode::NOT_FOUND, "no such device credential");
        }
        // The owner's password, as LosOS Login knows it. Wrong guesses are
        // counted per address, and past the budget nothing is checked until
        // the address's window ends.
        let now = std::time::Instant::now();
        if api.passwords.check(client, now).is_err() {
            return Reply::error_response(&crate::signin::Throttled.into());
        }
        let password_ok = match Self::owner_password_ok(api, password) {
            Ok(ok) => ok,
            Err(e) => return Reply::error_response(&e),
        };
        if password_ok {
            api.passwords.record_success(client);
        } else {
            // Counted from when the answer is known: the argon2 check takes a
            // while, and a window started before it could end before the reply.
            api.passwords
                .record_failure(client, std::time::Instant::now());
        }
        let result = match kind {
            "cloud" => api
                .backend
                .serialized(|l| crate::losos::cmd_device_cloud(l, password_ok, device)),
            _ => api
                .backend
                .serialized(|l| crate::losos::cmd_device_git(l, password_ok, device)),
        };
        match result {
            Ok(v) => HttpResponse::Ok().json(v),
            Err(e) if e.downcast_ref::<crate::signin::WrongPassword>().is_some() => {
                tracing::info!(kind, "device credential refused: wrong password");
                HttpResponse::build(StatusCode::FORBIDDEN).json(serde_json::json!({
                    "error": e.to_string(),
                    "wrongPassword": true,
                }))
            }
            Err(e) if e.downcast_ref::<crate::devices::GitOff>().is_some() => {
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": e.to_string(),
                    "reposOff": true,
                }))
            }
            Err(e) => Reply::error_response(&e),
        }
    }

    /// Whether `password` is the owner's, as LosOS Login's people file has it.
    /// A box claimed before sign-in went through LosOS Login has no owner
    /// there yet, and nothing to check against: not now, rather than wrong.
    fn owner_password_ok(api: &Api, password: &str) -> anyhow::Result<bool> {
        use crate::losos::Losos;
        let secret = crate::signin::validate_candidate(password).map_err(|e| anyhow::anyhow!(e))?;
        let owner = api.backend.serialized(Losos::load_state)?.into_owner();
        let Some(owner) = owner else {
            return Err(crate::setup::NotReady::new(
            "Nobody signs in to this box yet. Make the first account on the Users pane with the spare key."
                .to_string(),
        )
        .into());
        };
        api.people.check_password(&owner, &secret)
    }
}
