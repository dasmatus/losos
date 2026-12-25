//! A person's own factors over JSON: list them, type the password again
//! (`user/session/elevation`), add and remove an app (`secondfactor/totp`)
//! and passkeys (`secondfactor/webauthn/credential`). Authelia's paths
//! where it had one; Authelia's mailed code is a password here.

use super::super::manage::gate::Gate;
use super::super::page::SignInPage;
use super::super::passkey::wire::{Attestation, Credential};
use super::super::service::Service;
use super::super::token::Token;
use super::{Asked, Envelope};
use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};

/// The paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManageRoute {
    Factors,
    Elevation,
    Totp,
    TotpRegister,
    PasskeyRegister,
    Passkey,
}

impl ManageRoute {
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::Factors => "/auth/api/user/factors",
            Self::Elevation => "/auth/api/user/session/elevation",
            Self::Totp => "/auth/api/secondfactor/totp",
            Self::TotpRegister => "/auth/api/secondfactor/totp/register",
            Self::PasskeyRegister => "/auth/api/secondfactor/webauthn/credential/register",
            Self::Passkey => "/auth/api/secondfactor/webauthn/credential/{id}",
        }
    }

    /// Register the routes.
    pub fn register(cfg: &mut web::ServiceConfig) {
        cfg.route(Self::Factors.path(), web::get().to(Api::factors))
            .route(Self::Elevation.path(), web::post().to(Api::elevate))
            .route(Self::TotpRegister.path(), web::put().to(Api::begin_app))
            .route(Self::TotpRegister.path(), web::post().to(Api::confirm_app))
            .route(Self::Totp.path(), web::delete().to(Api::remove_app))
            .route(
                Self::PasskeyRegister.path(),
                web::get().to(Api::begin_passkey),
            )
            .route(
                Self::PasskeyRegister.path(),
                web::post().to(Api::finish_passkey),
            )
            .route(Self::Passkey.path(), web::delete().to(Api::remove_passkey));
    }
}

/// `{"password"}` or `{"token"}`: what is typed to open or confirm.
#[derive(Debug, Deserialize)]
pub(super) struct Typed {
    #[serde(default)]
    password: String,
    #[serde(default)]
    token: String,
}

/// A new passkey's answer and its label.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(parts)]
pub(super) struct NewPasskey {
    #[serde(default)]
    description: String,
    response: Credential<Attestation>,
}

/// The handlers.
pub(super) struct Api;

impl Api {
    /// The answer for `gate`, naming it so the account pane can act.
    #[must_use]
    pub(super) fn gate(gate: Gate) -> HttpResponse {
        let builder = match gate {
            Gate::SignIn | Gate::SecondStep => HttpResponse::Unauthorized(),
            Gate::Elevate => HttpResponse::Forbidden(),
            Gate::Refused => HttpResponse::BadRequest(),
            Gate::Banned => HttpResponse::TooManyRequests(),
            Gate::Unavailable => HttpResponse::ServiceUnavailable(),
        };
        Envelope::Ko.answer(builder, Some(json!({ "reason": gate.reason() })))
    }

    /// Run `work` off the async threads with what a change needs, after
    /// checking the request came from a page of this box when `changes`.
    pub(super) async fn run<Out: Send + 'static>(
        req: &HttpRequest,
        service: web::Data<Service>,
        changes: bool,
        work: impl FnOnce(&Service, Option<&Token>, &Asked, u64) -> Result<Out, Gate> + Send + 'static,
    ) -> Result<Out, Box<HttpResponse>> {
        let asked = Asked::of(req);
        if changes && !SignInPage::same_site(req, asked.host()) {
            return Err(Box::new(Self::gate(Gate::Refused)));
        }
        let outcome =
            web::block(move || work(&service, asked.token().as_ref(), &asked, Asked::now())).await;
        match outcome {
            Ok(Ok(out)) => Ok(out),
            Ok(Err(gate)) => Err(Box::new(Self::gate(gate))),
            Err(_) => Err(Box::new(Self::gate(Gate::Unavailable))),
        }
    }

    pub(super) fn done(data: Option<Value>) -> HttpResponse {
        Envelope::Ok.answer(HttpResponse::Ok(), data)
    }

    /// The person's factors.
    pub(super) async fn factors(req: HttpRequest, service: web::Data<Service>) -> HttpResponse {
        let listed = Self::run(&req, service, false, |s, token, _, now| {
            s.listing(token, now)
        })
        .await;
        listed.map_or_else(
            |e| *e,
            |listing| Self::done(serde_json::to_value(listing).ok()),
        )
    }

    /// Type the password again.
    pub(super) async fn elevate(
        req: HttpRequest,
        body: web::Json<Typed>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let password = body.into_inner().password;
        let until = Self::run(&req, service, true, move |s, token, asked, now| {
            s.elevate(token, &password, asked.address(), now)
        })
        .await;
        until.map_or_else(
            |e| *e,
            |until| Self::done(Some(json!({ "elevatedUntil": until }))),
        )
    }

    /// A new app secret, as Authelia's `PUT totp/register` answered.
    pub(super) async fn begin_app(req: HttpRequest, service: web::Data<Service>) -> HttpResponse {
        let app = Self::run(&req, service, true, |s, token, asked, now| {
            s.begin_app(token, asked.host(), now)
        })
        .await;
        app.map_or_else(
            |e| *e,
            |app| {
                Self::done(Some(
                    json!({ "base32_secret": app.secret(), "otpauth_url": app.uri() }),
                ))
            },
        )
    }

    /// Keep the app once its first code matches.
    pub(super) async fn confirm_app(
        req: HttpRequest,
        body: web::Json<Typed>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let code = body.into_inner().token;
        let kept = Self::run(&req, service, true, move |s, token, asked, now| {
            s.confirm_app(token, &code, asked.address(), now)
        })
        .await;
        kept.map_or_else(|e| *e, |()| Self::done(None))
    }

    /// Remove the app.
    pub(super) async fn remove_app(req: HttpRequest, service: web::Data<Service>) -> HttpResponse {
        let gone = Self::run(&req, service, true, |s, token, asked, now| {
            s.remove_app(token, asked.address(), now)
        })
        .await;
        gone.map_or_else(|e| *e, |()| Self::done(None))
    }
}
