//! Which paths a call may name, judged as the router sees them.

use alloc::{format, string::String, vec::Vec};

/// The path of a call as a token sent it, query and all.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct CallPath<'a>(&'a str);

impl CallPath<'_> {
    /// Whether a token may reach it: under one of `allowed` (`/api/` on a
    /// box), with no `..`, no fragment and no whitespace, and not under one
    /// of `forbidden` (`/api/access`, the token routes themselves). The route
    /// is judged as the router sees it, percent-decoded once.
    #[must_use]
    pub fn allowed(&self, allowed: &[&str], forbidden: &[&str]) -> bool {
        let path = self.0;
        if path.contains('#') || path.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return false;
        }
        let Some(route) = self.route() else {
            return false;
        };
        if [path, route.as_str()]
            .iter()
            .any(|text| text.contains("..") || text.contains('\\'))
            || route.contains("//")
        {
            return false;
        }
        let under = |prefix: &str| {
            let root = prefix.trim_end_matches('/');
            route == root
                || route.starts_with(&format!("{root}/"))
                || route.starts_with(&format!("{root}?"))
        };
        allowed.iter().any(|prefix| under(prefix)) && !forbidden.iter().any(|prefix| under(prefix))
    }

    /// The route with each `%XX` decoded once, as actix decodes it before
    /// routing. `None` for a broken escape, for text that is not UTF-8, and
    /// for a `%` left after decoding, which a second decoder would act on.
    fn route(&self) -> Option<String> {
        let raw = self.0.split('?').next().unwrap_or(self.0);
        let (bytes, mut out) = (raw.as_bytes(), Vec::with_capacity(raw.len()));
        let mut at = 0;
        while let Some(&byte) = bytes.get(at) {
            if byte == b'%' {
                let hex = core::str::from_utf8(bytes.get(at + 1..at + 3)?).ok()?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                at += 3;
            } else {
                out.push(byte);
                at += 1;
            }
        }
        String::from_utf8(out).ok().filter(|s| !s.contains('%'))
    }
}

#[cfg(test)]
mod tests;
