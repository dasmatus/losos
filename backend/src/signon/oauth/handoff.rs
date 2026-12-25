//! `POST /auth/api/oidc/session`: the LosOS app's window signed in with the
//! access token `losos auth login` was given. Only a client marked
//! `web_session` may; a web page cannot, since it never holds the token.
//! The session starts where the one that allowed the token had got, so a
//! second step passed then is not asked for again.

use super::http::OauthRoute;
use super::problem::Problem;
use super::Oauth;
use crate::signon::audit::Event;
use crate::signon::cookie::Cookie;
use crate::signon::http::{Asked, Envelope};
use crate::signon::lifetime::Lifetime;
use crate::signon::rules::Level;
use crate::signon::service::Service;
use crate::signon::token::Token;
use actix_web::{web, HttpRequest, HttpResponse};

impl Oauth {
    /// The person of the live Bearer token issued at `host`, when its client
    /// may open a session, and how far the session that allowed it had got.
    ///
    /// # Errors
    /// `invalid_grant` for any other token, or a store failure.
    pub fn session_holder(
        &self,
        header: &str,
        host: &str,
        now: u64,
    ) -> Result<(String, Level), Problem> {
        let token = header
            .strip_prefix("Bearer ")
            .ok_or(Problem::InvalidGrant)?;
        let (row, client) = self.live_access(token.trim(), host, now)?;
        if !client.web_session() {
            return Err(Problem::InvalidGrant);
        }
        Ok((row.name().clone(), row.level()))
    }
}

impl Service {
    /// Begin a session at `level` for `name`, whose token was checked. It
    /// is remembered, as the sign-in it comes from is.
    ///
    /// # Errors
    /// When the session cannot be written.
    pub fn sign_in_by_token(
        &self,
        (name, level): (&str, Level),
        address: &str,
        now: u64,
    ) -> anyhow::Result<Token> {
        let token = self.store().begin(name, level, true, now)?;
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
        let address = Asked::of(&req).into_address();
        let begun = Self::run(move || {
            let now = Asked::now();
            let (name, level) = oauth.session_holder(&header, &host, now)?;
            service
                .sign_in_by_token((&name, level), &address, now)
                .map_err(|e| Problem::logged(&e))
        })
        .await;
        match begun {
            Ok(token) => {
                let mut reply = HttpResponse::Ok();
                let month = Some(Lifetime::Remember.seconds());
                reply.insert_header(("Set-Cookie", Cookie::Session.set(&token, month)));
                Envelope::Ok.answer(reply, None)
            }
            Err(Problem::ServerError) => Self::problem(Problem::ServerError),
            Err(_) => Envelope::Ko.answer(HttpResponse::Unauthorized(), None),
        }
    }
}
