//! The app addresses: the redirects and what a signed-in app asks.

use super::routing::Routing;
use crate::cloud::auth::Who;
use crate::cloud::{nc, preview, Cloud};
use actix_web::http::{header, StatusCode};
use actix_web::{HttpRequest, HttpResponse};
use losos_cloud_core::server::{ClientAsk, Redirect};

impl Routing {
    /// The app addresses that only send the apps elsewhere.
    pub(super) fn redirect(path: &str) -> Option<HttpResponse> {
        Some(match Redirect::of(path)? {
            Redirect::To(there) => HttpResponse::Found()
                .insert_header((header::LOCATION, there))
                .finish(),
            Redirect::Missing => HttpResponse::NotFound().finish(),
        })
    }

    /// What the apps ask of a signed-in person: who they are, their app
    /// password, and thumbnails.
    pub(super) fn client_signed_in(
        req: &HttpRequest,
        cloud: &Cloud,
        who: &Who,
        method: &str,
        path: &str,
    ) -> Option<HttpResponse> {
        let ask = ClientAsk::of(method, path, req.query_string(), who.login())?;
        Some(match ask {
            ClientAsk::Account => nc::user(req, cloud, who),
            ClientAsk::OtherAccount => {
                nc::ocs(req, StatusCode::NOT_FOUND, "", &serde_json::Value::Null)
            }
            ClientAsk::MintPassword => nc::get_app_password(req, cloud, who),
            ClientAsk::DropPassword => nc::delete_app_password(req, cloud, who),
            ClientAsk::Preview(None) => HttpResponse::BadRequest().finish(),
            ClientAsk::Preview(Some(asked)) => {
                preview::serve(req, cloud, who.login(), asked.file(), asked.size())
            }
        })
    }
}
