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
mod tests {
    use super::*;

    #[test]
    fn a_port_is_not_part_of_the_name() {
        for (host, name) in [
            ("losos.local", "losos.local"),
            ("losos.local:8080", "losos.local"),
            ("[fd00::1]", "[fd00::1]"),
            ("[fd00::1]:80", "[fd00::1]"),
        ] {
            assert_eq!(Named::without_port(host), name);
        }
    }
}
