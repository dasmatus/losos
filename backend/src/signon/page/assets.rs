//! The files the sign-in pages load: their stylesheet and script, built
//! in, and the box's palette, salmon and pixel field, read from the files
//! given.

use super::{Assets, SignInPage};
use actix_web::{web, HttpResponse};
use std::path::PathBuf;

impl SignInPage {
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
        Self::file(assets.logo.clone(), "image/png").await
    }

    /// The admin pages' moving pixel field, drawn behind the page; 404
    /// when this build was given none, and the still frame stays.
    pub async fn field(assets: web::Data<Assets>) -> HttpResponse {
        Self::file(assets.field.clone(), "text/javascript; charset=utf-8").await
    }

    /// The field's still frame, the page's background without a script.
    pub async fn still(assets: web::Data<Assets>) -> HttpResponse {
        Self::file(assets.still.clone(), "image/svg+xml").await
    }

    async fn file(path: Option<PathBuf>, kind: &'static str) -> HttpResponse {
        match Self::read(path).await {
            Some(bytes) => HttpResponse::Ok()
                .content_type(kind)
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

    /// The script that shows and runs the passkey buttons.
    pub fn script() -> std::future::Ready<HttpResponse> {
        std::future::ready(
            HttpResponse::Ok()
                .content_type("text/javascript; charset=utf-8")
                .insert_header(("Cache-Control", "public, max-age=3600"))
                .body(include_str!("passkey.js")),
        )
    }
}
