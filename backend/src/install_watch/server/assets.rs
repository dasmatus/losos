//! Static files and the index fallback for the browser progress page.

use super::AppState;
use actix_web::{web, HttpRequest, HttpResponse};
use std::future::ready;
use std::path::Path;

/// The static-file handlers for the browser progress page.
pub(super) struct Assets;

impl Assets {
    pub(super) async fn index(data: web::Data<AppState>) -> HttpResponse {
        ready(()).await;
        if let Some(dir) = &data.ui_dir {
            let path = dir.join("install").join("index.html");
            if let Ok(bytes) = std::fs::read(path) {
                return HttpResponse::Ok()
                    .content_type("text/html; charset=utf-8")
                    .body(bytes);
            }
        }
        HttpResponse::Ok()
            .content_type("text/html; charset=utf-8")
            .body(Self::fallback())
    }

    pub(super) async fn static_file(data: web::Data<AppState>, req: HttpRequest) -> HttpResponse {
        ready(()).await;
        let Some(dir) = &data.ui_dir else {
            return Self::not_found();
        };
        let raw = req.match_info().query("path");
        if raw.contains("..") || raw.contains('\0') {
            return Self::not_found();
        }
        let trimmed = raw.trim_start_matches('/');
        let rel = if trimmed.is_empty() {
            "install/index.html"
        } else {
            trimmed
        };
        let Ok(base) = dir.canonicalize() else {
            return Self::not_found();
        };
        let Ok(path) = base.join(rel).canonicalize() else {
            return Self::not_found();
        };
        if !path.starts_with(&base) || !path.is_file() {
            return Self::not_found();
        }
        let Some(content_type) = Self::content_type(&path) else {
            return Self::not_found();
        };
        let Ok(bytes) = std::fs::read(&path) else {
            return Self::not_found();
        };
        HttpResponse::Ok().content_type(content_type).body(bytes)
    }

    fn fallback() -> &'static str {
        "<!doctype html><meta charset=utf-8><title>LosOS install</title><h1>Installing LosOS</h1><p>This install is running. Reload this page when it finishes.</p>"
    }

    fn content_type(path: &Path) -> Option<&'static str> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match ext.as_str() {
            "js" | "mjs" => "text/javascript; charset=utf-8",
            "css" => "text/css; charset=utf-8",
            "html" => "text/html; charset=utf-8",
            "svg" => "image/svg+xml",
            "png" => "image/png",
            "woff2" => "font/woff2",
            "wasm" => "application/wasm",
            "json" => "application/json",
            "ico" => "image/x-icon",
            _ => return None,
        })
    }

    fn not_found() -> HttpResponse {
        HttpResponse::NotFound().body("not found")
    }
}
