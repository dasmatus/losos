//! Static files and the index fallback for the browser progress page. Which
//! file and which type is losos-installer-core's [`Asset`].

use super::AppState;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_installer_core::watch::Asset;
use std::future::ready;
use std::path::Path;

/// The static-file handlers for the browser progress page.
pub(super) struct Assets;

impl Assets {
    pub(super) async fn index(data: web::Data<AppState>) -> HttpResponse {
        ready(()).await;
        if let Some(dir) = &data.ui_dir {
            let path = dir.join(Asset::index());
            if let Ok(bytes) = std::fs::read(path) {
                return HttpResponse::Ok().content_type(Asset::html()).body(bytes);
            }
        }
        HttpResponse::Ok()
            .content_type(Asset::html())
            .body(Asset::fallback())
    }

    pub(super) async fn static_file(data: web::Data<AppState>, req: HttpRequest) -> HttpResponse {
        ready(()).await;
        let Some(dir) = &data.ui_dir else {
            return Self::not_found();
        };
        let Some(rel) = Asset::requested(req.match_info().query("path")) else {
            return Self::not_found();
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

    fn content_type(path: &Path) -> Option<&'static str> {
        Asset::content_type(path.extension()?.to_str()?)
    }

    fn not_found() -> HttpResponse {
        HttpResponse::NotFound().body(Asset::not_found())
    }
}
