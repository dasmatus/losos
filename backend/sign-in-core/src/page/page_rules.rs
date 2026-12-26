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
mod tests {
    use super::PageRules;
    use crate::redirect::Target;

    #[test]
    fn splits_the_original_address() {
        let split = |url: &str| PageRules::split_url(url);
        assert_eq!(
            split("https://box.local/cloud/?a=1"),
            Some(("box.local".into(), "/cloud/?a=1".into()))
        );
        assert_eq!(
            split("https://box.local"),
            Some(("box.local".into(), "/".into()))
        );
        assert_eq!(
            split("https://box.local?x"),
            Some(("box.local".into(), "/?x".into()))
        );
        assert_eq!(split("https:///x"), None);
        assert_eq!(split("box.local/x"), None);
    }

    #[test]
    fn only_the_same_name_is_from_here() {
        assert!(PageRules::is_from("https://BOX.local", "box.local"));
        assert!(!PageRules::is_from("https://evil.example", "box.local"));
        assert!(!PageRules::is_from("null", "box.local"));
    }

    #[test]
    fn the_second_step_keeps_where_the_person_was_going() {
        let target = Target::check("/cloud/?a=1&b", "box.local");
        assert_eq!(
            PageRules::second_address(target.as_ref()),
            "/auth/?rd=%2Fcloud%2F%3Fa%3D1%26b"
        );
        assert_eq!(PageRules::second_address(None), "/auth/");
        assert_eq!(PageRules::after(target.as_ref()), "/cloud/?a=1&b");
        assert_eq!(PageRules::after(None), "/");
    }
}
