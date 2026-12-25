//! The address of a service on the box's own loopback.

use alloc::format;
use alloc::string::{String, ToString};

/// A loopback service's URL split into the socket address and the request
/// path. Only `http://host:port/path` is accepted: an `https://` here would
/// be a configuration error worth failing loudly on.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct LoginEndpoint {
    addr: String,
    path: String,
}

impl LoginEndpoint {
    /// Split `url`.
    ///
    /// # Errors
    /// When it is not an address a loopback service answers on.
    pub fn parse(url: &str) -> Result<LoginEndpoint, String> {
        let Some(rest) = url.strip_prefix("http://") else {
            return Err(format!(
                "a loopback URL must start with http:// (got {url:?})"
            ));
        };
        let (authority, path) = match rest.find('/') {
            Some(slash) => rest.split_at(slash),
            None => (rest, "/"),
        };
        if !authority.contains(':') {
            return Err(format!("a loopback URL must name host:port (got {url:?})"));
        }
        Ok(LoginEndpoint {
            addr: authority.to_string(),
            path: path.to_string(),
        })
    }
}
