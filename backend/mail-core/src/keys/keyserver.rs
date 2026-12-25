//! Asking the internet for a key.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::{Percent, PublicName};

/// How the box fetches a key from the internet: `curl`, or a fake in tests.
pub trait Fetch: Send + Sync {
    /// The body of `url` when it answered 200, no larger than a key may be
    /// ([`crate::Limit::Key`]).
    fn get(&self, url: &str) -> Option<Vec<u8>>;
}

/// The keyserver asked last, keys.openpgp.org unless `losos.mail.keyserver`
/// says otherwise.
#[derive(Debug, Clone, PartialEq)]
pub struct Keyserver(String);

impl Keyserver {
    /// The server at `url`, when it is an `https` one.
    #[must_use]
    pub fn at(url: &str) -> Option<Keyserver> {
        url.starts_with("https://")
            .then(|| Keyserver(url.to_string()))
    }

    /// Where it answers `email`'s key; `None` when the address is not one
    /// to ask over the internet about.
    #[must_use]
    pub fn by_email(&self, email: &str) -> Option<String> {
        let (_, domain) = email.rsplit_once('@')?;
        PublicName::is(domain)
            .then(|| format!("{}/vks/v1/by-email/{}", self.0, Percent::encode(email)))
    }
}
