//! Installing from the store, and sharing what is installed.

// The SPA's typed client (`admin-ui/app/src/store/api.ts`) talks to these
// routes. Every answer is the exact shape of `store/types.ts`. The three
// catalogues are in `store_catalogue`.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};

/// Installing from the store, and sharing what is installed.
pub(in crate::http) struct StoreRoutes;

impl StoreRoutes {
    /// `GET /api/store/templates`: the document templates checked in with
    /// lososd; no network.
    pub(in crate::http) async fn get_store_templates(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/store/templates", false, || {
            HttpResponse::Ok().json(crate::store::Catalogue::templates())
        })
        .await
    }

    /// `GET /api/store/installed`.
    pub(in crate::http) async fn get_store_installed(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/store/installed", false, |who| {
            let viewer = who.cloud_user();
            Reply::run(&api, |b| {
                Reply::store_value(crate::store::installed(b, &viewer))
            })
        })
        .await
    }

    /// `POST /api/store/install`. A Docker service is a whole-box change, so it
    /// needs an administrator even though the route is signed-in.
    pub(in crate::http) async fn post_store_install(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/store/install", true, |who| {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match crate::store::InstallRequest::parse(&doc) {
                Ok(request) if request.item_id().starts_with("template:") => {
                    let user = who.cloud_user();
                    Reply::run(&api, |b| {
                        Reply::store_value(crate::store::templates::install::TemplateCopy::install(
                            b, &request, &user,
                        ))
                    })
                }
                Ok(request) => {
                    let admin = who.is_admin();
                    Reply::run(&api, |b| {
                        Reply::store_value(crate::store::cmd_install(b, &request, admin))
                    })
                }
                Err(e) => Reply::error_response(&e.into()),
            }
        })
        .await
    }

    /// `DELETE /api/store/installed/{id}`. Removing a service is a whole-box
    /// change, so it needs an administrator even though the route is signed-in.
    pub(in crate::http) async fn delete_store_installed(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/store/installed/{id}", true, |who| {
            let (admin, viewer) = (who.is_admin(), who.cloud_user());
            Reply::run(&api, |b| {
                Reply::store_value(crate::store::cmd_remove_as(b, &id, admin, &viewer))
            })
        })
        .await
    }

    /// `POST /api/store/share`. A share is recorded on the box, so it needs
    /// an administrator (the route is `admin` in sections.json).
    pub(in crate::http) async fn post_store_share(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/store/share", true, |who| {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match crate::store::ShareRequest::parse(&doc, crate::store::OnBox::read_time) {
                Ok(request) => {
                    let admin = who.is_admin();
                    Reply::run(&api, |b| {
                        Reply::store_value(crate::store::cmd_share(b, &request, admin))
                    })
                }
                Err(e) => Reply::error_response(&e.into()),
            }
        })
        .await
    }

    /// `GET /api/store/share/{token}`: the opaque token is the whole check.
    pub(in crate::http) async fn get_store_share(
        api: web::Data<Api>,
        req: HttpRequest,
        token: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/store/share/{token}", false, || {
            Reply::run(&api, |b| {
                Reply::store_value(crate::store::get_share(b, &token))
            })
        })
        .await
    }

    /// `GET /api/store/shares`: everything this box has shared.
    pub(in crate::http) async fn get_store_shares(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/store/shares", false, || {
            Reply::run(&api, |b| Reply::store_value(crate::store::shares(b)))
        })
        .await
    }

    /// `DELETE /api/store/share/{token}`. Revoking a share is the same
    /// box-wide change as making one.
    pub(in crate::http) async fn delete_store_share(
        api: web::Data<Api>,
        req: HttpRequest,
        token: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/store/share/{token}", true, |who| {
            let admin = who.is_admin();
            Reply::run(&api, |b| {
                Reply::store_value(crate::store::remove_share(b, &token, admin))
            })
        })
        .await
    }
}
