//! The second step and passkey sign-in over JSON, at Authelia's paths:
//! `secondfactor/totp`, `secondfactor/webauthn`, and `firstfactor/passkey`
//! for a passkey with no password first.

use super::super::page::SignInPage;
use super::super::passkey::wire::{AssertionReply, Credential};
use super::super::redirect::Target;
use super::super::service::{Refusal, Service};
use super::{Asked, Envelope};
use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;

/// The paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecondRoute {
    Totp,
    Webauthn,
    Passkey,
}

impl SecondRoute {
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::Totp => "/auth/api/secondfactor/totp",
            Self::Webauthn => "/auth/api/secondfactor/webauthn",
            Self::Passkey => "/auth/api/firstfactor/passkey",
        }
    }

    /// Register the routes.
    pub fn register(cfg: &mut web::ServiceConfig) {
        cfg.route(Self::Totp.path(), web::post().to(Api::totp))
            .route(Self::Webauthn.path(), web::get().to(Api::webauthn_options))
            .route(Self::Webauthn.path(), web::post().to(Api::webauthn))
            .route(Self::Passkey.path(), web::get().to(Api::passkey_options))
            .route(Self::Passkey.path(), web::post().to(Api::passkey));
    }
}

/// `POST secondfactor/totp`'s body.
#[derive(Debug, Deserialize)]
pub(super) struct Code {
    token: String,
    #[serde(default, rename = "targetURL")]
    target_url: Option<String>,
}

/// A passkey's answer, where it was going, and whether to stay signed in.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(parts)]
pub(super) struct Signed {
    response: Credential<AssertionReply>,
    #[serde(default, rename = "targetURL")]
    target_url: Option<String>,
    #[serde(default, rename = "keepMeLoggedIn")]
    keep_me_logged_in: bool,
}

/// The handlers.
pub(super) struct Api;

impl Api {
    pub(super) fn passed(asked: &Asked, target: Option<&str>) -> HttpResponse {
        let target = target.and_then(|t| Target::check(t, asked.host()));
        let data = target.map(|t| json!({ "redirect": t.as_str() }));
        Envelope::Ok.answer(HttpResponse::Ok(), data)
    }

    pub(super) fn refused(refusal: Refusal) -> HttpResponse {
        let builder = match refusal {
            Refusal::Wrong => HttpResponse::Unauthorized(),
            Refusal::Banned => HttpResponse::TooManyRequests(),
        };
        Envelope::Ko.answer(builder, None)
    }

    /// A code from the authenticator app.
    pub(super) async fn totp(
        req: HttpRequest,
        body: web::Json<Code>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let (Some(token), true) = (
            asked.token().clone(),
            SignInPage::same_site(&req, asked.host()),
        ) else {
            return Self::refused(Refusal::Wrong);
        };
        let Code {
            token: code,
            target_url,
        } = body.into_inner();
        let address = asked.address().clone();
        let outcome =
            web::block(move || service.second_by_app(&token, &code, &address, Asked::now())).await;
        match outcome {
            Ok(Ok(())) => Self::passed(&asked, target_url.as_deref()),
            Ok(Err(refusal)) => Self::refused(refusal),
            Err(_) => Self::refused(Refusal::Wrong),
        }
    }

    /// Options for the second step's passkeys.
    pub(super) async fn webauthn_options(
        req: HttpRequest,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let Some(token) = asked.token().clone() else {
            return Self::refused(Refusal::Wrong);
        };
        let host = asked.host().clone();
        let options = web::block(move || service.second_options(&token, &host, Asked::now())).await;
        match options {
            Ok(Some(options)) => Envelope::Ok.answer(HttpResponse::Ok(), Some(options)),
            _ => Self::refused(Refusal::Wrong),
        }
    }

    /// A passkey's answer as the second step.
    pub(super) async fn webauthn(
        req: HttpRequest,
        body: web::Json<Signed>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let (Some(token), true) = (
            asked.token().clone(),
            SignInPage::same_site(&req, asked.host()),
        ) else {
            return Self::refused(Refusal::Wrong);
        };
        let Signed {
            response,
            target_url,
            ..
        } = body.into_inner();
        let (host, address) = (asked.host().clone(), asked.address().clone());
        let outcome = web::block(move || {
            service.second_by_passkey(&token, &host, &response, &address, Asked::now())
        })
        .await;
        match outcome {
            Ok(Ok(())) => Self::passed(&asked, target_url.as_deref()),
            Ok(Err(refusal)) => Self::refused(refusal),
            Err(_) => Self::refused(Refusal::Wrong),
        }
    }
}
