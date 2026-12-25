//! Who a request comes from: a person, a program or the spare key.

use crate::http::principal::Principal;
use crate::http::Api;
use actix_web::HttpRequest;

/// Who a request comes from: a person, a program or the spare key.
pub(in crate::http) struct Identity;

impl Identity {
    /// Compare two secrets without an early exit on the first differing byte.
    ///
    /// The length check does short-circuit, which leaks only the length of what was
    /// presented: the token's own length is fixed and public.
    fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
        left.len() == right.len()
            && left
                .iter()
                .zip(right)
                .fold(0u8, |acc, (x, y)| acc | (x ^ y))
                == 0
    }

    /// The credentials out of an `Authorization: Bearer <token>` header.
    ///
    /// RFC 7235 makes the scheme case-insensitive, so `bearer` is as valid as
    /// `Bearer`; the old exact match on `"Bearer {token}"` rejected it.
    pub(in crate::http) fn bearer_credentials(header: &str) -> Option<&str> {
        let (scheme, credentials) = header.split_once(' ')?;
        scheme
            .eq_ignore_ascii_case("bearer")
            .then(|| credentials.trim_start_matches(' '))
    }

    /// Who made the request, if anyone this daemon knows.
    // The admin token is the spare key, unless it comes with `X-Losos-As`:
    // that is this daemon replaying a terminal call for the person whose token
    // it was ([`crate::access::forward`]), and only a holder of the admin token
    // can say it. Without the token, `Remote-User` names the person nginx had
    // LosOS Login sign in. That header is trusted because only root and nginx can
    // connect to this port (the owner rule in `modules/daemon.nix`) and nginx
    // sets it on every location that proxies here, empty when nobody signed in.
    pub(in crate::http) fn identify(api: &Api, req: &HttpRequest) -> Option<Principal> {
        let header = |name: &str| {
            req.headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|v| !v.is_empty())
        };
        let lookup = |name: &str| match api.people.get(name) {
            Ok(found) => found.map(Principal::Person),
            Err(e) => {
                tracing::error!(error = ?e, "the people file could not be read");
                None
            }
        };
        // nginx's `losos-manage.invalid` server, which takes only loopback, where
        // the box's tunnel to its edge lands (modules/proxy.nix), sets
        // this on every request and every other location clears it. Such a
        // request is the edge or nobody: no spare key, no person.
        let from_loopback = req.peer_addr().is_some_and(|a| a.ip().is_loopback());
        if header("x-losos-via-edge").is_some() {
            return (from_loopback
                && Self::edge_token_ok(header("x-losos-edge"))
                && api.backend.edge_manager_active())
            .then_some(Principal::Edge);
        }
        if Self::authorized(api, req) {
            return match header("x-losos-as") {
                Some(name) => lookup(name),
                None => Some(Principal::Spare),
            };
        }
        if let Some(token) = header("authorization").and_then(Self::bearer_credentials) {
            // A joined computer's own token, which only this box made and
            // only lososd checks.
            if crate::directory::is_directory_token(token) {
                return api
                    .directory
                    .check(token, losos_access::now_secs())
                    .map(Principal::Directory);
            }
            // nginx passes a Bearer header on without asking LosOS Login; a token
            // of LosOS Login's is checked with LosOS Login, at the address the
            // request came to, which is where it was issued.
            if !(from_loopback
                && api.people.headers()
                && crate::companion::Introspection::is_login_token(token))
            {
                return None;
            }
            let host = header("x-forwarded-host").or_else(|| header("host"))?;
            let grant = api.companion.check(token, host)?;
            return match (lookup(grant.person())?, grant.client()) {
                (Principal::Person(p), crate::companion::Client::Companion) => {
                    Some(Principal::Companion(crate::agents::GrantFile::agent(p)))
                }
                (Principal::Person(p), crate::companion::Client::Backups) => {
                    Some(Principal::Backups(p))
                }
                // The terminal's token is the person, so their role and sections
                // apply as they do for a session cookie.
                (Principal::Person(p), crate::companion::Client::Tui) => Some(Principal::Person(p)),
                _ => None,
            };
        }
        match header("remote-user") {
            Some(name) if from_loopback && api.people.headers() => lookup(name),
            _ => None,
        }
    }

    /// Whether `presented` is this box's proxy token (`$LOSOS_PROXY_TOKEN_FILE`),
    /// the secret the box enrolled with its edge by: only the box and that edge
    /// hold it. Read per call, like the market relay does.
    fn edge_token_ok(presented: Option<&str>) -> bool {
        let Some(presented) = presented else {
            return false;
        };
        let Some(file) = std::env::var("LOSOS_PROXY_TOKEN_FILE")
            .ok()
            .filter(|v| !v.is_empty())
        else {
            return false;
        };
        let Ok(token) = std::fs::read_to_string(file) else {
            return false;
        };
        let token = token.trim();
        !token.is_empty() && Self::constant_time_eq(presented.as_bytes(), token.as_bytes())
    }

    /// Whether the request carries the admin token.
    pub(in crate::http) fn authorized(api: &Api, req: &HttpRequest) -> bool {
        req.headers()
            .get(actix_web::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(Self::bearer_credentials)
            .is_some_and(|presented| {
                Self::constant_time_eq(presented.as_bytes(), api.token.as_bytes())
            })
    }

    /// The address to attribute a request to.
    ///
    /// The listener is loopback-only, so the peer is always Nginx and the real
    /// client is whatever Nginx put in `X-Real-IP` (it overwrites any value the
    /// client sent). Anything else: the VM tests, curl on the box: is the peer.
    pub(in crate::http) fn remote_addr(req: &HttpRequest) -> String {
        let peer = req.peer_addr().map(|a| a.ip());
        if peer.is_some_and(|ip| ip.is_loopback()) {
            if let Some(ip) = req
                .headers()
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<std::net::IpAddr>().ok())
            {
                return ip.to_string();
            }
        }
        peer.map_or_else(|| "unknown".to_string(), |ip| ip.to_string())
    }
}
