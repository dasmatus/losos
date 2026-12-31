//! The Compose file of a Store service, for an administrator to change.

use crate::apps::ComposeRequest;
use crate::http::apps::AppRoutes;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::store::ServiceEditor;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::Value;

/// The Compose file of a Store service.
pub(in crate::http) struct ServiceCompose;

impl ServiceCompose {
    pub(in crate::http) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route(
            "/api/store/installed/{id}/compose",
            web::get().to(ServiceCompose::read),
        )
        .route(
            "/api/store/installed/{id}/compose",
            web::post().to(ServiceCompose::save),
        )
        .route(
            "/api/store/installed/{id}/compose",
            web::delete().to(ServiceCompose::reset),
        )
        .route(
            "/api/store/installed/{id}/check",
            web::post().to(ServiceCompose::check),
        );
    }

    /// `GET /api/store/installed/{id}/compose`: what the service runs from.
    pub(in crate::http) async fn read(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
    ) -> HttpResponse {
        let route = "/api/store/installed/{id}/compose";
        Guard::guarded_as(&api, &req, route, false, |who| {
            let admin = who.is_admin();
            Reply::run(&api, |b| {
                Reply::store_value(ServiceEditor::new(&id).open(b, admin))
            })
        })
        .await
    }

    /// `POST /api/store/installed/{id}/check` `{compose, files?}`: whether
    /// the box would run the service from this. Nothing is saved.
    pub(in crate::http) async fn check(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
        body: web::Bytes,
    ) -> HttpResponse {
        let route = "/api/store/installed/{id}/check";
        Guard::guarded_as(&api, &req, route, false, |who| {
            let admin = who.is_admin();
            let doc = serde_json::from_slice::<Value>(&body).unwrap_or_default();
            AppRoutes::checked(&api, &doc, |b, source| {
                ServiceEditor::new(&id).check(b, source, admin)
            })
        })
        .await
    }

    /// `POST /api/store/installed/{id}/compose` `{compose, files?,
    /// revision?}`: run the service from this Compose file.
    pub(in crate::http) async fn save(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
        body: web::Bytes,
    ) -> HttpResponse {
        let route = "/api/store/installed/{id}/compose";
        Guard::guarded_as(&api, &req, route, true, |who| {
            let admin = who.is_admin();
            let doc = serde_json::from_slice::<Value>(&body).unwrap_or_default();
            let revision = ComposeRequest::revision_of(&doc);
            match ComposeRequest::source_of(&doc) {
                Ok(source) => Reply::run(&api, |b| {
                    let editor = ServiceEditor::new(&id);
                    Reply::store_value(editor.save(b, &source, revision.as_deref(), admin))
                }),
                Err(refused) => Reply::error_response(&refused.into()),
            }
        })
        .await
    }

    /// `DELETE /api/store/installed/{id}/compose`: run the service as the
    /// Store has it again.
    pub(in crate::http) async fn reset(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
    ) -> HttpResponse {
        let route = "/api/store/installed/{id}/compose";
        Guard::guarded_as(&api, &req, route, true, |who| {
            let admin = who.is_admin();
            Reply::run(&api, |b| {
                Reply::store_value(ServiceEditor::new(&id).reset(b, admin))
            })
        })
        .await
    }
}
