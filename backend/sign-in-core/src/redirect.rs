//! Where a person goes after signing in or out: only back to this box.
//!
//! A target is a path (`/cloud/`) or an `https://` address on the name the
//! request came to. Another host, a scheme-relative `//host`, a backslash or
//! a control character is dropped, so no link here sends someone away.

use alloc::borrow::ToOwned;
use alloc::string::String;

/// A checked place to send the browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target(String);

impl Target {
    /// `wanted` if it stays on `host` (the request's `Host`), else nothing.
    #[must_use]
    pub fn check(wanted: &str, host: &str) -> Option<Target> {
        if wanted.is_empty()
            || host.is_empty()
            || wanted
                .chars()
                .any(|letter| letter.is_control() || letter == '\\')
        {
            return None;
        }
        if wanted.starts_with('/') {
            return (!wanted.starts_with("//")).then(|| Target(wanted.to_owned()));
        }
        let rest = wanted.strip_prefix("https://")?;
        let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let same = authority.eq_ignore_ascii_case(host) && !authority.contains('@');
        same.then(|| Target(wanted.to_owned()))
    }

    /// The address, for a `Location` header or a JSON answer.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests;
