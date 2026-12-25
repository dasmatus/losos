//! What the mesh's HTTP side reads from a request: where it came from and
//! who is asking.

use alloc::string::{String, ToString};

/// The one who calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caller;

impl Caller {
    /// A page on another site asking with the person's session: a request
    /// with an `Origin` that is not this host.
    #[must_use]
    pub fn is_foreign(origin: Option<&str>, host: &str) -> bool {
        let Some(origin) = origin else {
            return false;
        };
        let origin_host = origin.split_once("://").map_or(origin, |(_, host)| host);
        origin == "null" || !origin_host.trim_end_matches('/').eq_ignore_ascii_case(host)
    }

    /// The name people see: the one given, or the login without one.
    #[must_use]
    pub fn display_name(name: &str, login: &str) -> String {
        let name = name.trim();
        if name.is_empty() {
            login.to_string()
        } else {
            name.chars().take(120).collect()
        }
    }

    /// A file's name for a quoted `filename=`: any other character is `_`.
    #[must_use]
    pub fn download_name(name: &str) -> String {
        name.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || " ._-()".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .collect()
    }
}
