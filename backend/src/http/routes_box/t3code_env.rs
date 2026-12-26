//! `POST /api/t3code/{exec,file/read,file/write,files}`: run one T3 Code
//! environment operation on the box's edge. The edge holds the T3 Code host.

use crate::http::gate::Gate;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::http::Routes;
use crate::t3code_env::{T3Env, T3EnvError};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::Value;

impl Routes {
    pub(super) fn t3code_tools(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/t3code/exec", web::post().to(Self::post_t3code_exec))
            .route(
                "/api/t3code/file/read",
                web::post().to(Self::post_t3code_file_read),
            )
            .route("/api/t3code/files", web::post().to(Self::post_t3code_files))
            .service(
                web::resource("/api/t3code/file/write")
                    .app_data(web::PayloadConfig::new(1024 * 1024))
                    .route(web::post().to(Self::post_t3code_file_write)),
            );
    }

    async fn post_t3code_exec(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::run_t3code(&api, &req, "/api/t3code/exec", true, T3Env::exec, body).await
    }

    async fn post_t3code_file_read(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::run_t3code(
            &api,
            &req,
            "/api/t3code/file/read",
            false,
            T3Env::read_file,
            body,
        )
        .await
    }

    async fn post_t3code_file_write(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::run_t3code(
            &api,
            &req,
            "/api/t3code/file/write",
            true,
            T3Env::write_file,
            body,
        )
        .await
    }

    async fn post_t3code_files(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::run_t3code(&api, &req, "/api/t3code/files", false, T3Env::files, body).await
    }

    async fn run_t3code(
        api: &web::Data<Api>,
        req: &HttpRequest,
        route: &'static str,
        mutating: bool,
        work: fn(&[u8]) -> Result<Value, T3EnvError>,
        body: web::Bytes,
    ) -> HttpResponse {
        let who = match Gate::gate_at(api, req, route, None, mutating) {
            Ok(who) => who,
            Err(refused) => return *refused,
        };
        let resp = match web::block(move || work(&body)).await {
            Ok(Ok(value)) => HttpResponse::Ok().json(value),
            Ok(Err(error)) => Self::t3code_refused(&error),
            Err(error) => {
                tracing::error!(error = %error, "a T3 Code environment call did not finish");
                Reply::err(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
            }
        };
        if mutating {
            Guard::audit_outcome(api, req, route, &resp, &who);
        }
        resp
    }

    fn t3code_refused(error: &T3EnvError) -> HttpResponse {
        let status = StatusCode::from_u16(error.status()).unwrap_or(StatusCode::BAD_GATEWAY);
        Reply::err(status, error.message())
    }
}
