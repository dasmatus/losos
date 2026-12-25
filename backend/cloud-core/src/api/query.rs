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
#[derive(Debug, Clone, Copy)]
pub struct Query<'a>(pub &'a str);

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
mod tests {
    use super::*;

    #[test]
    fn a_path_comes_in_pieces() {
        assert_eq!(
            Path::segments("/cloud/api/files/by-id/7"),
            ["files", "by-id", "7"]
        );
        assert_eq!(Path::segments("/cloud/api/"), [] as [&str; 0]);
    }

    #[test]
    fn the_first_value_counts_and_is_decoded() {
        let query = Query("path=a%20b+c&path=x&pack");
        assert_eq!(query.value("path").as_deref(), Some("a b c"));
        assert_eq!(query.value("pack").as_deref(), Some(""));
        assert_eq!(query.value("q"), None);
    }
}
