//! The address the browser used, with its port.

use crate::web;
use alloc::string::String;
use losos_plugin::Request;

pub(crate) struct Named;

impl Named {
    /// The `Host` nginx handed on in a header of the page's own, port and
    /// all. A client can send that header too, so it counts only when it
    /// names the host nginx says the request came to: the claim is held to
    /// this address, against a page on somebody else's name.
    pub(crate) fn host(req: &Request) -> String {
        let seen = web::forwarded(req).host;
        match req.header("x-losos-basic-host") {
            Some(named) if Self::without_port(named).eq_ignore_ascii_case(&seen) => named.into(),
            _ => seen,
        }
    }

    fn without_port(host: &str) -> &str {
        match host.rsplit_once(':') {
            Some((name, port)) if port.bytes().all(|byte| byte.is_ascii_digit()) => name,
            _ => host,
        }
    }
}

#[cfg(test)]
mod tests;
