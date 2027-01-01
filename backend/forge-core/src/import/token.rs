//! What proves to a site that the person may read there.

use super::{Site, Source};
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

/// A token, or `name:token` for the sites that ask for both.
pub struct Token;

impl Token {
    /// Whether `token` can be one of that site's. It may not end a line or
    /// a quote of curl's settings.
    #[must_use]
    pub fn fits(source: &Source, token: &str) -> bool {
        if source.site() == Site::Github {
            return (20..=255).contains(&token.len())
                && token
                    .chars()
                    .all(|letter| letter.is_ascii_alphanumeric() || letter == '_');
        }
        (1..=1024).contains(&token.len())
            && token
                .chars()
                .all(|letter| letter.is_ascii_graphic() && !matches!(letter, '"' | '\\'))
    }

    /// The line of curl's settings that shows it to the API.
    #[must_use]
    pub fn setting(source: &Source, token: &str) -> String {
        if source.site() == Site::Git {
            return format!("user = \"{}\"\n", Self::pair(source, token));
        }
        if token.contains(':') {
            return format!("user = \"{token}\"\n");
        }
        format!("oauth2-bearer = \"{token}\"\n")
    }

    /// The name and password git shows. A site that takes tokens wants a
    /// name of its own choosing beside one, or takes any.
    #[must_use]
    pub fn pair(source: &Source, token: &str) -> String {
        match (source.site(), token.split_once(':')) {
            // The API knows the person by e-mail, git by this name.
            (Site::Bitbucket, Some((_, token))) => format!("x-bitbucket-api-token-auth:{token}"),
            (_, Some(_)) => token.to_owned(),
            (Site::Github, None) => format!("x-access-token:{token}"),
            (Site::Bitbucket, None) => format!("x-token-auth:{token}"),
            (_, None) => format!("oauth2:{token}"),
        }
    }
}

#[cfg(test)]
mod tests;
