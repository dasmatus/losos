//! The page itself: the admin UI's built files (`--manage-ui`).

use std::path::{Component, Path};

use axum::body::Body;
use axum::extract::{Path as UrlPath, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

use super::{off, plain, AppState};

/// Its routes.
pub(super) struct Page;

impl Page {
    /// The admin UI's own policy, with nothing inline and nothing from
    /// elsewhere: the page talks to this edge only. The language of the
    /// password rules is WebAssembly.
    fn policy() -> &'static str {
        "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; \
img-src 'self' data:; font-src 'self'; connect-src 'self'; manifest-src 'self'; \
base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
    }

    pub(super) async fn index(State(st): State<AppState>) -> Response {
        Self::serve(&st, "manage/index.html", false).await
    }

    /// A deep link (`/manage/boxes/<id>`) is the page too, so a reload works.
    pub(super) async fn file(
        State(st): State<AppState>,
        UrlPath(file): UrlPath<String>,
    ) -> Response {
        let named = format!("manage/{file}");
        if file.contains('.') {
            Self::serve(&st, &named, false).await
        } else {
            Self::serve(&st, "manage/index.html", false).await
        }
    }

    pub(super) async fn asset(
        State(st): State<AppState>,
        UrlPath(file): UrlPath<String>,
    ) -> Response {
        Self::serve(&st, &format!("assets/{file}"), true).await
    }

    pub(super) async fn theme_boot(State(st): State<AppState>) -> Response {
        Self::serve(&st, "theme-boot.js", false).await
    }

    /// One file of the built admin UI (`--manage-ui`), by its path in it.
    /// Hashed assets are cached for a year, like the box's nginx does.
    async fn serve(st: &AppState, file: &str, immutable: bool) -> Response {
        let Some(root) = st.manage.as_ref().and_then(|m| m.ui.clone()) else {
            return off();
        };
        let rel = Path::new(file);
        if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
            return plain(StatusCode::BAD_REQUEST, "bad path");
        }
        let path = root.join(rel);
        let Ok(bytes) = tokio::fs::read(&path).await else {
            return plain(StatusCode::NOT_FOUND, "no such file");
        };
        let mut resp = (StatusCode::OK, Body::from(bytes)).into_response();
        let h = resp.headers_mut();
        h.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static(Self::kind(&path)),
        );
        h.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(Self::policy()),
        );
        h.insert(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        );
        h.insert(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        );
        h.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static(if immutable {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache"
            }),
        );
        resp
    }

    fn kind(path: &Path) -> &'static str {
        match path.extension().and_then(|e| e.to_str()) {
            Some("html") => "text/html; charset=utf-8",
            Some("js" | "mjs") => "text/javascript; charset=utf-8",
            Some("css") => "text/css; charset=utf-8",
            Some("svg") => "image/svg+xml",
            Some("png") => "image/png",
            Some("ico") => "image/x-icon",
            Some("woff2") => "font/woff2",
            Some("json" | "webmanifest") => "application/json",
            Some("wasm") => "application/wasm",
            _ => "application/octet-stream",
        }
    }
}
