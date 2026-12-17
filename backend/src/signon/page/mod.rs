//! LosOS Login's own sign-in page at `/auth/`, where nginx sends a person
//! who is not signed in (`?rd=` says where they were going). A plain form
//! posted back to `/auth/`, so it needs no script; [`markup`] draws it.

pub mod markup;

use super::cookie::Cookie;
use super::http::Asked;
use super::lifetime::Lifetime;
use super::redirect::Target;
use super::rules::Decision;
use super::service::Service;
use actix_web::{web, HttpRequest, HttpResponse, HttpResponseBuilder};
use markup::{Notice, Page};
use serde::Deserialize;
use std::path::PathBuf;

/// Files the page shows that this build does not carry: the box's
/// palette (`/auth/tokens.css`) and the salmon (`/auth/salmon.png`).
#[derive(Debug, Clone, Default)]
pub struct Assets {
    pub tokens: Option<PathBuf>,
    pub logo: Option<PathBuf>,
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
    rd: Option<String>,
}

/// The page's handlers.
pub struct SignInPage;

impl SignInPage {
    /// Register `/auth/`, its stylesheets, and `/auth` without the slash.
    pub fn register(cfg: &mut web::ServiceConfig, assets: Assets) {
        cfg.app_data(web::Data::new(assets))
            .route("/auth", web::get().to(Self::show))
            .route("/auth/", web::get().to(Self::show))
            .route("/auth/", web::post().to(Self::submit))
            .route("/auth/login.css", web::get().to(Self::style))
            .route("/auth/tokens.css", web::get().to(Self::palette))
            .route("/auth/salmon.png", web::get().to(Self::logo));
    }

    /// `builder` with the page's headers: a strict CSP, no framing, no cache.
    pub fn guarded(mut builder: HttpResponseBuilder) -> HttpResponseBuilder {
        builder
            .insert_header(("Content-Security-Policy", "default-src 'none'; style-src 'self'; img-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'"))
            .insert_header(("X-Frame-Options", "DENY"))
            .insert_header(("Referrer-Policy", "no-referrer"))
            .insert_header(("Cache-Control", "no-store"));
        builder
    }

    fn html(builder: HttpResponseBuilder, page: &Page) -> HttpResponse {
        Self::guarded(builder)
            .content_type("text/html; charset=utf-8")
            .body(page.render())
    }

    fn after(target: Option<&Target>) -> String {
        target.map_or_else(|| "/".to_owned(), |t| t.as_str().to_owned())
    }

    /// The form, or straight on for someone already signed in.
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
        let verdict = web::block(move || service.check(token.as_ref(), "/", Asked::now()))
            .await
            .ok();
        if verdict.is_some_and(|v| v.decision == Decision::Allow) {
            return Self::guarded(HttpResponse::SeeOther())
                .insert_header(("Location", Self::after(target.as_ref())))
                .finish();
        }
        let page = Page {
            host: asked.host,
            target: target.map(|t| t.as_str().to_owned()),
            ..Page::default()
        };
        Self::html(HttpResponse::Ok(), &page)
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
            rd,
        } = form.into_inner();
        let target = rd.as_deref().and_then(|t| Target::check(t, &asked.host));
        let mut page = Page {
            host: asked.host.clone(),
            target: target.as_ref().map(|t| t.as_str().to_owned()),
            name: username.clone(),
            notice: Some(Notice::Foreign),
        };
        if !Self::same_site(&req, &asked.host) {
            return Self::html(HttpResponse::Forbidden(), &page);
        }
        let remember = remember.is_some();
        let address = asked.address.clone();
        let outcome = web::block(move || {
            service.sign_in(&username, &password, &address, remember, Asked::now())
        })
        .await;
        let Ok(Ok(token)) = outcome else {
            page.notice = Some(Notice::Refused);
            return Self::html(HttpResponse::Unauthorized(), &page);
        };
        let lasting = remember.then(|| Lifetime::Remember.seconds());
        Self::guarded(HttpResponse::SeeOther())
            .insert_header(("Set-Cookie", Cookie::Session.set(&token, lasting)))
            .insert_header(("Location", Self::after(target.as_ref())))
            .finish()
    }

    /// The page's own stylesheet.
    pub fn style() -> std::future::Ready<HttpResponse> {
        std::future::ready(Self::sheet(include_str!("login.css").to_owned()))
    }

    /// The box's palette, or nothing when this build was given none: the
    /// stylesheet carries the dark palette as its fallbacks.
    pub async fn palette(assets: web::Data<Assets>) -> HttpResponse {
        let text = Self::read(assets.tokens.clone()).await.unwrap_or_default();
        Self::sheet(String::from_utf8_lossy(&text).into_owned())
    }

    /// The salmon beside the name; 404 when this build was given none.
    pub async fn logo(assets: web::Data<Assets>) -> HttpResponse {
        match Self::read(assets.logo.clone()).await {
            Some(bytes) => HttpResponse::Ok()
                .content_type("image/png")
                .insert_header(("Cache-Control", "public, max-age=86400"))
                .body(bytes),
            None => HttpResponse::NotFound().finish(),
        }
    }

    async fn read(path: Option<PathBuf>) -> Option<Vec<u8>> {
        web::block(move || path.and_then(|p| std::fs::read(p).ok()))
            .await
            .ok()
            .flatten()
    }

    fn sheet(text: String) -> HttpResponse {
        HttpResponse::Ok()
            .content_type("text/css; charset=utf-8")
            .insert_header(("Cache-Control", "public, max-age=3600"))
            .body(text)
    }
}
