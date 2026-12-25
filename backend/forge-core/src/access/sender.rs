//! Which site a browser's request was sent from.

use super::Refusal;

/// What a request says about where it came from; a blank header is `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sender<'a> {
    method: &'a str,
    /// `Sec-Fetch-Site`.
    fetch_site: Option<&'a str>,
    origin: Option<&'a str>,
    /// `Host`, "" when there is none.
    host: &'a str,
}

impl<'a> Sender<'a> {
    /// A request that says nothing about where it came from.
    #[must_use]
    pub fn new(method: &'a str, host: &'a str) -> Sender<'a> {
        Sender {
            method,
            fetch_site: None,
            origin: None,
            host,
        }
    }

    #[must_use]
    pub fn with_fetch_site(mut self, fetch_site: Option<&'a str>) -> Self {
        self.fetch_site = fetch_site;
        self
    }

    #[must_use]
    pub fn with_origin(mut self, origin: Option<&'a str>) -> Self {
        self.origin = origin;
        self
    }

    /// A browser request from another site: an unsafe method that the browser
    /// says came from elsewhere (`Sec-Fetch-Site`), or, from a browser too old
    /// to say, whose `Origin` is not this host. git and scripts send neither.
    #[must_use]
    pub fn is_another_site(&self) -> bool {
        if matches!(self.method, "GET" | "HEAD" | "OPTIONS") {
            return false;
        }
        if let Some(site) = self.fetch_site {
            return !matches!(site, "same-origin" | "none");
        }
        let Some(origin) = self.origin else {
            return false;
        };
        let origin_host = origin
            .split_once("://")
            .map_or(origin, |(_, host)| host)
            .trim_end_matches('/');
        origin == "null" || !origin_host.eq_ignore_ascii_case(self.host)
    }

    /// What a page of another site is told.
    #[must_use]
    pub fn refusal() -> Refusal {
        Refusal::forbidden("A page of another site cannot act for you here.")
    }
}

#[cfg(test)]
mod tests;
