//! The manage page's GraphQL (`POST /manage/api/graphql`): one request in
//! place of its JSON routes, which stay beside it. The manage key is checked
//! before the query is read, and by each route again.

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, FromRequest as _, Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use losos_edge_graph::{BadSchema, ManageGraph};
use losos_graph::{Asked, Schema};

use super::{
    admins, boxes, fleet, gateway, installs, off, people, plain, unauthorized, AppState, Manage,
};
use crate::server::graph::inside::{Inside, Sign};

/// The JSON routes, and the schema over them.
#[derive(Clone)]
pub(super) struct ManageApi {
    state: AppState,
    routes: Router,
}

/// What one request may take.
enum Limit {
    BodyBytes = 64 * 1024,
}

impl ManageApi {
    /// The schema the key's holder asks.
    pub(super) fn schema() -> Result<Schema, BadSchema> {
        ManageGraph::schema()
    }

    /// The JSON routes, with GraphQL beside them.
    pub(super) fn routes(state: &AppState) -> Router<AppState> {
        let counted = |State(st): State<AppState>, headers: HeaderMap| async move {
            Manage::statistics(&st, &headers)
        };
        let routes = Router::new()
            .route("/manage/api/boxes", get(boxes))
            .route("/manage/api/statistics", get(counted))
            .merge(admins::AdminRoutes::routes())
            .merge(fleet::Fleet::routes())
            .merge(people::PeopleRoutes::routes())
            .merge(installs::NewPcs::routes())
            .merge(gateway::routes());
        let api = ManageApi {
            state: state.clone(),
            routes: routes.clone().with_state(state.clone()),
        };
        let limit = DefaultBodyLimit::max(Limit::BodyBytes as usize);
        let graph = Router::new()
            .route(ManageGraph::path(), post(Self::answer).layer(limit))
            .with_state(api);
        routes.merge(graph)
    }

    async fn answer(State(api): State<ManageApi>, request: Request) -> Response {
        let Some(manage) = api.state.manage.clone() else {
            return off();
        };
        let headers = request.headers();
        if !manage.signed_in(headers) {
            return unauthorized();
        }
        let kind = headers.get(header::CONTENT_TYPE).cloned();
        let sign = Sign::Headers(Self::passed_on(headers));
        let body = match Bytes::from_request(request, &()).await {
            Ok(body) => body,
            Err(refused) => return plain(refused.status(), &refused.body_text()),
        };
        let kind = kind.as_ref().and_then(|kind| kind.to_str().ok());
        match Asked::from_post(kind, &body) {
            Ok(asked) => Inside::new(api.routes, sign)
                .run(&manage.graph, asked)
                .await
                .into_response(),
            Err(refused) => {
                let status = StatusCode::from_u16(refused.status());
                plain(
                    status.unwrap_or(StatusCode::BAD_REQUEST),
                    &refused.to_string(),
                )
            }
        }
    }

    /// The key, which is all the routes read of a caller.
    fn passed_on(headers: &HeaderMap) -> HeaderMap {
        let key = headers.get(header::AUTHORIZATION);
        key.map(|key| (header::AUTHORIZATION, key.clone()))
            .into_iter()
            .collect()
    }
}
