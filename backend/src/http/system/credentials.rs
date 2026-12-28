//! The box's own secrets: their names, and new values.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// The box's own secrets: their names, and new values.
pub(in crate::http) struct CredentialRoutes;

impl CredentialRoutes {
    /// `GET /api/credentials`: every credential the box keeps, without one
    /// value among them (`crate::credentials`).
    pub(in crate::http) async fn get_credentials(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/credentials", false, || {
            match (api.credentials.key(), api.credentials.list()) {
                (Ok(key), Ok(list)) => HttpResponse::Ok().json(serde_json::json!({
                    "key": key,
                    "credentials": list,
                })),
                (Err(e), _) | (_, Err(e)) => {
                    tracing::error!(error = %e, "listing the credentials");
                    Reply::err(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "the credential store could not be read",
                    )
                }
            }
        })
        .await
    }

    /// `POST /api/credentials/{name}/rotate`: make a new value for a credential
    /// the box makes itself, and restart what reads it. The value is made and
    /// sealed here; the answer carries the row, never the value.
    pub(in crate::http) async fn post_credential_rotate(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        let name = path.into_inner();
        Guard::guarded(
            &api,
            &req,
            "/api/credentials/{name}/rotate",
            true,
            || match api.credentials.rotate(&name) {
                Ok(Ok(row)) => {
                    tracing::info!(credential = %name, "made a new value for a credential");
                    HttpResponse::Ok().json(serde_json::json!({ "credential": row }))
                }
                Ok(Err(refused @ crate::credentials::Refused::NotFound)) => {
                    Reply::err(StatusCode::NOT_FOUND, &refused.to_string())
                }
                Ok(Err(refused)) => Reply::err(StatusCode::CONFLICT, &refused.to_string()),
                Err(e) => {
                    tracing::error!(error = %e, credential = %name, "making a new credential value");
                    Reply::err(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "the new value could not be sealed",
                    )
                }
            },
        ).await
    }
}
