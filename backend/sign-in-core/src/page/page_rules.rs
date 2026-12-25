//! What every answer of the sign-in pages carries, where a page sends the
//! browser next, and whether an address belongs to a page of this box.

use crate::redirect::Target;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

/// The rules of the sign-in pages.
#[derive(Debug, Clone, Copy)]
pub struct PageRules;

impl PageRules {
    /// The page's policy: its own files only, its one script included.
    #[must_use]
    pub fn policy() -> &'static str {
        "default-src 'none'; script-src 'self'; connect-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'"
    }

    /// The headers of every answer.
    #[must_use]
    pub fn headers() -> [(&'static str, &'static str); 4] {
        [
            ("Content-Security-Policy", Self::policy()),
            ("X-Frame-Options", "DENY"),
            ("Referrer-Policy", "no-referrer"),
            ("Cache-Control", "no-store"),
        ]
    }

    /// Where a person goes once signed in.
    #[must_use]
    pub fn after(target: Option<&Target>) -> String {
        target.map_or_else(|| "/".to_owned(), |wanted| wanted.as_str().to_owned())
    }

    /// The sign-in page's address, which shows the second step, keeping
    /// where the person was going.
    #[must_use]
    pub fn second_address(target: Option<&Target>) -> String {
        target.map_or_else(
            || "/auth/".to_owned(),
            |target| {
                let wanted = percent_encoding::utf8_percent_encode(
                    target.as_str(),
                    percent_encoding::NON_ALPHANUMERIC,
                );
                format!("/auth/?rd={wanted}")
            },
        )
    }

    /// Whether the `Origin` header `origin` names `host`.
    #[must_use]
    pub fn is_from(origin: &str, host: &str) -> bool {
        Self::split_url(origin).is_some_and(|(from, _)| from.eq_ignore_ascii_case(host))
    }

    /// The host and the path of `https://host/path?query`.
    #[must_use]
    pub fn split_url(url: &str) -> Option<(String, String)> {
        let rest = url
            .strip_prefix("https://")
            .or_else(|| url.strip_prefix("http://"))?;
        let cut = rest.find(['/', '?']).unwrap_or(rest.len());
        let (host, tail) = rest.split_at(cut);
        let path = if tail.starts_with('/') {
            tail.to_owned()
        } else {
            format!("/{tail}")
        };
        (!host.is_empty()).then(|| (host.to_owned(), path))
    }
}

#[cfg(test)]
mod tests;
