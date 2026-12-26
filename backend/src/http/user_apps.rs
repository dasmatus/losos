//! The owner's own apps and the data each one keeps.

// Apps the builder wrote or the owner typed (`crate::user_apps`). Making and
// changing them is the apps section's; opening one and its data is anyone's
// who is signed in, since the people on a box share its apps the way a
// family shares a list.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// The owner's own apps and the data each one keeps.
pub(in crate::http) struct UserApps;

impl UserApps {
    fn user_app_missing() -> HttpResponse {
        Reply::err(
            StatusCode::NOT_FOUND,
            "there is no app with that id on this box",
        )
    }

    /// `GET /api/user-apps`.
    pub(in crate::http) async fn get_user_apps(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/user-apps", false, || {
            Reply::run(&api, crate::user_apps::cmd_list)
        })
        .await
    }

    /// `GET /api/user-apps/{id}`: one app, with its source and its script.
    pub(in crate::http) async fn get_user_app(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/user-apps", false, || {
            match api
                .backend
                .serialized(|b| crate::user_apps::cmd_get(b, &id))
            {
                Ok(Some(v)) => HttpResponse::Ok().json(v),
                Ok(None) => Self::user_app_missing(),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/user-apps` `{"id"?, "name", "summary"?, "prompt"?, "source"}`
    ///: add an app, or save a new version of one.
    pub(in crate::http) async fn post_user_app(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/user-apps", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match crate::user_apps::Draft::parse(&doc) {
                Some(draft) => Reply::run(&api, |b| {
                    let saved = crate::user_apps::cmd_put(b, &draft);
                    if saved.is_ok() {
                        crate::config_repo::nudge();
                    }
                    saved
                }),
                None => Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"id": "..." (optional), "name": "...", "source": "..."}"#,
                ),
            }
        }).await
    }

    /// `POST /api/user-apps/check` `{"source"}`: check and compile, saving
    /// nothing: the code editor's preview.
    pub(in crate::http) async fn post_user_app_check(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/user-apps/check", false, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match doc.get("source").and_then(serde_json::Value::as_str) {
                Some(source) => match crate::user_apps::cmd_check(source) {
                    Ok(v) => HttpResponse::Ok().json(v),
                    Err(e) => Reply::error_response(&e),
                },
                None => Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"source": "..."}"#,
                ),
            }
        })
        .await
    }

    /// `DELETE /api/user-apps/{id}`: the app and its data.
    pub(in crate::http) async fn delete_user_app(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/user-apps", true, || {
            Reply::run(&api, |b| crate::user_apps::cmd_delete(b, &id))
        })
        .await
    }

    /// `GET /api/user-apps/{id}/data`: what the app keeps.
    pub(in crate::http) async fn get_user_app_data(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/user-apps/data", false, || {
            match api
                .backend
                .serialized(|b| crate::user_apps::cmd_data(b, &id))
            {
                Ok(Some(v)) => HttpResponse::Ok().json(v),
                Ok(None) => Self::user_app_missing(),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/user-apps/{id}/data` `{"op": ...}`: one write to it.
    pub(in crate::http) async fn post_user_app_data(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/user-apps/data", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let Some(op) = crate::user_apps::DataOp::parse(&doc) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"op": "add"|"update"|"remove"|"replace"|"set", ...}"#,
                );
            };
            match api
                .backend
                .serialized(|b| crate::user_apps::cmd_data_op(b, &id, &op))
            {
                Ok(Some(v)) => HttpResponse::Ok().json(v),
                Ok(None) => Self::user_app_missing(),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }
}
