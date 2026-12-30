//! What a person may open, and a new password for them.

use crate::http::devices::marks::LoginMarks;
use crate::http::guard::Guard;
use crate::http::people::groups::Groups;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_wire_core::field::Field;

/// What a person may open, and a new password for them.
pub(in crate::http) struct PeopleAccess;

impl PeopleAccess {
    /// `POST /api/people/access`: `{"name", "groups"}` in place of what they
    /// had. Nobody changes their own, and the owner's stays.
    pub(in crate::http) async fn post_person_access(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/people/access", true, |who| {
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let Some((name, doc)) = Field::named(&body) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"name": "...", "groups": [...]}"#,
                );
            };
            let groups = match Groups::requested_groups(&api, &doc) {
                Ok(g) => g,
                Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &e),
            };
            let by = who.person().map(|p| p.name().as_str());
            let before = api
                .people
                .list()
                .ok()
                .and_then(|all| all.into_iter().find(|p| *p.name() == name))
                .map(|p| Groups::role_words(&api, p.groups()));
            match api.people.set_access(&name, &groups, by) {
                Ok(()) => {
                    let after = Groups::role_words(&api, &groups);
                    if before.as_deref() != Some(after.as_str()) {
                        api.moderation.note(
                            crate::login::now(),
                            who.audit_name(),
                            "role",
                            Some(&name),
                            &after,
                        );
                    }
                    HttpResponse::Ok().json(serde_json::json!({ "name": name, "groups": groups }))
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/people/password`: `{"name", "password"}`, for someone who
    /// forgot theirs. The owner changes their own on the Account menu, which
    /// keeps their LosOS Cloud password in step.
    pub(in crate::http) async fn post_person_password(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/people/password", true, || {
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let Some((name, doc)) = Field::named(&body) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"name": "...", "password": "..."}"#,
                );
            };
            let secret = match doc
                .get("password")
                .and_then(|p| p.as_str())
                .ok_or_else(|| "a password is needed".to_string())
                .and_then(|p| api.new_password(&name, p))
            {
                Ok(s) => s,
                Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &e),
            };
            let owner = api
                .people
                .list()
                .ok()
                .and_then(|all| all.into_iter().find(|p| *p.name() == name))
                .is_some_and(|p| p.groups().iter().any(|g| g == crate::people::OWNER));
            if owner {
                return Reply::error_response(&crate::people::Refused::Owner(name).into());
            }
            match api.people.set_password(&name, &secret) {
                Ok(()) => {
                    LoginMarks::note_password(&api, &name);
                    HttpResponse::Ok().json(serde_json::json!({ "name": name, "changed": true }))
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }
}
