//! A call's path in pieces, and its query.

use alloc::string::String;
use alloc::vec::Vec;

/// The path of a call.
pub struct Path;

impl Path {
    /// What is below `/cloud/api`, in pieces.
    #[must_use]
    pub fn segments(path: &str) -> Vec<&str> {
        let rest = path.trim_start_matches("/cloud/api").trim_matches('/');
        if rest.is_empty() {
            Vec::new()
        } else {
            rest.split('/').collect()
        }
    }
}

/// The query of a call.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Query<'a>(&'a str);

impl Query<'_> {
    /// The first value given for `name`.
    #[must_use]
    pub fn value(self, name: &str) -> Option<String> {
        url::form_urlencoded::parse(self.0.as_bytes())
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    }
}

#[cfg(test)]
mod tests;
