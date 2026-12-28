//! The session cookie, `losos_session`, as Authelia named it (the no-script
//! pages and nginx's rules read it by that name), and the two cookies only
//! the sign-in pages read. All host-only (no `Domain`), `Secure`, `HttpOnly`.

use super::lifetime::Lifetime;
use super::token::Token;
use alloc::format;
use alloc::string::String;

/// The cookies LosOS Login sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cookie {
    /// `losos_session`.
    Session,
    /// A browser someone signed in with before (`known_browsers`).
    Browser,
    /// The other half of a form's hidden field (`page::form_proof`).
    /// `__Host-`: no other name of the box can set it.
    Form,
}

impl Cookie {
    /// The cookie's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Session => "losos_session",
            Self::Browser => "losos_browser",
            Self::Form => "__Host-losos_form",
        }
    }

    /// Where the browser sends it.
    fn reach(self) -> &'static str {
        match self {
            Self::Session => "Path=/; Secure; HttpOnly; SameSite=Lax",
            Self::Browser => "Path=/auth; Secure; HttpOnly; SameSite=Strict",
            Self::Form => "Path=/; Secure; HttpOnly; SameSite=Strict",
        }
    }

    /// The token in a `Cookie` request header, if one with a token's shape
    /// is there. A cookie of the same name with another shape is ignored.
    #[must_use]
    pub fn read(self, header: &str) -> Option<Token> {
        header
            .split(';')
            .filter_map(|pair| pair.trim().split_once('='))
            .filter(|(name, _)| *name == self.name())
            .find_map(|(_, value)| Token::parse(value))
    }

    /// The `Set-Cookie` value that hands `token` to the browser. With
    /// `remember`, the cookie outlives the browser for `max_age` seconds.
    #[must_use]
    pub fn set(self, token: &Token, remember: Option<u64>) -> String {
        let lasting = remember.map_or_else(String::new, |age| format!("; Max-Age={age}"));
        format!(
            "{}={}; {}{lasting}",
            self.name(),
            token.expose(),
            self.reach()
        )
    }

    /// The `Set-Cookie` value that has a browser known from now on.
    #[must_use]
    pub fn keep(self, token: &Token) -> String {
        self.set(token, Some(Lifetime::KnownBrowser.seconds()))
    }

    /// The `Set-Cookie` value that takes the cookie away.
    #[must_use]
    pub fn clear(self) -> String {
        format!("{}=; {}; Max-Age=0", self.name(), self.reach())
    }
}

#[cfg(test)]
mod tests;
