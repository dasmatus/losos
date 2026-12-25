//! The Matrix token a request carries, read the way Synapse reads it, so
//! that `/internal/chat/authz` judges the very token the homeserver will
//! take: the query parameter percent-decoded, and nothing ambiguous.

use alloc::string::{String, ToString};

use url::form_urlencoded;

/// The token of a request, from the `Authorization: Bearer` header or the
/// deprecated `access_token` query parameter of its original URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Presented {
    /// No token at all.
    Nothing,
    /// Exactly one token, decoded.
    One(String),
    /// A header and a query token, or the query parameter twice: Synapse
    /// refuses the first and takes the first of the second, so neither
    /// may be judged by a guess.
    Ambiguous,
}

impl Presented {
    /// The token of a request with this `Authorization` header and URL.
    #[must_use]
    pub fn of(authorization: Option<&str>, original_url: &str) -> Self {
        let header = authorization.and_then(Self::bearer);
        let mut query = Self::query_tokens(original_url);
        let first = query.next();
        if query.next().is_some() {
            return Self::Ambiguous;
        }
        match (header, first) {
            (Some(_), Some(_)) => Self::Ambiguous,
            (Some(token), None) | (None, Some(token)) => Self::One(token),
            (None, None) => Self::Nothing,
        }
    }

    /// The token itself, when there is exactly one.
    #[must_use]
    pub fn token(&self) -> Option<&str> {
        match self {
            Self::One(token) => Some(token),
            Self::Nothing | Self::Ambiguous => None,
        }
    }

    /// `Bearer <token>`, as Synapse takes it: that word, one space, one
    /// token.
    fn bearer(header: &str) -> Option<String> {
        let token = header.strip_prefix("Bearer ")?;
        (!token.is_empty() && !token.contains(' ')).then(|| token.to_string())
    }

    /// Every `access_token` in the URL's query, percent-decoded.
    fn query_tokens(original_url: &str) -> impl Iterator<Item = String> + '_ {
        let query = original_url.split_once('?').map_or("", |(_, query)| query);
        form_urlencoded::parse(query.as_bytes())
            .filter(|(key, _)| key == "access_token")
            .map(|(_, value)| value.into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_read_from_the_header_or_the_old_query_parameter() {
        let one = |t: &str| Presented::One(t.to_string());
        assert_eq!(Presented::of(Some("Bearer abc"), "/x"), one("abc"));
        assert_eq!(
            Presented::of(
                None,
                "https://h/_matrix/media/v3/download/a/b?access_token=xyz&x=1"
            ),
            one("xyz")
        );
        assert_eq!(Presented::of(Some("Basic Zm9v"), "/x"), Presented::Nothing);
        assert_eq!(Presented::of(Some("Bearer a b"), "/x"), Presented::Nothing);
        assert_eq!(Presented::of(None, "/x"), Presented::Nothing);
    }

    #[test]
    fn query_tokens_are_decoded_as_the_homeserver_decodes_them() {
        assert_eq!(
            Presented::of(None, "/x?access_token=%61pp1"),
            Presented::One("app1".to_string())
        );
        assert_eq!(
            Presented::of(None, "/x?access_token=a%2Bb+c"),
            Presented::One("a+b c".to_string())
        );
    }

    #[test]
    fn two_tokens_in_one_request_are_ambiguous() {
        for (header, url) in [
            (None, "/x?access_token=a&access_token=b"),
            (Some("Bearer a"), "/x?access_token=b"),
            (Some("Bearer a"), "/x?access_token=a"),
        ] {
            assert_eq!(
                Presented::of(header, url),
                Presented::Ambiguous,
                "{header:?} {url}"
            );
            assert_eq!(Presented::of(header, url).token(), None);
        }
    }
}
