//! The session cookie, `losos_session`, as Authelia named it: the no-script
//! pages and nginx's rules read it by that name.
//!
//! Host-only (no `Domain`), `Secure`, `HttpOnly`, `SameSite=Lax`, on `/`.

use super::token::Token;

/// The session cookie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cookie {
    /// `losos_session`.
    Session,
}

impl Cookie {
    /// The cookie's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Session => "losos_session",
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
            "{}={}; Path=/; Secure; HttpOnly; SameSite=Lax{lasting}",
            self.name(),
            token.expose()
        )
    }

    /// The `Set-Cookie` value that takes the cookie away.
    #[must_use]
    pub fn clear(self) -> String {
        format!(
            "{}=; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=0",
            self.name()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Cookie;
    use crate::signon::token::Token;

    #[test]
    fn reads_the_session_among_other_cookies() {
        let token = "b".repeat(43);
        let header = format!("theme=dark; losos_session={token}; other=1");
        assert_eq!(
            Cookie::Session.read(&header).map(|t| t.expose().to_owned()),
            Some(token)
        );
    }

    #[test]
    fn ignores_a_malformed_session_and_a_lookalike_name() {
        assert!(Cookie::Session.read("losos_session=short").is_none());
        let token = "c".repeat(43);
        assert!(Cookie::Session
            .read(&format!("xlosos_session={token}"))
            .is_none());
    }

    #[test]
    fn sets_a_host_only_secure_cookie() {
        let token = Token::parse(&"d".repeat(43)).expect("shape");
        let set = Cookie::Session.set(&token, None);
        assert!(set.contains("Secure; HttpOnly; SameSite=Lax"));
        assert!(!set.contains("Domain"));
        assert!(!set.contains("Max-Age"));
        assert!(Cookie::Session
            .set(&token, Some(60))
            .ends_with("Max-Age=60"));
        assert!(Cookie::Session.clear().ends_with("Max-Age=0"));
    }
}
