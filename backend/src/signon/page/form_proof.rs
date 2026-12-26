//! What shows that a form was on a page of this box when the browser does
//! not say: a random cookie, and the same value in a hidden field. Another
//! site can neither read the cookie nor set it, so it cannot fill in the
//! field. Needs no script.

use super::super::cookie::Cookie;
use super::super::token::Token;
use actix_web::http::header::{COOKIE, SET_COOKIE};
use actix_web::{HttpRequest, HttpResponse};

/// The proof one browser holds.
pub struct FormProof {
    token: Option<Token>,
    /// Whether the browser had it before this request.
    held: bool,
}

impl FormProof {
    /// The proof `req` came with, or a new one to hand out.
    #[must_use]
    pub fn of(req: &HttpRequest) -> FormProof {
        let held = req
            .headers()
            .get(COOKIE)
            .and_then(|value| value.to_str().ok())
            .and_then(|cookies| Cookie::Form.read(cookies));
        FormProof {
            held: held.is_some(),
            token: held.or_else(|| Token::fresh(&crate::ring_crypto::RingCrypto).ok()),
        }
    }

    /// The hidden field's value.
    #[must_use]
    pub fn field(&self) -> String {
        self.token
            .as_ref()
            .map_or_default(|token| token.expose().to_owned())
    }

    /// Whether `shown`, from a form, is what the browser held already.
    #[must_use]
    pub fn matches(&self, shown: Option<&str>) -> bool {
        let shown = shown.and_then(Token::parse);
        self.held
            && shown.is_some()
            && shown.map(|t| t.digest()) == self.token.as_ref().map(Token::digest)
    }

    /// `answer`, handing the browser its cookie if it had none.
    #[must_use]
    pub fn keep(&self, mut answer: HttpResponse) -> HttpResponse {
        let fresh = self.token.as_ref().filter(|_| !self.held);
        if let Some(value) = fresh.and_then(|token| Cookie::Form.set(token, None).parse().ok()) {
            answer.headers_mut().append(SET_COOKIE, value);
        }
        answer
    }
}
