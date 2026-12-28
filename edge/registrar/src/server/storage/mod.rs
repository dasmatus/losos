//! The backup door: a buyer's restic repository on the storage it bought.

// A paid storage order is a volume on the seller's box (crate::storage).
// restic on the buyer's box encrypts every chunk with the box's recovery
// code before it leaves (backend/src/backup.rs), so the seller and this edge
// carry only ciphertext. The order's rest-server runs beside its volume and
// comes back through the box's tunnel to a loopback port here. The door
// forwards each request there, signed in with that order's password.
//
// A request carries HTTP Basic credentials: the order id and a secret the
// box derives from its recovery code and that id (`Door::secret`). The edge
// keeps only the secret's SHA-256, set through `POST /market/storage-door`
// with the box's token. Not the token itself, on purpose: the day the backup
// is needed that box may be gone, and a new one knows the recovery code but
// holds no token.
//
// This runs outside the guard, like the machine images: a pack is megabytes,
// and a backup sends many. restic retries a 503 with backoff.

use std::time::Duration;

use axum::body::Body;
use axum::extract::{Path as UrlPath, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use axum::Router;
use tokio::sync::Semaphore;

use super::{market_of, AppState};
use crate::action::Action;
use crate::market::OpenDoor;
use crate::storage::StoreServer;

mod asked;
mod keeper;
mod key;
mod probe;
#[cfg(test)]
mod tests;
mod upload;

use asked::Asked;
pub(super) use keeper::Keeper;
pub(super) use key::DoorReq;
use upload::Upload;

/// What the door takes at once.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Most {
    /// Requests forwarded at a time, across every box.
    Requests = 8,
    /// The largest body, either way. restic's packs are 16 MiB by default.
    Body = 64 << 20,
}

/// The door's own state, kept in [`AppState`].
pub(super) struct Door {
    requests: Semaphore,
    client: reqwest::Client,
    /// The client the health probes go through: short-lived on purpose.
    probe: reqwest::Client,
}

impl Door {
    pub(super) fn new() -> reqwest::Result<Self> {
        let client = |seconds| {
            reqwest::Client::builder()
                .timeout(Duration::from_secs(seconds))
                .connect_timeout(Duration::from_secs(3))
                .no_proxy()
                // The server is on a seller's box: it may not send this edge
                // to an address of its choosing.
                .redirect(reqwest::redirect::Policy::none())
                .build()
        };
        Ok(Self {
            requests: Semaphore::new(Most::Requests as usize),
            // A whole pack may be on its way.
            client: client(120)?,
            probe: client(10)?,
        })
    }

    pub(super) fn router(state: AppState) -> Router {
        Router::new()
            .route("/market/storage/{order}/", any(Self::root))
            .route("/market/storage/{order}/{*rest}", any(Self::nested))
            .with_state(state)
    }

    async fn root(
        State(st): State<AppState>,
        UrlPath(order): UrlPath<String>,
        request: Request,
    ) -> Response {
        Self::serve(&st, &order, "", request).await
    }

    async fn nested(
        State(st): State<AppState>,
        UrlPath((order, rest)): UrlPath<(String, String)>,
        request: Request,
    ) -> Response {
        Self::serve(&st, &order, &rest, request).await
    }

    async fn serve(st: &AppState, order: &str, rest: &str, request: Request) -> Response {
        let market = match market_of(st).await {
            Ok(market) => market,
            Err(why) => return why.into_response(),
        };
        // One answer for a malformed order, an unknown one, a wrong key and
        // no key, so the door says nothing about which orders exist.
        let Some(secret) = Asked::secret(request.headers(), order) else {
            return Self::unauthorised();
        };
        let Some(open) = market.open_door(order, &Asked::key_of(&secret)).await else {
            tracing::warn!(target: Action::Market.target(), "storage {order}: wrong door key");
            return Self::unauthorised();
        };
        if !Asked::is_repo_path(rest) {
            return (StatusCode::NOT_FOUND, "not a restic repository path").into_response();
        }
        let Ok(_permit) = st.storage.requests.try_acquire() else {
            return Self::busy("busy with other backups; retry later");
        };
        st.storage.forward(order, rest, &open, request).await
    }

    /// Send the request on to the order's server, and its answer back.
    async fn forward(&self, order: &str, rest: &str, to: &OpenDoor, request: Request) -> Response {
        let (parts, body) = request.into_parts();
        let bytes = match Upload::read(body, Most::Body as usize).await {
            Ok(bytes) => bytes,
            Err(cut) => return cut.into_response(),
        };
        let mut url = format!("{}/{rest}", to.berth().url());
        if let Some(query) = parts.uri.query() {
            url.push('?');
            url.push_str(query);
        }
        let head = parts.method == Method::HEAD;
        let mut onward = self
            .client
            .request(parts.method, &url)
            .basic_auth(StoreServer::user(), Some(to.upstream()))
            .body(bytes);
        for name in [header::CONTENT_TYPE, header::ACCEPT, header::RANGE] {
            if let Some(value) = parts.headers.get(&name) {
                onward = onward.header(name, value);
            }
        }
        match onward.send().await {
            Ok(answer) => Self::pass_on(order, head, answer).await,
            Err(why) => {
                tracing::warn!(target: Action::Market.target(), "storage {order}: {why}");
                Self::busy("the storage did not answer; retry in a few seconds")
            }
        }
    }

    async fn pass_on(order: &str, head: bool, answer: reqwest::Response) -> Response {
        let status = answer.status();
        let headers = Asked::answer_headers(head, answer.headers());
        // Held to its size as it arrives: a chunked answer names none.
        let body = Body::new(reqwest::Body::from(answer));
        match axum::body::to_bytes(body, Most::Body as usize).await {
            Ok(body) => (status, headers, body).into_response(),
            Err(why) => {
                tracing::warn!(target: Action::Market.target(), "storage {order}: {why}");
                Self::busy("the storage stopped answering; retry in a few seconds")
            }
        }
    }

    fn unauthorised() -> Response {
        let ask = HeaderValue::from_static("Basic realm=\"losos\"");
        let headers = HeaderMap::from_iter([(header::WWW_AUTHENTICATE, ask)]);
        let why = "sign in with the order and its door key";
        (StatusCode::UNAUTHORIZED, headers, why).into_response()
    }

    fn busy(why: &'static str) -> Response {
        let soon = HeaderMap::from_iter([(header::RETRY_AFTER, HeaderValue::from_static("5"))]);
        (StatusCode::SERVICE_UNAVAILABLE, soon, why).into_response()
    }
}
