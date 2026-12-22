//! `POST /auth/api/oidc/session`: the LosOS app's window signed in with the
//! access token `losos auth login` was given. Only a client marked
//! `web_session` may; a web page cannot, since it never holds the token.
//! The session starts at one factor, so a second step is still asked for.

use super::codes::Opaque;
use super::http::OauthRoute;
use super::problem::Problem;
use super::Oauth;
use crate::signon::audit::Event;
use crate::signon::cookie::Cookie;
use crate::signon::http::{Asked, Envelope};
use crate::signon::rules::Level;
use crate::signon::service::Service;
use crate::signon::token::Token;
use actix_web::{web, HttpRequest, HttpResponse};

impl Oauth {
    /// The person whose live access token, issued at `host`, is in an
    /// `Authorization: Bearer` header, when its client may open a session.
    ///
    /// # Errors
    /// `invalid_grant` for any other token, or a store failure.
    pub fn session_holder(&self, header: &str, host: &str, now: u64) -> Result<String, Problem> {
        let token = header
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|token| token.starts_with(Opaque::Access.prefix()))
            .ok_or(Problem::InvalidGrant)?;
        let row = self
            .grants
            .token(&Opaque::digest(token))
            .map_err(|e| Problem::logged(&e))?
            .filter(|row| {
                row.kind == Opaque::Access
                    && now < row.expires
                    && row.host.eq_ignore_ascii_case(host)
            })
            .ok_or(Problem::InvalidGrant)?;
        let allowed = self
            .clients
            .get(&row.client)
            .is_some_and(|client| client.web_session);
        if !allowed {
            return Err(Problem::InvalidGrant);
        }
        self.holder(&row.name)
            .map(|person| person.name)
            .ok_or(Problem::InvalidGrant)
    }
}

impl Service {
    /// Begin a session for `name`, whose token was checked: one factor, so
    /// a second step is still asked for, and never remembered.
    ///
    /// # Errors
    /// When the session cannot be written.
    pub fn sign_in_by_token(&self, name: &str, address: &str, now: u64) -> anyhow::Result<Token> {
        let token = self.store.begin(name, Level::OneFactor, false, now)?;
        Event::TokenSignIn.record(name, address);
        Ok(token)
    }
}

impl OauthRoute {
    /// Answer with the session cookie, or 401 for anything but a live token.
    pub(super) async fn session(
        req: HttpRequest,
        oauth: web::Data<Oauth>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let header = req
            .headers()
            .get(actix_web::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let host = Self::host(&req).unwrap_or_default();
        let address = Asked::of(&req).address;
        let begun = Self::run(move || {
            let now = Asked::now();
            let name = oauth.session_holder(&header, &host, now)?;
            service
                .sign_in_by_token(&name, &address, now)
                .map_err(|e| Problem::logged(&e))
        })
        .await;
        match begun {
            Ok(token) => {
                let mut reply = HttpResponse::Ok();
                reply.insert_header(("Set-Cookie", Cookie::Session.set(&token, None)));
                Envelope::Ok.answer(reply, None)
            }
            Err(Problem::ServerError) => Self::problem(Problem::ServerError),
            Err(_) => Envelope::Ko.answer(HttpResponse::Unauthorized(), None),
        }
    }
}
