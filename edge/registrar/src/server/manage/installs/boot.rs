//! What PCs and boxes ask, with no admin signed in: a PC's boot request, its
//! installer's settings, and a box's answer to a DISCOVER.

use std::sync::Arc;

use axum::extract::{Path as UrlPath, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use losos_gateway_core::installs::{Mac, Offer};
use serde::Deserialize;
use serde_json::json;

use super::{plain, unix_now, Action, AppState, Manage};
use crate::error::ApiError;
use crate::server::{authenticate, enrol_on_first_contact};

/// The routes, and what they read.
pub(in crate::server::manage) struct Netboot;

#[derive(Deserialize)]
struct Asks {
    mac: String,
    #[serde(default)]
    model: String,
}

/// What the installer found on the PC's disks.
#[derive(Deserialize)]
struct Disks {
    used: bool,
}

/// A box's answer, with the id, name and token it registers with.
#[derive(Deserialize)]
struct Answer {
    appliance_id: String,
    hostname: String,
    token: String,
    offer: Offer,
}

impl Netboot {
    pub(in crate::server::manage) fn routes() -> Router<AppState> {
        Router::new()
            .route("/netboot/boot", get(Self::boot))
            .route("/netboot/lease/{token}", get(Self::lease))
            .route("/netboot/offer", post(Self::offer))
    }

    fn installs(st: &AppState) -> Result<Arc<Manage>, Response> {
        let manage = st.manage.clone();
        manage
            .filter(|manage| manage.installs.marker.is_some())
            .ok_or_else(|| {
                plain(
                    StatusCode::NOT_FOUND,
                    "this edge does not install PCs over the network",
                )
            })
    }

    /// Only a PC on this network asks the registrar itself. What came through
    /// the public web server is refused.
    fn is_local(headers: &HeaderMap) -> Result<(), Response> {
        if headers.contains_key("x-forwarded-for") {
            return Err(plain(StatusCode::FORBIDDEN, "ask from this network"));
        }
        Ok(())
    }

    /// The edge's own address as the PC reached it, which goes into the
    /// script it gets.
    fn host(headers: &HeaderMap) -> Option<&str> {
        let host = headers.get(header::HOST)?.to_str().ok()?;
        let plain = |byte: u8| byte.is_ascii_alphanumeric() || b".:-[]".contains(&byte);
        (!host.is_empty() && host.bytes().all(plain)).then_some(host)
    }

    async fn boot(
        State(st): State<AppState>,
        Query(asks): Query<Asks>,
        headers: HeaderMap,
    ) -> Response {
        let done = async {
            Self::is_local(&headers)?;
            let manage = Self::installs(&st)?;
            let bad = || plain(StatusCode::BAD_REQUEST, "not a PC's boot request");
            let mac = Mac::read(&asks.mac).ok_or_else(bad)?;
            let host = Self::host(&headers).ok_or_else(bad)?;
            manage.installs.script(&mac, &asks.model, host).await
        };
        match done.await {
            Ok(script) => ([(header::CONTENT_TYPE, "text/plain")], script).into_response(),
            Err(refused) => refused,
        }
    }

    async fn lease(
        State(st): State<AppState>,
        UrlPath(token): UrlPath<String>,
        Query(disks): Query<Disks>,
        headers: HeaderMap,
    ) -> Response {
        let done = async {
            Self::is_local(&headers)?;
            Self::installs(&st)?
                .installs
                .hand_over(&token, disks.used)
                .await
        };
        done.await.unwrap_or_else(|refused| refused)
    }

    async fn offer(
        State(st): State<AppState>,
        Json(answer): Json<Answer>,
    ) -> Result<Response, ApiError> {
        let manage = match Self::installs(&st) {
            Ok(manage) => manage,
            Err(refused) => return Ok(refused),
        };
        let id = &answer.appliance_id;
        enrol_on_first_contact(&st, id, &answer.hostname, &answer.token).await?;
        authenticate(&st, id, &answer.token).await?;
        let word = match answer.offer.image() {
            Some(_) => "offers an image",
            None => "prepares an image",
        };
        let taken = manage.installs.offers().take(id, answer.offer, unix_now());
        if let Err(why) = taken {
            return Ok(plain(StatusCode::BAD_REQUEST, why));
        }
        tracing::info!(target: Action::Serve.target(), "{id} {word} for new PCs");
        Ok(Json(json!({ "ok": true })).into_response())
    }
}
