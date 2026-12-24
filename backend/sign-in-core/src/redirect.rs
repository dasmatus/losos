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
mod tests {
    use super::Target;

    fn ok(wanted: &str) -> bool {
        Target::check(wanted, "box.local").is_some()
    }

    #[test]
    fn keeps_paths_and_the_same_name() {
        assert!(ok("/"));
        assert!(ok("/cloud/apps?x=1"));
        assert!(ok("https://box.local/repos/"));
        assert!(ok("https://BOX.local"));
    }

    #[test]
    fn drops_everything_that_leaves_the_box() {
        assert!(!ok(""));
        assert!(!ok("//evil.example/"));
        assert!(!ok("/\\evil.example"));
        assert!(!ok("https://evil.example/"));
        assert!(!ok("https://box.local.evil.example/"));
        assert!(!ok("https://box.local@evil.example/"));
        assert!(!ok("http://box.local/"));
        assert!(!ok("javascript:alert(1)"));
        assert!(!ok("/x\r\nSet-Cookie: a=b"));
        assert!(Target::check("/", "").is_none());
    }
}
