//! Taking a person, or their second factors, off the box.

use crate::http::account::profiles::ProfileRoutes;
use crate::http::chat::office_sync::OfficeSync;
use crate::http::devices::marks::LoginMarks;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_wire_core::field::Field;

/// Taking a person, or their second factors, off the box.
pub(in crate::http) struct PeopleRemoval;

impl PeopleRemoval {
    /// `POST /api/people/remove`: `{"name"}`. They can no longer sign in; their
    /// accounts in LosOS Cloud and LosOS Repos, and the files in them, stay.
    pub(in crate::http) async fn post_person_remove(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(
            &api,
            &req,
            "/api/people/remove",
            true,
            |who| {
                if !api.people.headers() {
                    return Reply::not_standalone();
                }
                let Some((name, _)) = Field::named(&body) else {
                    return Reply::err(
                        StatusCode::BAD_REQUEST,
                        r#"body must be JSON: {"name": "..."}"#,
                    );
                };
                let by = who.person().map(|p| p.name().as_str());
                match api.people.remove(&name, by) {
                    Ok(()) => {
                        if let Err(e) = api.login.forget(&name) {
                            tracing::warn!(error = ?e, "a removed person's password date stayed");
                        }
                        if let Err(e) = api.profiles.forget(&name) {
                            tracing::warn!(error = ?e, "a removed person's profile stayed");
                        }
                        if let Some(secure) = &api.super_duper_secure {
                            if let Err(e) = secure.forget(&name) {
                                tracing::warn!(error = %e, "a removed person's SimpleX profile stayed");
                            }
                        }
                        // Every chat device they had, signed out (`crate::chat`).
                        match api.chat.close(&name) {
                            Ok(()) | Err(crate::chat::ChatError::Off) => {}
                            Err(e) => {
                                tracing::warn!(error = %e, person = %name, "a removed person's chat devices stayed signed in");
                            }
                        }
                        // Their access to shared documents is gone too, so they
                        // lose the document rooms that mirrored it (`office_rooms`).
                        if let Err((status, message)) = OfficeSync::office_sync_all(&api) {
                            tracing::warn!(status = %status, error = %message, person = %name, "a removed person's document rooms stayed as they were");
                        }
                        // A stale mesh share may still name them; their chat access
                        // ends with the account, whether or not that share is kept.
                        if let Err((status, message)) =
                            OfficeSync::office_remove_person(&api, &name)
                        {
                            tracing::warn!(status = %status, error = %message, person = %name, "a removed person stayed in a document room");
                        }
                        if let Err(e) = api.moderation.forget(&name) {
                            tracing::warn!(error = ?e, "a removed person's mutes stayed");
                        }
                        if let Err(e) = api.pictures.forget(&name) {
                            tracing::warn!(error = ?e, "a removed person's picture settings stayed");
                        }
                        if let Err(e) = ProfileRoutes::forget_look(&name) {
                            tracing::warn!(error = ?e, "a removed person's background stayed");
                        }
                        api.moderation.note(
                            crate::login::now(),
                            who.audit_name(),
                            "remove",
                            Some(&name),
                            "",
                        );
                        HttpResponse::Ok()
                            .json(serde_json::json!({ "name": name, "removed": true }))
                    }
                    Err(e) => Reply::error_response(&e),
                }
            },
        ).await
    }

    /// `POST /api/people/two-factor/reset`: `{"name"}`. Remove the person's
    /// authenticator app and passkeys, for someone who lost the phone or key.
    pub(in crate::http) async fn post_person_factors_reset(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/people/two-factor/reset", true, || {
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let Some((name, _)) = Field::named(&body) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"name": "..."}"#,
                );
            };
            let known = api
                .people
                .list()
                .is_ok_and(|all| all.iter().any(|p| *p.name() == name));
            if !known {
                return Reply::error_response(&crate::people::Refused::Unknown(name).into());
            }
            match api.login.reset_factors(&name) {
                Ok(()) => {
                    LoginMarks::reconcile_login(&api);
                    HttpResponse::Ok().json(serde_json::json!({ "name": name, "reset": true }))
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }
}
