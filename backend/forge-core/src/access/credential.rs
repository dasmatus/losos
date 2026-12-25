//! What a request offers to say who sent it.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use base64::Engine;

/// What an `Authorization` header offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credential {
    /// `Basic`: git sends the user name and, from a credential helper, the
    /// token as the password.
    Basic { user: String, password: String },
    /// `token <value>` or `Bearer <value>`.
    Token(String),
}

impl Credential {
    #[must_use]
    pub fn parse(header: &str) -> Option<Credential> {
        let (scheme, rest) = header.trim().split_once(' ')?;
        let rest = rest.trim();
        match scheme.to_ascii_lowercase().as_str() {
            "basic" => {
                let raw = base64::engine::general_purpose::STANDARD
                    .decode(rest)
                    .ok()?;
                let text = String::from_utf8(raw).ok()?;
                let (user, password) = text.split_once(':')?;
                Some(Credential::Basic {
                    user: user.to_string(),
                    password: password.to_string(),
                })
            }
            "token" | "bearer" if !rest.is_empty() => Some(Credential::Token(rest.to_string())),
            _ => None,
        }
    }

    /// The values that may be a token, in the order to try them. A Basic
    /// header from git carries the token as the password, but some tools
    /// put it in the user name instead.
    #[must_use]
    pub fn candidates(&self) -> Vec<&str> {
        let mut values = match self {
            Credential::Token(token) => vec![token.as_str()],
            Credential::Basic { user, password } => vec![password.as_str(), user.as_str()],
        };
        values.retain(|value| !value.is_empty());
        values
    }
}

/// Why a request was turned away before it reached a repository.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    /// Credentials were offered and were wrong: 401, never "nobody".
    #[error("the token is not one this box made")]
    BadCredentials,
    /// The account the header names cannot be an account here.
    #[error("{0}")]
    BadName(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;

    fn basic(user: &str, password: &str) -> String {
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"))
        )
    }

    #[test]
    fn headers_parse_both_ways_git_and_tools_send_them() {
        assert_eq!(
            Credential::parse(&basic("notshared", "abc")),
            Some(Credential::Basic {
                user: "notshared".into(),
                password: "abc".into()
            })
        );
        assert_eq!(
            Credential::parse("token abc"),
            Some(Credential::Token("abc".into()))
        );
        assert_eq!(
            Credential::parse("Bearer abc"),
            Some(Credential::Token("abc".into()))
        );
        assert_eq!(Credential::parse("Digest x"), None);
        assert_eq!(Credential::parse("Basic !!!"), None);
    }

    #[test]
    fn the_password_is_tried_before_the_user_name_and_empty_values_never() {
        let offered = |header: &str| {
            let found = Credential::parse(header).unwrap();
            found
                .candidates()
                .into_iter()
                .map(String::from)
                .collect::<Vec<_>>()
        };
        assert_eq!(offered(&basic("name", "abc")), ["abc", "name"]);
        assert_eq!(offered(&basic("abc", "")), ["abc"]);
        assert_eq!(offered("token abc"), ["abc"]);
    }
}
