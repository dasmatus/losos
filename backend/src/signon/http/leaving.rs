//! Signing out: `logout` with Authelia's request and answer shapes, and
//! the `/auth/logout?rd=` page every app's Sign out button opens. Only a
//! page of this box signs a person out; any other link is asked about.

use super::super::cookie::Cookie;
use super::super::page::form_proof::FormProof;
use super::super::page::leave_markup::LeavePage;
use super::super::page::SignInPage;
use super::super::redirect::Target;
use super::super::service::Service;
use super::{Asked, Envelope};
use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;

/// `POST logout`'s body.
#[derive(Debug, Default, Deserialize)]
pub(super) struct Leaving {
    #[serde(default, rename = "targetURL")]
    target_url: Option<String>,
}

/// The page's query, and its form.
#[derive(Debug, Default, Deserialize)]
pub(super) struct Wanted {
    #[serde(default)]
    rd: Option<String>,
    #[serde(default)]
    proof: Option<String>,
}

/// The handlers.
pub(super) struct Api;

impl Api {
    /// End the session; say whether the target is safe to follow.
    pub(super) async fn logout(
        req: HttpRequest,
        body: Option<web::Json<Leaving>>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        if !SignInPage::same_site(&req, asked.host()) {
            return Envelope::Ko.answer(HttpResponse::Forbidden(), None);
        }
        let leaving = body.map_or_default(web::Json::into_inner);
        let safe = leaving
            .target_url
            .as_deref()
            .and_then(|t| Target::check(t, asked.host()))
            .is_some();
        let mut reply = HttpResponse::Ok();
        // Another site's post comes without the session, and must not take
        // the cookie away either.
        if asked.token().is_some() {
            Self::end(&asked, service).await;
            reply.insert_header(("Set-Cookie", Cookie::Session.clear()));
        }
        Envelope::Ok.answer(reply, Some(json!({ "safeTargetURL": safe })))
    }

    /// Whether the browser says that a page of this box sent the person
    /// here, rather than another site, or a picture's address.
    fn sent_from_here(req: &HttpRequest) -> bool {
        let says = |name: &str, wanted: &str| {
            req.headers()
                .get(name)
                .is_some_and(|value| value.as_bytes() == wanted.as_bytes())
        };
        says("sec-fetch-site", "same-origin") && says("sec-fetch-mode", "navigate")
    }

    /// `GET /auth/logout`: sign out if a page of this box asked, and ask
    /// the person if anything else did.
    pub(super) async fn logout_page(
        req: HttpRequest,
        query: web::Query<Wanted>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let target = Self::target(query.rd.as_deref(), &asked);
        if asked.token().is_some() && !Self::sent_from_here(&req) {
            return Self::ask(&req, HttpResponse::Ok(), &asked, target.as_ref());
        }
        Self::end(&asked, service).await;
        Self::gone(&asked, target.as_ref())
    }

    /// `POST /auth/logout`: the person said yes on that page.
    pub(super) async fn leave(
        req: HttpRequest,
        form: web::Form<Wanted>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let target = Self::target(form.rd.as_deref(), &asked);
        if !SignInPage::own_form(&req, asked.host(), form.proof.as_deref()) {
            return Self::ask(&req, HttpResponse::Forbidden(), &asked, target.as_ref());
        }
        Self::end(&asked, service).await;
        Self::gone(&asked, target.as_ref())
    }

    fn target(wanted: Option<&str>, asked: &Asked) -> Option<Target> {
        wanted.and_then(|wanted| Target::check(wanted, asked.host()))
    }

    fn ask(
        req: &HttpRequest,
        builder: actix_web::HttpResponseBuilder,
        asked: &Asked,
        target: Option<&Target>,
    ) -> HttpResponse {
        let proof = FormProof::of(req);
        let page = LeavePage::build()
            .host(asked.host().clone())
            .target(target.map(|t| t.as_str().to_owned()))
            .proof(proof.field())
            .done();
        proof.keep(SignInPage::html(builder, page.render()))
    }

    fn gone(asked: &Asked, target: Option<&Target>) -> HttpResponse {
        let mut reply = SignInPage::guarded(HttpResponse::Found());
        if asked.token().is_some() {
            reply.insert_header(("Set-Cookie", Cookie::Session.clear()));
        }
        reply
            .insert_header(("Location", SignInPage::after(target)))
            .finish()
    }

    async fn end(asked: &Asked, service: web::Data<Service>) {
        if let Some(token) = asked.token().clone() {
            let address = asked.address().clone();
            let _ = web::block(move || service.sign_out(&token, &address, Asked::now())).await;
        }
    }
}
