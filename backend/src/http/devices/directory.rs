//! Computers joined to the box, and the people list they read.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Computers joined to the box, and the people list they read.
pub(in crate::http) struct DirectoryRoutes;

impl DirectoryRoutes {
    fn directory_error(error: crate::directory::DirectoryError) -> HttpResponse {
        use crate::directory::DirectoryError as E;
        match error {
            E::Invalid(why) => Reply::err(StatusCode::BAD_REQUEST, &why),
            E::Full => Reply::err(StatusCode::CONFLICT, &E::Full.to_string()),
            E::NotFound => Reply::err(StatusCode::NOT_FOUND, &E::NotFound.to_string()),
            E::Io(error) => Reply::error_response(&error),
        }
    }

    /// `POST /api/devices/directory`: `{"device"}`: join a LosOS Desktop
    /// computer to this box (`crate::directory`). An administrator asks, from
    /// the computer's `losos-login-bridge join` with their LosOS Login session,
    /// and the answer carries the computer's token, once.
    pub(in crate::http) async fn post_device_directory(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/devices/directory", true, |who| {
            let Some(device) = serde_json::from_slice::<serde_json::Value>(&body)
                .ok()
                .and_then(|d| d.get("device")?.as_str().map(str::to_string))
            else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"device": "..."}"#,
                );
            };
            match api.directory.join(
                &device,
                who.person().map(|p| p.name().as_str()),
                losos_access::now_secs(),
            ) {
                Ok((token, computer)) => HttpResponse::Ok().json(serde_json::json!({
                    "token": token,
                    "computer": computer,
                })),
                Err(e) => Self::directory_error(e),
            }
        })
        .await
    }

    /// `GET /api/devices/directory`: the joined computers, without tokens.
    pub(in crate::http) async fn get_device_directory(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/devices/directory", false, |_| {
            match api.directory.list() {
                Ok(computers) => {
                    HttpResponse::Ok().json(serde_json::json!({ "computers": computers }))
                }
                Err(e) => Self::directory_error(e),
            }
        })
        .await
    }

    /// `DELETE /api/devices/directory/{id}`: take a computer out. Its token
    /// stops at once; the accounts already on it stay, as they would offline.
    pub(in crate::http) async fn delete_device_directory(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(
            &api,
            &req,
            "/api/devices/directory/{id}",
            true,
            |_| match api.directory.remove(&id) {
                Ok(()) => HttpResponse::Ok().json(serde_json::json!({ "removed": true })),
                Err(e) => Self::directory_error(e),
            },
        )
        .await
    }

    /// `GET /api/directory/people`: the people list a joined computer reads to
    /// lock the accounts this box removed or disabled (`crate::directory`).
    /// The computer's own token, or an administrator.
    pub(in crate::http) async fn get_directory_people(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, crate::directory::PEOPLE_ROUTE, false, |_| {
            if !api.people.headers() {
                return Reply::err(
                    StatusCode::CONFLICT,
                    "LosOS Login does not run on this box, so it has no people list",
                );
            }
            match api.people.list() {
                Ok(people) => HttpResponse::Ok().json(crate::directory::people(&people)),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }
}
