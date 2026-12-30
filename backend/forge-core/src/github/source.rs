//! Which repository on GitHub is brought over.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use serde::{Deserialize, Serialize};

/// `owner/name` on GitHub.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct Source {
    owner: String,
    name: String,
}

impl Source {
    /// The repository `address` names: a page of it, what a clone takes, or
    /// `owner/name`.
    #[must_use]
    pub fn parse(address: &str) -> Option<Source> {
        let address = address.trim();
        let rest = ["https://", "http://", "ssh://git@", "git@"]
            .iter()
            .find_map(|start| address.strip_prefix(start))
            .unwrap_or(address);
        let rest = ["www.github.com/", "github.com/", "github.com:"]
            .iter()
            .find_map(|host| rest.strip_prefix(host))
            .or_else(|| (rest == address).then_some(rest))?;
        let mut parts = rest.split(['/', '?', '#']);
        let source = Source {
            owner: parts.next()?.to_owned(),
            name: parts.next()?.trim_end_matches(".git").to_owned(),
        };
        source.is_whole().then_some(source)
    }

    /// Whether both parts are names GitHub gives out, so that nothing else
    /// gets into an address.
    #[must_use]
    pub fn is_whole(&self) -> bool {
        let fits = |part: &str, more: &str| {
            !part.is_empty()
                && part.len() <= 100
                && !part.starts_with('.')
                && part
                    .chars()
                    .all(|letter| letter.is_ascii_alphanumeric() || more.contains(letter))
        };
        fits(&self.owner, "-") && fits(&self.name, "-_.")
    }

    /// Where git clones it from.
    #[must_use]
    pub fn clone_url(&self) -> String {
        format!("https://github.com/{}/{}.git", self.owner, self.name)
    }

    /// Whether `token` looks like one of GitHub's: letters, digits and `_`.
    #[must_use]
    pub fn takes_token(token: &str) -> bool {
        (20..=255).contains(&token.len())
            && token
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
    }
}

#[cfg(test)]
mod tests;
