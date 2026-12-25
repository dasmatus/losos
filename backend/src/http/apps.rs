//! Installing an app from a Compose file.

// `crate::apps` holds the rules. HTTP-only, like the market: the page is the
// only caller.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Installing an app from a Compose file.
pub(in crate::http) struct AppRoutes;

impl AppRoutes {
    /// `GET /api/apps`: what is installed, and whether anything can be.
    pub(in crate::http) async fn get_apps(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/apps", false, || {
            Reply::run(&api, crate::apps::cmd_apps)
        })
        .await
    }

    /// `POST /api/apps/compose` `{release, title?, compose, files?}`: install an
    /// app from a Compose file (the LosOS app format), or change one installed
    /// that way under the same name.
    pub(in crate::http) async fn post_app_compose(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/apps/compose", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match crate::apps::ComposeRequest::parse(&doc) {
                Ok(request) => Reply::run(&api, |b| crate::apps::cmd_app_compose(b, &request)),
                Err(e) => Reply::error_response(&e.into()),
            }
        })
        .await
    }

    /// `POST /api/apps/remove` `{release}`.
    pub(in crate::http) async fn post_app_remove(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/apps/remove", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match Asked::field_str(&doc, "release") {
                Some(release) => Reply::run(&api, |b| crate::apps::cmd_app_remove(b, &release)),
                None => Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"release": "<name>"}"#,
                ),
            }
        })
        .await
    }
}
