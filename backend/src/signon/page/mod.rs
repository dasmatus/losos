//! LosOS Login's own sign-in page at `/auth/`, where nginx sends a person
//! who is not signed in (`?rd=` says where they were going). A plain form
//! posted back to `/auth/`, so it needs no script; [`markup`] draws it.
//! A person with a second factor is shown [`second_markup`] next.

pub mod assets;
pub mod form_proof;
pub mod guard;
pub mod second;

pub use losos_sign_in_core::page::{leave_markup, markup, second_markup};

use super::cookie::Cookie;
use super::http::Asked;
use super::lifetime::Lifetime;
use super::password_sign_in::Origin;
use super::redirect::Target;
use super::rules::Decision;
use super::service::Service;
use actix_web::{web, HttpRequest, HttpResponse};
use form_proof::FormProof;
use markup::{Notice, Page};
use serde::Deserialize;
use std::path::PathBuf;

/// Files the page shows that this build does not carry: the box's
/// palette (`/auth/tokens.css`), the salmon (`/auth/salmon.png`), and the
/// admin pages' pixel field (`/auth/field.js`) with its still frame
/// (`/auth/pixels.svg`).
#[derive(Debug, Clone, Default)]
pub struct Assets {
    pub tokens: Option<PathBuf>,
    pub logo: Option<PathBuf>,
    pub field: Option<PathBuf>,
    pub still: Option<PathBuf>,
}

/// The page's query.
#[derive(Debug, Default, Deserialize)]
pub struct Wanted {
    #[serde(default)]
    rd: Option<String>,
}

/// The form.
#[derive(Debug, Deserialize)]
pub struct Form {
    username: String,
    password: String,
    #[serde(default)]
    remember: Option<String>,
    #[serde(default)]
    proof: Option<String>,
    #[serde(default)]
    rd: Option<String>,
}

/// The page's handlers.
pub struct SignInPage;

impl SignInPage {
    /// Register `/auth/`, its files, the second step's form, and `/auth`
    /// without the slash.
    pub fn register(cfg: &mut web::ServiceConfig, assets: Assets) {
        cfg.app_data(web::Data::new(assets))
            .route("/auth", web::get().to(Self::show))
            .route("/auth/", web::get().to(Self::show))
            .route("/auth/", web::post().to(Self::submit))
            .route("/auth/login.css", web::get().to(Self::style))
            .route("/auth/tokens.css", web::get().to(Self::palette))
            .route("/auth/salmon.png", web::get().to(Self::logo))
            .route("/auth/passkey.js", web::get().to(Self::script))
            .route("/auth/field.js", web::get().to(Self::field))
            .route("/auth/pixels.svg", web::get().to(Self::still))
            .route("/auth/second", web::post().to(Self::submit_second));
    }

    /// The form, the second step, or straight on for someone signed in.
    pub async fn show(
        req: HttpRequest,
        query: web::Query<Wanted>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let target = query
            .rd
            .as_deref()
            .and_then(|t| Target::check(t, &asked.host));
        let token = asked.token.clone();
        let found = web::block(move || {
            let now = Asked::now();
            let verdict = service.check(token.as_ref(), "/", now);
            let waiting = token.and_then(|t| service.waiting(&t, now));
            (verdict, waiting)
        })
        .await
        .ok();
        let (verdict, waiting) = found.unzip();
        if verdict.is_some_and(|v| v.decision == Decision::Allow) {
            return Self::guarded(HttpResponse::SeeOther())
                .insert_header(("Location", Self::after(target.as_ref())))
                .finish();
        }
        let target = target.map(|t| t.as_str().to_owned());
        if let Some(waiting) = waiting.flatten() {
            return Self::second_step(HttpResponse::Ok(), &asked.host, target, &waiting, None);
        }
        let proof = FormProof::of(&req);
        let page = Page {
            host: asked.host,
            target,
            proof: proof.field(),
            ..Page::default()
        };
        proof.keep(Self::html(HttpResponse::Ok(), page.render()))
    }

    /// Check the form and sign in, or show it again with one notice.
    pub async fn submit(
        req: HttpRequest,
        form: web::Form<Form>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let Form {
            username,
            password,
            remember,
            proof: shown,
            rd,
        } = form.into_inner();
        let target = rd.as_deref().and_then(|t| Target::check(t, &asked.host));
        let proof = FormProof::of(&req);
        let mut page = Page {
            host: asked.host.clone(),
            target: target.as_ref().map(|t| t.as_str().to_owned()),
            name: username.clone(),
            notice: Some(Notice::Foreign),
            proof: proof.field(),
        };
        if !Self::own_form(&req, &asked.host, shown.as_deref()) {
            return proof.keep(Self::html(HttpResponse::Forbidden(), page.render()));
        }
        let remember = remember.is_some();
        let (address, browser) = (asked.address.clone(), asked.browser.clone());
        let outcome = web::block(move || {
            let now = Asked::now();
            let origin = Origin {
                address: &address,
                browser: browser.as_ref(),
            };
            let token = service.sign_in(&username, &password, origin, remember, now)?;
            let browser = service.greet_browser(browser, &username, now);
            let waiting = service.waiting(&token, now).is_some();
            Ok::<_, super::service::Refusal>((token, browser, waiting))
        })
        .await;
        let Ok(Ok((token, browser, waiting))) = outcome else {
            page.notice = Some(Notice::Refused);
            return proof.keep(Self::html(HttpResponse::Unauthorized(), page.render()));
        };
        let lasting = remember.then(|| Lifetime::Remember.seconds());
        let next = if waiting {
            Self::second_address(target.as_ref())
        } else {
            Self::after(target.as_ref())
        };
        let mut reply = Self::guarded(HttpResponse::SeeOther());
        reply
            .insert_header(("Set-Cookie", Cookie::Session.set(&token, lasting)))
            .insert_header(("Location", next));
        if let Some(browser) = browser {
            reply.append_header(("Set-Cookie", Cookie::Browser.keep(&browser)));
        }
        reply.finish()
    }
}
