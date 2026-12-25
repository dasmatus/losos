//! The edge's GraphQL (`POST /graphql`, `edge/graph`): one request in place
//! of a route's own body, with the old routes still beside it. It is merged
//! outside the guard, because each field is carried to its route through the
//! guard. The request itself has a cap, a time and a turn of its own.

mod admit;
pub(super) mod inside;

use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, FromRequest as _, Request, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::Router;
use losos_edge_graph::{BadSchema, EdgeGraph, Signed};
use losos_graph::Asked;
use tokio::sync::Semaphore;

use super::AppState;
use crate::error::ApiError;
use inside::{Inside, Sign};

/// What one request may cost before a route is called.
enum Limit {
    /// A Mesh CI report, the largest input (`ci`), and the request around it.
    BodyBytes = 576 * 1024,
    BodySecs = 5,
    InFlight = 64,
}

/// The endpoint: the schema, and the routes its fields are carried to.
#[derive(Clone)]
pub(super) struct Endpoint {
    state: AppState,
    routes: Router,
    graph: EdgeGraph,
    turns: Arc<Semaphore>,
}

impl Endpoint {
    /// `POST /graphql` over `routes`. Every other method is a 405.
    pub(super) fn router(state: AppState, routes: Router) -> Result<Router, BadSchema> {
        let endpoint = Endpoint {
            state,
            routes,
            graph: EdgeGraph::new()?,
            turns: Arc::new(Semaphore::new(Limit::InFlight as usize)),
        };
        Ok(Router::new()
            .route(EdgeGraph::path(), post(Self::serve))
            .layer(DefaultBodyLimit::max(Limit::BodyBytes as usize))
            .with_state(endpoint))
    }

    async fn serve(State(endpoint): State<Endpoint>, request: Request) -> Response {
        endpoint
            .answer(request)
            .await
            .unwrap_or_else(|refused| *refused)
    }

    /// The caller is known before the query is read, so a stranger learns
    /// nothing of the schema and costs no more than on the old routes.
    async fn answer(&self, request: Request) -> Result<Response, Box<Response>> {
        let kind = request.headers().get(header::CONTENT_TYPE).cloned();
        let Ok(_turn) = self.turns.try_acquire() else {
            self.state.note_shed();
            let words = "busy; retry later";
            return Err(Self::refused(StatusCode::SERVICE_UNAVAILABLE, words).into());
        };
        let body = Self::body(request).await?;
        let stranger = || Box::new(ApiError::Unauthorized.into_response());
        let signed = Signed::of(&body).ok_or_else(stranger)?;
        self.state
            .admit(&signed)
            .await
            .map_err(|refused| Box::new(refused.into_response()))?;
        let kind = kind.as_ref().and_then(|kind| kind.to_str().ok());
        let asked = Asked::from_post(kind, &body).map_err(|fault| {
            let status = StatusCode::from_u16(fault.status()).unwrap_or(StatusCode::BAD_REQUEST);
            Self::refused(status, &fault.to_string())
        })?;
        drop(body);
        let inside = Inside::new(self.routes.clone(), Sign::Box(signed));
        Ok(inside.run(self.graph.schema(), asked).await.into_response())
    }

    async fn body(request: Request) -> Result<Bytes, Box<Response>> {
        let budget = Duration::from_secs(Limit::BodySecs as u64);
        tokio::time::timeout(budget, Bytes::from_request(request, &()))
            .await
            .map_err(|_| Self::refused(StatusCode::GATEWAY_TIMEOUT, "request timed out"))?
            .map_err(|refused| Box::new(refused.into_response()))
    }

    fn refused(status: StatusCode, words: &str) -> Response {
        (status, words.to_string()).into_response()
    }
}
