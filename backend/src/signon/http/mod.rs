//! The HTTP side of `losos-login`: Authelia's paths and answers, so the
//! callers that spoke to Authelia keep working unchanged.

mod asked;
mod authz;
mod first;
mod leaving;
mod manage;
mod manage_passkeys;
mod passkey_first;
mod second;

pub use asked::Asked;
pub use manage::ManageRoute;
pub use second::SecondRoute;

use super::service::Service;
use actix_web::{web, HttpResponse, HttpResponseBuilder};
use serde_json::{json, Value};

/// The routes, under `/auth/api/` as Authelia served them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Health,
    State,
    FirstFactor,
    Logout,
    LogoutPage,
    UserInfo,
    AuthRequest,
}

impl Route {
    /// The path nginx forwards to.
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::Health => "/auth/api/health",
            Self::State => "/auth/api/state",
            Self::FirstFactor => "/auth/api/firstfactor",
            Self::Logout => "/auth/api/logout",
            Self::LogoutPage => "/auth/logout",
            Self::UserInfo => "/auth/api/user/info",
            Self::AuthRequest => "/auth/api/authz/auth-request",
        }
    }

    /// Register every route, answering from `service`.
    pub fn register(cfg: &mut web::ServiceConfig, service: web::Data<Service>) {
        cfg.app_data(service)
            .app_data(web::JsonConfig::default().limit(64 * 1024))
            .route(Self::Health.path(), web::get().to(first::Api::health))
            .route(Self::State.path(), web::get().to(first::Api::state))
            .route(
                Self::FirstFactor.path(),
                web::post().to(first::Api::first_factor),
            )
            .route(Self::Logout.path(), web::post().to(leaving::Api::logout))
            .route(
                Self::LogoutPage.path(),
                web::get().to(leaving::Api::logout_page),
            )
            .route(Self::LogoutPage.path(), web::post().to(leaving::Api::leave))
            .route(Self::UserInfo.path(), web::get().to(first::Api::user_info))
            .route(
                Self::AuthRequest.path(),
                web::route().to(authz::Api::auth_request),
            )
            .configure(SecondRoute::register)
            .configure(ManageRoute::register);
    }
}

/// Authelia's JSON envelope: `{"status":"OK","data":…}` or `KO`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Envelope {
    Ok,
    Ko,
}

impl Envelope {
    /// `builder` answering with this envelope around `data`, never cached.
    pub fn answer(self, mut builder: HttpResponseBuilder, data: Option<Value>) -> HttpResponse {
        let mut body = match self {
            Self::Ok => json!({ "status": "OK" }),
            Self::Ko => {
                json!({ "status": "KO", "message": "Authentication failed. Check your credentials." })
            }
        };
        if let (Some(data), Some(map)) = (data, body.as_object_mut()) {
            map.insert("data".to_owned(), data);
        }
        builder
            .insert_header(("Cache-Control", "no-store"))
            .json(body)
    }
}
