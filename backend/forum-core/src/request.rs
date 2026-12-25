//! What a request says about itself: its query, who sent it and from where.

use alloc::{
    format,
    string::{String, ToString},
};
use url::{form_urlencoded, Url};

/// The headers nginx sets on every request it sends here.
#[derive(Clone, Copy)]
pub enum Header {
    User,
    Name,
    Groups,
}

impl Header {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Header::User => "x-losos-forum-user",
            Header::Name => "x-losos-forum-name",
            Header::Groups => "x-losos-forum-groups",
        }
    }
}

/// The name a person signs in with.
pub struct SignInName;

impl SignInName {
    /// A sign-in name: what LosOS Login and the people file allow.
    #[must_use]
    pub fn is_ok(name: &str) -> bool {
        name.len() <= 64
            && name.starts_with(|first: char| first.is_ascii_lowercase())
            && name.bytes().all(|byte| {
                byte.is_ascii_lowercase()
                    || byte.is_ascii_digit()
                    || matches!(byte, b'.' | b'_' | b'-')
            })
    }
}

/// A request's query, read one key at a time.
pub struct Query;

impl Query {
    /// The first value `key` has.
    #[must_use]
    pub fn value(query: &str, key: &str) -> Option<String> {
        form_urlencoded::parse(query.as_bytes())
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.into_owned())
    }

    /// The path and query a request was made to, as its signature covers
    /// them.
    #[must_use]
    pub fn target(path: &str, query: &str) -> String {
        match query {
            "" => path.to_string(),
            _ => format!("{path}?{query}"),
        }
    }

    /// The page of a list asked for, counted from 0.
    #[must_use]
    pub fn page(query: &str) -> usize {
        Query::value(query, "page")
            .and_then(|page| page.parse::<usize>().ok())
            .unwrap_or(0)
            .min(10_000)
    }

    /// The last message the asking page has.
    #[must_use]
    pub fn after(query: &str) -> Option<i64> {
        Query::value(query, "after").and_then(|after| after.parse().ok())
    }
}

/// Where a request came from, and the address it reached the box by.
pub struct Origins;

impl Origins {
    /// Whether the browser says another site sent this form (`Sec-Fetch-Site`,
    /// or an `Origin` that is not this host). Sign-in cookies ride along on
    /// such a request, so it is refused before anything changes.
    #[must_use]
    pub fn cross_site(fetch_site: &str, origin: &str, host: &str) -> bool {
        match fetch_site {
            "" | "same-origin" | "none" => {}
            _ => return true,
        }
        if origin.is_empty() || origin == "null" {
            return origin == "null";
        }
        Url::parse(origin)
            .ok()
            .and_then(|url| {
                let name = url.host_str()?.to_string();
                Some(match url.port() {
                    Some(port) => format!("{name}:{port}"),
                    None => name,
                })
            })
            .is_none_or(|sender| !sender.eq_ignore_ascii_case(host))
    }

    /// The origin a request reached the box by, for addresses in what the
    /// box hands out when it does not federate.
    #[must_use]
    pub fn reached(proto: &str, host: &str) -> String {
        let proto = match proto {
            "https" => "https",
            _ => "http",
        };
        format!("{proto}://{host}")
    }

    /// The box's name as the admin UI prints it: the `.local` name the
    /// browser came by, never an address.
    #[must_use]
    pub fn box_name(host: &str) -> Option<&str> {
        host.split(':')
            .next()
            .and_then(|name| name.strip_suffix(".local"))
            .filter(|name| !name.is_empty())
    }
}

#[cfg(test)]
mod tests;
