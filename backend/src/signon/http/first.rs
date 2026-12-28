//! Signing in, and what the sign-in pages ask about the session:
//! `firstfactor`, `state`, `user/info` and `health`, with Authelia's
//! request and answer shapes. [`super::leaving`] has signing out.

use super::super::cookie::Cookie;
use super::super::lifetime::Lifetime;
use super::super::password_sign_in::Origin;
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
        let old = asked.token().clone();
        let (address, browser) = (asked.address().clone(), asked.browser().clone());
        let outcome = web::block(move || {
            let now = Asked::now();
            if let Some(old) = old {
                service.sign_out(&old, &address, now);
            }
            let origin = Origin::new(&address, browser.as_ref());
            let token = service.sign_in(&username, &password, origin, keep_me_logged_in, now)?;
            let browser = service.greet_browser(browser, &username, now);
            Ok::<_, super::super::service::Refusal>((token, browser))
        })
        .await;
        let Ok(Ok((token, browser))) = outcome else {
            return Envelope::Ko.answer(HttpResponse::Unauthorized(), None);
        };
        let lasting = keep_me_logged_in.then(|| Lifetime::Remember.seconds());
        let mut reply = HttpResponse::Ok();
        reply.insert_header(("Set-Cookie", Cookie::Session.set(&token, lasting)));
        if let Some(browser) = browser {
            reply.append_header(("Set-Cookie", Cookie::Browser.keep(&browser)));
        }
        let target = target_url
            .as_deref()
            .and_then(|t| Target::check(t, asked.host()));
        let data = target.map(|t| json!({ "redirect": t.as_str() }));
        Envelope::Ok.answer(reply, data)
    }

    /// Who is signed in, and how far: 0 nobody, 1 password, 2 second step.
    pub(super) async fn state(req: HttpRequest, service: web::Data<Service>) -> HttpResponse {
        let asked = Asked::of(&req);
        let verdict = web::block(move || service.check(asked.token().as_ref(), "/", Asked::now()))
            .await
            .ok();
        let (name, level) = verdict
            .and_then(|v| {
                Some((
                    v.person().as_ref()?.name().clone(),
                    v.session().as_ref()?.level().number(),
                ))
            })
            .unwrap_or_default();
        let data = json!({ "username": name, "authentication_level": level, "default_redirection_url": "" });
        Envelope::Ok.answer(HttpResponse::Ok(), Some(data))
    }

    /// The signed-in person's second steps, also while the session waits at
    /// one: the sign-in without JavaScript picks its next form by them.
    pub(super) async fn user_info(req: HttpRequest, service: web::Data<Service>) -> HttpResponse {
        let asked = Asked::of(&req);
        let found = web::block(move || {
            let verdict = service.check(asked.token().as_ref(), "/", Asked::now());
            let person = verdict.person().clone()?;
            let holds = service.store().rows(|rows| rows.summary(person.name()));
            Some((person, holds))
        })
        .await
        .ok()
        .flatten();
        let Some((person, holds)) = found else {
            return Envelope::Ko.answer(HttpResponse::Forbidden(), None);
        };
        let holds = match holds {
            Ok(holds) => holds,
            Err(e) => {
                tracing::error!(error = %e, "reading second factors");
                return Envelope::Ko.answer(HttpResponse::InternalServerError(), None);
            }
        };
        let data = json!({
            "display_name": person.display_name(), "method": "totp",
            "has_webauthn": !holds.passkeys().is_empty(), "has_totp": holds.app(),
            "has_duo": false,
        });
        Envelope::Ok.answer(HttpResponse::Ok(), Some(data))
    }
}

#[cfg(test)]
mod tests;
