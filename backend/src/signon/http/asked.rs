//! What a request to `losos-login` says about itself. Only nginx can open
//! the socket, so the headers nginx sets are believed: the client's
//! address in `X-Forwarded-For` and the asked-for address in
//! `X-Original-URL` (`modules/identity.nix`, `askAboutRequest`).

use super::super::cookie::Cookie;
use super::super::token::Token;
use actix_web::HttpRequest;
use losos_sign_in_core::page::page_rules::PageRules;

/// The parts of a request the service needs.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(host, address))]
pub struct Asked {
    host: String,
    address: String,
    path: String,
    token: Option<Token>,
    /// The cookie of a browser that may be known.
    browser: Option<Token>,
}

impl Asked {
    /// Read `req`.
    #[must_use]
    pub fn of(req: &HttpRequest) -> Asked {
        let header = |name: &str| {
            req.headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_owned()
        };
        let original = header("x-original-url");
        let (host, path) =
            Self::split_url(&original).unwrap_or_else(|| (header("host"), req.path().to_owned()));
        let forwarded = header("x-forwarded-for");
        let address = forwarded
            .split(',')
            .next()
            .unwrap_or_default()
            .trim()
            .to_owned();
        let token = Cookie::Session.read(&header("cookie"));
        Asked {
            host,
            address,
            path,
            token,
            browser: Cookie::Browser.read(&header("cookie")),
        }
    }

    /// The host and the path of `https://host/path?query`.
    #[must_use]
    pub fn split_url(url: &str) -> Option<(String, String)> {
        PageRules::split_url(url)
    }

    /// The current time in seconds since the epoch.
    #[must_use]
    pub fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
}
