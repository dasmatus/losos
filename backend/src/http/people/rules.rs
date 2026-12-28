//! What administrators set for others: sign-in rules, age marks, profiles.

use crate::http::account::pictures::PictureRoutes;
use crate::http::devices::marks::LoginMarks;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// What administrators set for others: sign-in rules, age marks, profiles.
pub(in crate::http) struct PeopleRules;

impl PeopleRules {
    /// `POST /api/people/age`: `{"name", "age": "adult" | "child" | null}`.
    /// An administrator marks a person as an adult (who may then show every
    /// picture at once) or as a child (whose nudity warning stays on).
    pub(in crate::http) async fn post_people_age(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/people/age", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let name = doc.get("name").and_then(serde_json::Value::as_str);
            let age = match doc.get("age") {
                Some(serde_json::Value::Null) => Some(None),
                Some(v) => v.as_str().and_then(crate::pictures::Age::parse).map(Some),
                None => None,
            };
            let (Some(name), Some(age)) = (name, age) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"name": "...", "age": "adult" | "child" | null}"#,
                );
            };
            match api.people.get(name) {
                Ok(Some(_)) => {}
                Ok(None) => {
                    return Reply::error_response(
                        &crate::people::Refused::Unknown(name.to_string()).into(),
                    )
                }
                Err(e) => return Reply::error_response(&e),
            }
            match api.pictures.set_age(name, age) {
                Ok(s) => {
                    HttpResponse::Ok().json(serde_json::json!({ "name": name, "age": s.age() }))
                }
                Err(e) => PictureRoutes::pictures_error(&e),
            }
        })
        .await
    }

    /// `POST /api/people/profile/clear`: `{"name", "kind"}`. An administrator
    /// takes down a picture, a banner or the accolades someone else put up.
    pub(in crate::http) async fn post_people_profile_clear(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let shape = r#"body must be JSON: {"name": "...", "kind": "picture|banner|accolades"}"#;
        Guard::guarded_as(&api, &req, "/api/people/profile/clear", true, |who| {
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let (Some(name), Some(kind)) = (
                doc.get("name").and_then(|v| v.as_str()),
                doc.get("kind")
                    .and_then(|v| v.as_str())
                    .and_then(crate::profiles::Part::parse),
            ) else {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            };
            match api.people.list() {
                Ok(all) if all.iter().any(|p| *p.name() == name) => {}
                Ok(_) => {
                    return Reply::error_response(
                        &crate::people::Refused::Unknown(name.to_string()).into(),
                    )
                }
                Err(e) => return Reply::error_response(&e),
            }
            match api.profiles.take_down(name, kind) {
                Ok(_) => {
                    api.moderation.note(
                        crate::login::now(),
                        who.audit_name(),
                        "take down",
                        Some(name),
                        kind.as_str(),
                    );
                    HttpResponse::Ok().json(
                        serde_json::json!({ "name": name, "kind": kind.as_str(), "cleared": true }),
                    )
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/people/rules`: `{"twoFactor": bool, "passwordDays": n}`.
    pub(in crate::http) async fn post_people_rules(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/people/rules", true, |who| {
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let Ok(rules) = serde_json::from_slice::<crate::login::Rules>(&body) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"twoFactor": true|false, "passwordDays": 0..1200}"#,
                );
            };
            if rules.password_days() > crate::login::MAX_PASSWORD_DAYS {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    &format!(
                        "a password can be kept for at most {} days",
                        crate::login::MAX_PASSWORD_DAYS
                    ),
                );
            }
            // Whoever turns two-factor sign-in on has a second factor already,
            // or the rule would hold them to their own account the moment it
            // took. The spare key has no account to hold.
            if let Some(person) = who.person() {
                if rules.two_factor()
                    && !api.login.rules().two_factor()
                    && !api.login.factors(person.name()).any()
                {
                    return HttpResponse::Conflict().json(serde_json::json!({
                        "error": "add an authenticator app or a passkey to your own account first",
                        "needsOwnFactor": true,
                    }));
                }
            }
            match api.login.set_rules(rules) {
                Ok(()) => {
                    LoginMarks::reconcile_login(&api);
                    HttpResponse::Ok().json(rules)
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }
}
