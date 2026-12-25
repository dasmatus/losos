//! `/api/windows`: the caller's own Windows sign-in (`crate::windows`).

use std::future::ready;

use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::{json, Value};

use super::{err, error_response, guarded_as, guesses::Guesses, Api, Routes};

impl Routes {
    /// The caller's sign-in and the password that opens it.
    pub(super) fn windows(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/windows", web::get().to(Self::get_windows))
            .route("/api/windows", web::post().to(Self::post_windows));
    }

    /// Where `name` stands with Windows.
    fn windows_answer(api: &Api, name: &str) -> HttpResponse {
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        match api.people.windows_status(name) {
            Ok(None) => HttpResponse::Ok().json(json!({ "on": false })),
            Ok(Some(status)) => HttpResponse::Ok().json(json!({
                "on": true,
                "ready": status.ready,
                "held": status.held,
                "share": status.share,
                "host": host.trim(),
            })),
            Err(e) => error_response(&e),
        }
    }

    /// `GET /api/windows`: whether the box's Windows shares are on, and
    /// whether Windows takes the caller's LosOS password yet.
    async fn get_windows(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        ready(()).await;
        guarded_as(&api, &req, "/api/windows", false, |who| {
            match who.person() {
                Some(person) => Self::windows_answer(&api, &person.name),
                None => HttpResponse::Ok().json(json!({ "on": api.people.windows_on() })),
            }
        })
    }

    /// `POST /api/windows`: `{"password"}`. A person whose password this
    /// daemon has not seen in the clear since the shares came on types it
    /// once, and Windows takes it from then on.
    async fn post_windows(api: web::Data<Api>, req: HttpRequest, body: web::Bytes) -> HttpResponse {
        ready(()).await;
        guarded_as(&api, &req, "/api/windows", true, |who| {
            let Some(person) = who.person() else {
                return err(
                    StatusCode::CONFLICT,
                    "the spare key has no account of its own",
                );
            };
            if !api.people.windows_on() {
                return err(StatusCode::CONFLICT, "the Windows share is off");
            }
            let doc = serde_json::from_slice::<Value>(&body).unwrap_or_default();
            let Some(password) = doc["password"].as_str() else {
                return err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"password": "..."}"#,
                );
            };
            Self::learn_password(&api, &person.name, password)
        })
    }

    /// Check `password` as `name`'s own, which also hands it to Windows.
    fn learn_password(api: &Api, name: &str, password: &str) -> HttpResponse {
        let secret = match crate::signin::validate_candidate(password) {
            Ok(secret) => secret,
            Err(e) => return err(StatusCode::BAD_REQUEST, &e),
        };
        let guesses = Guesses::Password(name);
        if let Err(wait) = guesses.spend(api) {
            return *wait;
        }
        match api.people.check_password(name, &secret) {
            Ok(true) => {
                guesses.found(api);
                Self::windows_answer(api, name)
            }
            Ok(false) => HttpResponse::Forbidden().json(json!({
                "error": "that is not your password",
                "wrongPassword": true,
            })),
            Err(e) => error_response(&e),
        }
    }
}
