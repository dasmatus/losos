//! A person's own account page.

use crate::http::devices::marks::LoginMarks;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// A person's own account page.
pub(in crate::http) struct Account;

impl Account {
    /// `GET /api/account`: the caller's own account: name, email, second
    /// factors, when their password runs out, and what holds them.
    pub(in crate::http) async fn get_account(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/account", false, |who| {
            let Some(person) = who.person() else {
                return Reply::err(
                    StatusCode::CONFLICT,
                    "the spare key has no account of its own",
                );
            };
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            LoginMarks::reconcile_login(&api);
            let listed = match api.people.list() {
                Ok(all) => all.into_iter().find(|p| *p.name() == *person.name()),
                Err(e) => return Reply::error_response(&e),
            };
            let Some(listed) = listed else {
                return Reply::error_response(
                    &crate::people::Refused::Unknown(person.name().clone()).into(),
                );
            };
            let rules = api.login.rules();
            let (factors, set_at, reasons) =
                LoginMarks::login_standing(&api, person.name(), rules, crate::login::now());
            HttpResponse::Ok().json(serde_json::json!({
                "name": listed.name(),
                "displayName": listed.display_name(),
                "email": listed.email(),
                "factors": factors,
                "passwordSetAt": set_at,
                "passwordExpiresAt": crate::login::expires_at(rules, set_at),
                "rules": rules,
                "locked": reasons,
            }))
        })
        .await
    }

    /// `POST /api/account`: `{"displayName"}`, the caller's own.
    pub(in crate::http) async fn post_account(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let shape = r#"body must be JSON: {"displayName": "..."}"#;
        Guard::guarded_as(&api, &req, "/api/account", true, |who| {
            let Some(person) = who.person() else {
                return Reply::err(
                    StatusCode::CONFLICT,
                    "the spare key has no account of its own",
                );
            };
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let Ok(doc) = serde_json::from_slice::<serde_json::Value>(&body) else {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            };
            let Some(display) = doc.get("displayName").and_then(|v| v.as_str()) else {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            };
            match api.people.set_display_name(person.name(), display) {
                Ok(()) => {
                    LoginMarks::sync_names_later(api.clone(), Some(person.name().clone()));
                    HttpResponse::Ok().json(serde_json::json!({
                    "name": person.name(),
                    "displayName": display.trim(),
                    }))
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }
}
