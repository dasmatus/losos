//! What every answer of the sign-in pages carries, and the check that a
//! form came from a page of the same name.

use super::super::http::Asked;
use super::super::redirect::Target;
use super::SignInPage;
use actix_web::{HttpRequest, HttpResponse, HttpResponseBuilder};

impl SignInPage {
    /// The page's policy: its own files only, its one script included.
    #[must_use]
    pub fn policy() -> &'static str {
        "default-src 'none'; script-src 'self'; connect-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'"
    }

    pub fn guarded(mut builder: HttpResponseBuilder) -> HttpResponseBuilder {
        builder
            .insert_header(("Content-Security-Policy", Self::policy()))
            .insert_header(("X-Frame-Options", "DENY"))
            .insert_header(("Referrer-Policy", "no-referrer"))
            .insert_header(("Cache-Control", "no-store"));
        builder
    }

    pub(super) fn html(builder: HttpResponseBuilder, document: String) -> HttpResponse {
        Self::guarded(builder)
            .content_type("text/html; charset=utf-8")
            .body(document)
    }

    pub(super) fn after(target: Option<&Target>) -> String {
        target.map_or_else(|| "/".to_owned(), |t| t.as_str().to_owned())
    }

    /// Whether the form was posted from a page of this same name: a site
    /// cannot sign a visitor in to an account of its choosing.
    #[must_use]
    pub fn same_site(req: &HttpRequest, host: &str) -> bool {
        let header = |name: &str| req.headers().get(name).and_then(|v| v.to_str().ok());
        if let Some(site) = header("sec-fetch-site") {
            return site == "same-origin";
        }
        header("origin").is_none_or(|origin| {
            Asked::split_url(origin).is_some_and(|(h, _)| h.eq_ignore_ascii_case(host))
        })
    }
}
