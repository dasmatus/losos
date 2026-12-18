//! The Nextcloud addresses: the redirects and what a signed-in app asks.

use super::routing::Routing;
use crate::cloud::auth::Who;
use crate::cloud::{nc, Cloud};
use actix_web::http::{header, StatusCode};
use actix_web::{HttpRequest, HttpResponse};

impl Routing {
    /// Nextcloud's addresses that only send the apps elsewhere.
    pub(super) fn redirect(path: &str) -> Option<HttpResponse> {
        // The address the apps open the browser at: the web app's connect page,
        // which nginx puts behind LosOS Login.
        if let Some(token) = path.strip_prefix("/index.php/login/v2/flow/") {
            if token.chars().all(|c| c.is_ascii_alphanumeric()) {
                return Some(
                    HttpResponse::Found()
                        .insert_header((header::LOCATION, format!("/cloud/connect/{token}")))
                        .finish(),
                );
            }
            return Some(HttpResponse::NotFound().finish());
        }
        // Login Flow v1, which the phone apps open in a web view: the same
        // page, which hands the app its password through an nc:// address.
        if path == "/index.php/login/flow" {
            return Some(
                HttpResponse::Found()
                    .insert_header((header::LOCATION, "/cloud/connect/v1"))
                    .finish(),
            );
        }
        // Nextcloud's own pages, as the apps link them: the web app instead.
        if path == "/index.php/apps/files"
            || path.starts_with("/index.php/apps/files/")
            || path == "/index.php"
            || path == "/"
        {
            return Some(
                HttpResponse::Found()
                    .insert_header((header::LOCATION, "/cloud/"))
                    .finish(),
            );
        }
        if let Some(id) = path.strip_prefix("/index.php/f/") {
            if id.chars().all(|c| c.is_ascii_digit()) {
                return Some(
                    HttpResponse::Found()
                        .insert_header((header::LOCATION, format!("/cloud/files?fileid={id}")))
                        .finish(),
                );
            }
        }
        None
    }

    /// What Nextcloud's apps ask of a signed-in person: who they are, their
    /// app password, and thumbnails.
    pub(super) fn nextcloud_signed_in(
        req: &HttpRequest,
        cloud: &Cloud,
        who: &Who,
        method: &str,
        path: &str,
    ) -> Option<HttpResponse> {
        match (method, path) {
            ("GET", "/ocs/v1.php/cloud/user" | "/ocs/v2.php/cloud/user") => {
                return Some(nc::user(req, cloud, who));
            }
            ("GET", p)
                if p.starts_with("/ocs/v1.php/cloud/users/")
                    || p.starts_with("/ocs/v2.php/cloud/users/") =>
            {
                let id = p.rsplit('/').next().unwrap_or_default();
                if id == who.login {
                    return Some(nc::user(req, cloud, who));
                }
                return Some(nc::ocs(
                    req,
                    StatusCode::NOT_FOUND,
                    "",
                    &serde_json::Value::Null,
                ));
            }
            ("GET", "/ocs/v2.php/core/getapppassword") => {
                return Some(nc::get_app_password(req, cloud, who));
            }
            ("DELETE", "/ocs/v2.php/core/apppassword") => {
                return Some(nc::delete_app_password(req, cloud, who));
            }
            _ => {}
        }
        // Thumbnails as the apps ask for them: `?fileId=&x=&y=`.
        if method == "GET"
            && matches!(
                path,
                "/index.php/core/preview" | "/index.php/core/preview.png"
            )
        {
            let q = |k: &str| {
                req.query_string().split('&').find_map(|p| {
                    p.split_once('=')
                        .filter(|(n, _)| *n == k)
                        .map(|(_, v)| v.to_owned())
                })
            };
            let Some(id) = q("fileId").and_then(|v| v.parse::<i64>().ok()) else {
                return Some(HttpResponse::BadRequest().finish());
            };
            let x = q("x").and_then(|v| v.parse::<u32>().ok()).unwrap_or(256);
            let y = q("y").and_then(|v| v.parse::<u32>().ok()).unwrap_or(256);
            return Some(crate::cloud::preview::serve(
                req,
                cloud,
                &who.login,
                id,
                x.max(y),
            ));
        }
        None
    }
}
