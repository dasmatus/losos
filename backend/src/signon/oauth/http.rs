//! The four OAuth endpoints under `/auth/api/oidc/`, form-encoded in and
//! JSON out, as the terminal, the companion and lososd send and read them.

use super::problem::Problem;
use super::Oauth;
use crate::signon::http::Asked;
use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};

/// Every field the endpoints read; each takes the ones it needs.
#[derive(Debug, Default, Deserialize)]
pub struct Fields {
    #[serde(default)]
    pub(super) client_id: Option<String>,
    #[serde(default)]
    pub(super) scope: Option<String>,
    #[serde(default)]
    pub(super) grant_type: Option<String>,
    #[serde(default)]
    pub(super) device_code: Option<String>,
    #[serde(default)]
    pub(super) refresh_token: Option<String>,
    #[serde(default)]
    pub(super) token: Option<String>,
    #[serde(default)]
    pub(super) subject_token: Option<String>,
}

/// The endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OauthRoute {
    DeviceAuthorization,
    Token,
    Revocation,
    Introspection,
    Session,
}

impl OauthRoute {
    /// The path nginx forwards to.
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::DeviceAuthorization => "/auth/api/oidc/device-authorization",
            Self::Token => "/auth/api/oidc/token",
            Self::Revocation => "/auth/api/oidc/revocation",
            Self::Introspection => "/auth/api/oidc/introspection",
            Self::Session => "/auth/api/oidc/session",
        }
    }

    /// Register the endpoints and the approval page, answering from `oauth`.
    pub fn register(cfg: &mut web::ServiceConfig, oauth: web::Data<Oauth>) {
        cfg.app_data(oauth)
            .service(
                Self::DeviceAuthorization
                    .resource()
                    .route(web::post().to(Self::device_authorization)),
            )
            .service(Self::Token.resource().route(web::post().to(Self::token)))
            .service(
                Self::Revocation
                    .resource()
                    .route(web::post().to(Self::revocation)),
            )
            .service(
                Self::Introspection
                    .resource()
                    .route(web::post().to(Self::introspection)),
            )
            .route(Self::Session.path(), web::post().to(Self::session));
        super::page::DevicePage::register(cfg);
    }

    /// The route's resource, whose malformed forms answer `invalid_request`.
    fn resource(self) -> actix_web::Resource {
        let form = web::FormConfig::default()
            .limit(8 * 1024)
            .error_handler(|_, _| {
                let reply = Self::problem(Problem::InvalidRequest);
                actix_web::error::InternalError::from_response("malformed form", reply).into()
            });
        web::resource(self.path()).app_data(form)
    }

    /// The JSON answer of `body`, never cached.
    pub(super) fn json(status: u16, body: &Value) -> HttpResponse {
        let status = actix_web::http::StatusCode::from_u16(status)
            .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);
        HttpResponse::build(status)
            .insert_header(("Cache-Control", "no-store"))
            .insert_header(("Pragma", "no-cache"))
            .json(body)
    }

    /// An error answer; a client that failed to authenticate is told how.
    pub(super) fn problem(problem: Problem) -> HttpResponse {
        let mut reply = Self::json(problem.status(), &json!({ "error": problem.code() }));
        if problem == Problem::InvalidClient {
            reply.headers_mut().insert(
                actix_web::http::header::WWW_AUTHENTICATE,
                actix_web::http::header::HeaderValue::from_static("Basic realm=\"LosOS Login\""),
            );
        }
        reply
    }

    /// The name the request came to: nginx's `X-Forwarded-Host`, or `Host`.
    pub(super) fn host(req: &HttpRequest) -> Option<String> {
        let forwarded = req
            .headers()
            .get("x-forwarded-host")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let host = forwarded.unwrap_or_else(|| Asked::of(req).host);
        let shaped = !host.is_empty()
            && host.len() <= 255
            && host
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-:[]".contains(&byte));
        shaped.then_some(host)
    }

    pub(super) async fn run<T: Send + 'static>(
        work: impl FnOnce() -> Result<T, Problem> + Send + 'static,
    ) -> Result<T, Problem> {
        web::block(work).await.unwrap_or(Err(Problem::ServerError))
    }
}
