//! Whether a claim comes from the box's own page.

/// Whether a claim comes from the box's own page.
#[derive(Debug, Clone, Copy)]
pub struct ClaimOrigin;

impl ClaimOrigin {
    /// Why a claim request must be refused before it is even parsed, if it must.
    // The claim route is the one state-changing route with no token, so the
    // LAN-only guard in nginx is all that stands in front of it, and that guard
    // cannot tell a person on the LAN from a web page *running in the browser of*
    // a person on the LAN. Three checks close the two ways a page can do this:
    //
    //   * **Content-Type must be `application/json`.** Without it a page can POST
    //     the JSON body as `text/plain`, a "simple" request the browser sends
    //     without a CORS preflight, and set the owner password on a box it has
    //     never seen. Requiring the JSON type forces a preflight, and lososd
    //     answers no CORS, so the browser never sends the real request.
    //   * **Host must be this box**: its hostname, `<hostname>.local`, or an IP
    //     literal. Under DNS rebinding the page's own domain resolves to the box,
    //     the request is same-origin to the browser, and it could read the reply,
    //     which carries the admin token. The Host header still names the
    //     attacker's domain, and that is what this refuses.
    //   * **Origin, when present, must match Host.** Belt and braces for the two
    //     above: a browser always sends it on a cross-origin POST.
    //
    // Requests with no Origin (curl, the VM tests) pass the third check; they
    // cannot come from a page.
    #[must_use]
    pub fn claim_fault(
        content_type: Option<&str>,
        host: Option<&str>,
        origin: Option<&str>,
        hostname: &str,
    ) -> Option<&'static str> {
        let is_json = content_type
            .and_then(|ct| ct.split(';').next())
            .is_some_and(|essence| essence.trim().eq_ignore_ascii_case("application/json"));
        if !is_json {
            return Some("claim requests must be sent as application/json");
        }
        let Some(host) = host.map(Self::host_part).filter(|h| !h.is_empty()) else {
            return Some("claim requests must name this box in Host");
        };
        let own_name = !hostname.is_empty()
            && (host.eq_ignore_ascii_case(hostname)
                || host
                    .strip_suffix(".local")
                    .is_some_and(|h| h.eq_ignore_ascii_case(hostname)));
        // `localhost` is how a browser reaches this box through a port forward
        // (a VM's `localhost:8080`), where the box's own LAN address is not
        // reachable from this machine. It resolves to loopback by construction, so
        // it cannot be an attacker's domain under DNS rebinding, and the Origin
        // check below still has to agree with it.
        let is_loopback_name = host.eq_ignore_ascii_case("localhost");
        if !own_name && !is_loopback_name && host.parse::<core::net::IpAddr>().is_err() {
            return Some("claim requests must name this box in Host");
        }
        if let Some(origin) = origin {
            let authority = origin
                .strip_prefix("https://")
                .or_else(|| origin.strip_prefix("http://"));
            let same = authority.is_some_and(|a| Self::host_part(a).eq_ignore_ascii_case(host));
            if !same {
                return Some("claim requests must come from this box's own page");
            }
        }
        None
    }

    /// The host of a `Host` header or an origin's authority: no port, no
    /// brackets around an IPv6 literal, no trailing dot.
    fn host_part(authority: &str) -> &str {
        let a = authority.trim();
        if let Some(rest) = a.strip_prefix('[') {
            return rest.split(']').next().unwrap_or("");
        }
        let a = match a.rsplit_once(':') {
            Some((h, port)) if port.bytes().all(|b| b.is_ascii_digit()) => h,
            _ => a,
        };
        a.strip_suffix('.').unwrap_or(a)
    }
}
