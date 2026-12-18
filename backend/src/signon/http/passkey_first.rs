//! Signing in with a passkey alone over JSON, at Authelia's path
//! `firstfactor/passkey`: options for any passkey of this box, then its
//! answer begins a session at two factors.

use super::super::cookie::Cookie;
use super::super::lifetime::Lifetime;
use super::super::page::SignInPage;
use super::super::service::{Refusal, Service};
use super::second::{Api, Signed};
use super::{Asked, Envelope};
use actix_web::{web, HttpRequest, HttpResponse};

impl Api {
    /// Options for signing in with a passkey alone.
    pub(super) async fn passkey_options(
        req: HttpRequest,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let host = Asked::of(&req).host;
        let options = web::block(move || service.passkey_options(&host, Asked::now())).await;
        match options {
            Ok(Some(options)) => Envelope::Ok.answer(HttpResponse::Ok(), Some(options)),
            _ => Self::refused(Refusal::Wrong),
        }
    }

    /// Begin a session from a passkey alone.
    pub(super) async fn passkey(
        req: HttpRequest,
        body: web::Json<Signed>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        if !SignInPage::same_site(&req, &asked.host) {
            return Self::refused(Refusal::Wrong);
        }
        let Signed {
            response,
            target_url,
            keep_me_logged_in,
        } = body.into_inner();
        let (host, address, old) = (
            asked.host.clone(),
            asked.address.clone(),
            asked.token.clone(),
        );
        let outcome = web::block(move || {
            let now = Asked::now();
            let token =
                service.sign_in_by_passkey(&host, &response, &address, keep_me_logged_in, now)?;
            if let Some(old) = old {
                service.sign_out(&old, &address, now);
            }
            Ok::<_, Refusal>(token)
        })
        .await;
        let token = match outcome {
            Ok(Ok(token)) => token,
            Ok(Err(refusal)) => return Self::refused(refusal),
            Err(_) => return Self::refused(Refusal::Wrong),
        };
        let lasting = keep_me_logged_in.then(|| Lifetime::Remember.seconds());
        let mut reply = Self::passed(&asked, target_url.as_deref());
        if let Ok(value) = Cookie::Session.set(&token, lasting).parse() {
            reply
                .headers_mut()
                .insert(actix_web::http::header::SET_COOKIE, value);
        }
        reply
    }
}
