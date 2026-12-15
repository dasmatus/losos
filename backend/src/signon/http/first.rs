//! Signing in and out, and what the sign-in pages ask about the session:
//! `firstfactor`, `logout` (and the `/auth/logout` page), `state`,
//! `user/info` and `health`, with Authelia's request and answer shapes.

use super::super::cookie::Cookie;
use super::super::lifetime::Lifetime;
use super::super::redirect::Target;
use super::super::service::Service;
use super::{Asked, Envelope};
use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;

/// `POST firstfactor`'s body.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FirstFactor {
    username: String,
    password: String,
    #[serde(default)]
    keep_me_logged_in: bool,
    #[serde(default, rename = "targetURL")]
    target_url: Option<String>,
}

/// `POST logout`'s body, and the `/auth/logout` page's query.
#[derive(Debug, Default, Deserialize)]
pub(super) struct Leaving {
    #[serde(default, rename = "targetURL")]
    target_url: Option<String>,
    #[serde(default)]
    rd: Option<String>,
}

/// The handlers.
pub(super) struct Api;

impl Api {
    /// Whether the service answers.
    pub(super) fn health() -> std::future::Ready<HttpResponse> {
        std::future::ready(Envelope::Ok.answer(HttpResponse::Ok(), None))
    }

    /// Check a name and a password and begin a session.
    pub(super) async fn first_factor(
        req: HttpRequest,
        body: web::Json<FirstFactor>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let FirstFactor {
            username,
            password,
            keep_me_logged_in,
            target_url,
        } = body.into_inner();
        let old = asked.token.clone();
        let address = asked.address.clone();
        let outcome = web::block(move || {
            let now = Asked::now();
            if let Some(old) = old {
                service.sign_out(&old, &address, now);
            }
            service.sign_in(&username, &password, &address, keep_me_logged_in, now)
        })
        .await;
        let Ok(Ok(token)) = outcome else {
            return Envelope::Ko.answer(HttpResponse::Unauthorized(), None);
        };
        let lasting = keep_me_logged_in.then(|| Lifetime::Remember.seconds());
        let mut reply = HttpResponse::Ok();
        reply.insert_header(("Set-Cookie", Cookie::Session.set(&token, lasting)));
        let target = target_url
            .as_deref()
            .and_then(|t| Target::check(t, &asked.host));
        let data = target.map(|t| json!({ "redirect": t.as_str() }));
        Envelope::Ok.answer(reply, data)
    }

    /// End the session; say whether the target is safe to follow.
    pub(super) async fn logout(
        req: HttpRequest,
        body: Option<web::Json<Leaving>>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let leaving = body.map(web::Json::into_inner).unwrap_or_default();
        let safe = leaving
            .target_url
            .as_deref()
            .and_then(|t| Target::check(t, &asked.host))
            .is_some();
        Self::end(&asked, service).await;
        let mut reply = HttpResponse::Ok();
        reply.insert_header(("Set-Cookie", Cookie::Session.clear()));
        Envelope::Ok.answer(reply, Some(json!({ "safeTargetURL": safe })))
    }

    /// The `/auth/logout?rd=` page every app's Sign out button opens.
    pub(super) async fn logout_page(
        req: HttpRequest,
        query: web::Query<Leaving>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let target = query
            .rd
            .as_deref()
            .and_then(|t| Target::check(t, &asked.host));
        Self::end(&asked, service).await;
        HttpResponse::Found()
            .insert_header(("Set-Cookie", Cookie::Session.clear()))
            .insert_header(("Location", target.as_ref().map_or("/", Target::as_str)))
            .insert_header(("Cache-Control", "no-store"))
            .finish()
    }

    async fn end(asked: &Asked, service: web::Data<Service>) {
        if let Some(token) = asked.token.clone() {
            let address = asked.address.clone();
            let _ = web::block(move || service.sign_out(&token, &address, Asked::now())).await;
        }
    }

    /// Who is signed in, and how far: 0 nobody, 1 password, 2 second step.
    pub(super) async fn state(req: HttpRequest, service: web::Data<Service>) -> HttpResponse {
        let asked = Asked::of(&req);
        let verdict = web::block(move || service.check(asked.token.as_ref(), "/", Asked::now()))
            .await
            .ok();
        let (name, level) = verdict
            .and_then(|v| Some((v.person?.name, v.session?.level.number())))
            .unwrap_or_default();
        let data = json!({ "username": name, "authentication_level": level, "default_redirection_url": "" });
        Envelope::Ok.answer(HttpResponse::Ok(), Some(data))
    }

    /// The signed-in person's second steps (none until they can add one).
    pub(super) async fn user_info(req: HttpRequest, service: web::Data<Service>) -> HttpResponse {
        let asked = Asked::of(&req);
        let verdict = web::block(move || service.check(asked.token.as_ref(), "/", Asked::now()))
            .await
            .ok();
        let Some(person) = verdict.and_then(|v| v.person) else {
            return Envelope::Ko.answer(HttpResponse::Forbidden(), None);
        };
        let data = json!({
            "display_name": person.display_name, "method": "totp",
            "has_webauthn": false, "has_totp": false, "has_duo": false,
        });
        Envelope::Ok.answer(HttpResponse::Ok(), Some(data))
    }
}
