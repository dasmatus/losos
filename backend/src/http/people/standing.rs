//! Mutes and suspensions.

use crate::http::guard::Guard;
use crate::http::people::moderation::ModerationView;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;
use losos_wire_core::field::Field;

/// Mutes and suspensions.
pub(in crate::http) struct Standing;

impl Standing {
    /// The `name` of a moderation request, the person it names, and the body.
    fn moderation_target(
        api: &Api,
        who: &Principal,
        body: &[u8],
    ) -> Result<(String, serde_json::Value), Box<HttpResponse>> {
        let Some((name, doc)) = Field::named(body) else {
            return Err(Box::new(Reply::err(
                StatusCode::BAD_REQUEST,
                r#"body must be JSON: {"name": "...", "minutes"?: n, "reason"?: "..."}"#,
            )));
        };
        ModerationView::moderated(api, who, &name)?;
        Ok((name, doc))
    }

    /// `POST /api/moderation/mute`: `{"name", "minutes"?, "reason"?}`. They
    /// keep reading; they cannot send mail or change their profile.
    pub(in crate::http) async fn post_moderation_mute(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/moderation/mute", true, |who| {
            let (name, doc) = match Self::moderation_target(&api, who, &body) {
                Ok(t) => t,
                Err(resp) => return *resp,
            };
            let hold =
                match crate::moderation::Hold::parse(&doc, who.audit_name(), crate::login::now()) {
                    Ok(h) => h,
                    Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &e),
                };
            match api.moderation.mute(&name, hold.clone()) {
                Ok(()) => {
                    HttpResponse::Ok().json(serde_json::json!({ "name": name, "muted": hold }))
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/moderation/unmute`: `{"name"}`.
    pub(in crate::http) async fn post_moderation_unmute(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/moderation/unmute", true, |who| {
            let (name, _) = match Self::moderation_target(&api, who, &body) {
                Ok(t) => t,
                Err(resp) => return *resp,
            };
            match api
                .moderation
                .unmute(&name, who.audit_name(), crate::login::now())
            {
                Ok(()) => {
                    HttpResponse::Ok().json(serde_json::json!({ "name": name, "muted": null }))
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/moderation/suspend`: `{"name", "minutes"?, "reason"?}`. LosOS
    /// Login stops letting them in at their next click; nothing of theirs is
    /// deleted.
    pub(in crate::http) async fn post_moderation_suspend(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/moderation/suspend", true, |who| {
            let (name, doc) = match Self::moderation_target(&api, who, &body) {
                Ok(t) => t,
                Err(resp) => return *resp,
            };
            let hold =
                match crate::moderation::Hold::parse(&doc, who.audit_name(), crate::login::now()) {
                    Ok(h) => h,
                    Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &e),
                };
            let by = who.person().map(|p| p.name().as_str());
            if let Err(e) = api.people.set_disabled(&name, true, by) {
                return Reply::error_response(&e);
            }
            match api.moderation.suspend(&name, hold.clone()) {
                Ok(()) => {
                    HttpResponse::Ok().json(serde_json::json!({ "name": name, "suspended": hold }))
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/moderation/unsuspend`: `{"name"}`.
    pub(in crate::http) async fn post_moderation_unsuspend(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/moderation/unsuspend", true, |who| {
            let (name, _) = match Self::moderation_target(&api, who, &body) {
                Ok(t) => t,
                Err(resp) => return *resp,
            };
            if let Err(e) = api.people.set_disabled(&name, false, None) {
                return Reply::error_response(&e);
            }
            match api
                .moderation
                .unsuspend(&name, who.audit_name(), crate::login::now())
            {
                Ok(()) => {
                    HttpResponse::Ok().json(serde_json::json!({ "name": name, "suspended": null }))
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }
}
