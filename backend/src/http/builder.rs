//! Build with AI: starting, following and trying a build.

// A model on this box writes a widget from the owner's description
// (`crate::builder`). It has its own lock: a build takes minutes and must
// not hold the backend's.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Build with AI: starting, following and trying a build.
pub(in crate::http) struct BuilderRoutes;

impl BuilderRoutes {
    /// `GET /api/ai`: the master switch and each feature as they are now.
    pub(in crate::http) async fn get_ai(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/ai", false, || {
            HttpResponse::Ok().json(crate::ai::view())
        })
        .await
    }

    /// `GET /api/builder`: whether the model is ready, and the recent builds.
    pub(in crate::http) async fn get_builder(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/builder", false, || {
            HttpResponse::Ok().json(api.builder.view())
        })
        .await
    }

    /// A refusal from the builder, as `{"error": ...}` at its own status.
    fn builder_refused(refused: &crate::builder::Refused) -> HttpResponse {
        Reply::err(
            StatusCode::from_u16(refused.status()).unwrap_or(StatusCode::BAD_REQUEST),
            refused.message(),
        )
    }

    /// `POST /api/builder/builds` `{"prompt": ..., "kind"?: "widget"|"app",
    /// "base"?: ..., "lang"?: ...}`: start a build. `base` is the widget to
    /// change, as the files the editor holds (a single string is read as its
    /// `index.html`), or the source of the app to change.
    pub(in crate::http) async fn post_builder_start(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/builder/builds", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match crate::builder::Request::parse(&doc).and_then(|r| api.builder.start(r)) {
                Ok(build) => HttpResponse::Ok().json(build),
                Err(r) => Self::builder_refused(&r),
            }
        })
        .await
    }

    /// `GET /api/builder/builds/{id}`: one build, with its files once done.
    pub(in crate::http) async fn get_builder_build(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/builder/builds", false, || {
            match api.builder.build(&path) {
                Some(build) => HttpResponse::Ok().json(build),
                None => Reply::err(StatusCode::NOT_FOUND, "no such build"),
            }
        })
        .await
    }

    /// `POST /api/builder/builds/{id}/tried`: what the page found when it
    /// tried the app the build asked it to (`crate::builder::TryReport`).
    pub(in crate::http) async fn post_builder_tried(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/builder/builds", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match crate::builder::TryReport::parse(&doc)
                .and_then(|(trial, report)| api.builder.tried(&path, &trial, report))
            {
                Ok(v) => HttpResponse::Ok().json(v),
                Err(r) => Self::builder_refused(&r),
            }
        })
        .await
    }

    /// `DELETE /api/builder/builds/{id}`: stop a running build.
    pub(in crate::http) async fn delete_builder_build(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/builder/builds", true, || {
            match api.builder.stop(&path) {
                Ok(build) => HttpResponse::Ok().json(build),
                Err(r) => Self::builder_refused(&r),
            }
        })
        .await
    }
}
