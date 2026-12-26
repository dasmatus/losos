//! What every answer of the sign-in pages carries, and the check that a
//! form came from a page of the same name.

use super::super::redirect::Target;
use super::form_proof::FormProof;
use super::SignInPage;
use actix_web::{HttpRequest, HttpResponse, HttpResponseBuilder};
use losos_sign_in_core::page::page_rules::PageRules;

impl SignInPage {
    /// The page's policy: its own files only, its one script included.
    #[must_use]
    pub fn policy() -> &'static str {
        PageRules::policy()
    }

    pub fn guarded(mut builder: HttpResponseBuilder) -> HttpResponseBuilder {
        for header in PageRules::headers() {
            builder.insert_header(header);
        }
        builder
    }

    pub(crate) fn html(builder: HttpResponseBuilder, document: String) -> HttpResponse {
        Self::guarded(builder)
            .content_type("text/html; charset=utf-8")
            .body(document)
    }

    pub(crate) fn after(target: Option<&Target>) -> String {
        PageRules::after(target)
    }

    /// Whether no page of another name sent the request. For requests that
    /// carry the session, which a browser leaves out of another site's
    /// posts; one that says nothing about its page passes, as programs do.
    #[must_use]
    pub fn same_site(req: &HttpRequest, host: &str) -> bool {
        let header = |name: &str| req.headers().get(name).and_then(|v| v.to_str().ok());
        if let Some(site) = header("sec-fetch-site") {
            return site == "same-origin";
        }
        header("origin").is_none_or(|origin| PageRules::is_from(origin, host))
    }

    /// Whether a form was posted from a page of this same name: a site
    /// cannot sign a visitor in to an account of its choosing, or out. A
    /// browser that does not say where the form was (or says `null`, as the
    /// pages' own referrer policy has it do) must send the `proof` in it.
    #[must_use]
    pub fn own_form(req: &HttpRequest, host: &str, proof: Option<&str>) -> bool {
        let header = |name: &str| req.headers().get(name).map(|v| v.to_str().unwrap_or(""));
        if let Some(site) = header("sec-fetch-site") {
            return site == "same-origin";
        }
        match header("origin") {
            Some(origin) if origin != "null" => PageRules::is_from(origin, host),
            _ => FormProof::of(req).matches(proof),
        }
    }
}
