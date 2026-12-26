//! The asked-for path the way nginx reads it before it picks a location:
//! percent-escapes decoded, repeated slashes merged, `.` and `..` resolved.
//! A rule that read the raw address could be stepped round with `//cloud/`
//! or `/%63loud/`, which nginx still hands to LosOS Cloud.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A request path in nginx's normal form, always starting with `/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestPath(String);

impl RequestPath {
    /// The normal form of `raw`, a path that may carry a query.
    #[must_use]
    pub fn of(raw: &str) -> RequestPath {
        let path = raw.split(['?', '#']).next().unwrap_or_default();
        let decoded = Self::decode(path);
        let mut kept: Vec<&str> = Vec::new();
        for segment in decoded.split('/') {
            match segment {
                "" | "." => {}
                ".." => {
                    kept.pop();
                }
                name => kept.push(name),
            }
        }
        RequestPath(format!("/{}", kept.join("/")))
    }

    /// The first segment: `cloud` for `/cloud/api/x`, empty for `/`.
    #[must_use]
    pub fn first_segment(&self) -> &str {
        self.0
            .trim_start_matches('/')
            .split('/')
            .next()
            .unwrap_or_default()
    }

    /// `path` with every `%XX` turned into its byte; a broken escape stays.
    fn decode(path: &str) -> String {
        let bytes = path.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut at = 0;
        while at < bytes.len() {
            let escaped = bytes
                .get(at + 1..at + 3)
                .filter(|_| bytes[at] == b'%')
                .and_then(|hex| core::str::from_utf8(hex).ok())
                .and_then(|hex| u8::from_str_radix(hex, 16).ok());
            if let Some(byte) = escaped {
                out.push(byte);
                at += 3;
            } else {
                out.push(bytes[at]);
                at += 1;
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::RequestPath;

    #[test]
    fn reads_the_path_as_nginx_routes_it() {
        for (raw, normal) in [
            ("/cloud/api/x", "/cloud/api/x"),
            ("//cloud/api/", "/cloud/api"),
            ("/./cloud/", "/cloud"),
            ("/settings/../repos/api", "/repos/api"),
            ("/%63loud/api", "/cloud/api"),
            ("/x%2F..%2Frepos/", "/repos"),
            ("/../../cloud", "/cloud"),
            ("/repos?x=/../y", "/repos"),
            ("/%zz/%4", "/%zz/%4"),
            ("", "/"),
        ] {
            assert_eq!(RequestPath::of(raw), RequestPath(normal.into()), "{raw}");
        }
    }

    #[test]
    fn names_the_first_segment() {
        assert_eq!(RequestPath::of("//wiki//a/b").first_segment(), "wiki");
        assert_eq!(RequestPath::of("/?x").first_segment(), "");
        assert_eq!(RequestPath::of("/kb").first_segment(), "kb");
    }
}
