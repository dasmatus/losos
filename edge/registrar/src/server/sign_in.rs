//! The sign-in address (`crate::sign_in`): `/sign-in` is a page that asks for
//! a name and leads on to the box, `/sign-in/find` the same for the app, and
//! `/sign-in/boxes` says which boxes the app found are here. No password
//! passes through. All answer 404 without `--sign-in-boxes`.

mod page;

use std::collections::BTreeSet;
use std::net::IpAddr;
use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use serde::{Deserialize, Serialize};

use super::provider::Lang;
use super::{AppState, HeartbeatReq};
use crate::sign_in::{Place, SignIn};
use page::Page;

#[derive(Deserialize)]
struct Asked {
    name: String,
}

#[derive(Serialize)]
struct Found {
    /// The box's name on the local network.
    name: String,
    url: String,
}

#[derive(Deserialize, Serialize)]
struct Names {
    names: BTreeSet<String>,
}

enum Limit {
    /// Characters of a name with a box's behind it.
    Name = 128,
    /// Boxes one call may ask about.
    Boxes = 64,
}

/// Why there is no box to go to.
#[derive(Debug, Clone, Copy)]
enum Refusal {
    Off,
    NotAName,
    NoBox,
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let (status, why) = match self {
            Self::Off => (StatusCode::NOT_FOUND, "this edge has no sign-in address"),
            Self::NotAName => (StatusCode::BAD_REQUEST, "that is not a name"),
            Self::NoBox => (StatusCode::SERVICE_UNAVAILABLE, "no box answers here now"),
        };
        (status, Json(serde_json::json!({ "error": why }))).into_response()
    }
}

/// The routes' handlers.
pub(super) struct Routes;

impl Routes {
    pub(super) fn router() -> Router<AppState> {
        Router::new()
            .route(
                "/sign-in",
                get(
                    |State(st): State<AppState>, headers: HeaderMap| async move {
                        Self::page(&st, &headers)
                    },
                )
                .post(Self::go),
            )
            .route("/sign-in/find", post(Self::find))
            .route("/sign-in/boxes", post(Self::boxes))
    }

    fn page(st: &AppState, headers: &HeaderMap) -> Result<Response, Refusal> {
        st.sign_in()?;
        Ok(Page::new(Lang::from_headers(headers)).asking(StatusCode::OK))
    }

    async fn go(
        State(st): State<AppState>,
        headers: HeaderMap,
        Form(asked): Form<Asked>,
    ) -> Result<Response, Refusal> {
        let page = Page::new(Lang::from_headers(&headers));
        match st.place(&asked.name).await {
            Ok(place) => {
                let url = st.address(&place, &headers).await.ok_or(Refusal::NoBox)?;
                let location = HeaderValue::from_str(&url).map_err(|_| Refusal::NoBox)?;
                let headers = [
                    (header::LOCATION, location),
                    (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
                ];
                Ok((StatusCode::SEE_OTHER, headers).into_response())
            }
            Err(Refusal::NotAName) => Ok(page.asking(StatusCode::BAD_REQUEST)),
            Err(Refusal::NoBox) => Ok(page.empty()),
            Err(off @ Refusal::Off) => Err(off),
        }
    }

    async fn find(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(asked): Json<Asked>,
    ) -> Result<Json<Found>, Refusal> {
        let place = st.place(&asked.name).await?;
        let url = st.address(&place, &headers).await.ok_or(Refusal::NoBox)?;
        let name = place.lan().clone();
        Ok(Json(Found { name, url }))
    }

    async fn boxes(
        State(st): State<AppState>,
        Json(asked): Json<Names>,
    ) -> Result<Json<Names>, Refusal> {
        let here = st.sign_in()?.names(&st.live().await);
        let names = asked
            .names
            .into_iter()
            .take(Limit::Boxes as usize)
            .filter(|name| here.contains(name))
            .collect();
        Ok(Json(Names { names }))
    }
}

impl AppState {
    fn sign_in(&self) -> Result<&Arc<SignIn>, Refusal> {
        self.sign_in.as_ref().ok_or(Refusal::Off)
    }

    async fn live(&self) -> BTreeSet<String> {
        self.reg.alive(self.opts.heartbeat_ttl()).await
    }

    async fn place(&self, name: &str) -> Result<Place, Refusal> {
        let sign_in = self.sign_in()?;
        let name = name.trim();
        if name.is_empty() || name.len() > Limit::Name as usize {
            return Err(Refusal::NotAName);
        }
        sign_in.find(&self.live().await, name).ok_or(Refusal::NoBox)
    }

    /// The address of `place`: `.local` for a caller on the edge's network,
    /// else Cloud, as the admin pages are closed to the internet.
    async fn address(&self, place: &Place, headers: &HeaderMap) -> Option<String> {
        if Self::is_near(headers) {
            return Some(format!("https://{}.local/", place.lan()));
        }
        let boxes = self.reg.views().await;
        let home = boxes.iter().find(|view| view.id() == place.id())?;
        Some(format!("https://{}/cloud/", home.hostname()))
    }

    /// Whether the caller used an address only the edge's own network has.
    fn is_near(headers: &HeaderMap) -> bool {
        let host = headers.get(header::HOST).and_then(|h| h.to_str().ok());
        let Some(url) = host.and_then(|h| reqwest::Url::parse(&format!("http://{h}")).ok()) else {
            return false;
        };
        let name = url.host_str().unwrap_or_default().trim_matches(['[', ']']);
        match name.parse::<IpAddr>() {
            Ok(IpAddr::V4(ip)) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
            Ok(IpAddr::V6(ip)) => {
                ip.is_unique_local() || ip.is_loopback() || ip.is_unicast_link_local()
            }
            Err(_) => name.to_ascii_lowercase().ends_with(".local"),
        }
    }

    /// Whether the box `id` should name its accounts in its heartbeats.
    pub(super) fn asks_people(&self, id: &str) -> bool {
        self.sign_in.as_ref().is_some_and(|on| on.takes(id))
    }

    /// Keep the accounts a heartbeat names.
    pub(super) fn note_people(&self, beat: &HeartbeatReq) {
        if let Some(on) = &self.sign_in {
            on.note(
                beat.appliance_id(),
                beat.token(),
                beat.sign_in().as_ref(),
                beat.load(),
            );
        }
    }
}
