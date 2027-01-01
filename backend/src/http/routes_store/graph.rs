//! `/api/graphql`: every JSON route of this daemon as one typed API
//! (`crate::graph`). This only asks who is calling; each field's own route
//! decides what they may do.

use crate::http::gate::Gate;
use crate::http::identity::Identity;
use crate::http::reply::Reply;
use std::time::Instant;

use actix_web::http::{Method, StatusCode};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_graph::{Asked, Refused, Schema};

use crate::graph::body::Body;
use crate::graph::{Graph, Loopback};
use crate::http::Api;

/// The room a request has around the largest body a field's route takes.
enum Room {
    /// Its query, and its other variables.
    Bytes = 256 << 10,
}

impl Room {
    /// The largest request taken.
    fn most() -> usize {
        crate::mail::Limit::SendBytes.value() + Room::Bytes as usize
    }
}

/// The GraphQL route.
pub(in crate::http) struct GraphRoute;

impl GraphRoute {
    pub(in crate::http) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.service(
            web::resource("/api/graphql")
                .app_data(web::Data::new(Graph::schema()))
                .route(web::get().to(GraphRoute::get))
                .route(web::post().to(GraphRoute::post)),
        );
    }

    /// A query in the query string. It only reads, so a read-only terminal
    /// token may ask this way.
    async fn get(api: web::Data<Api>, schema: web::Data<Schema>, req: HttpRequest) -> HttpResponse {
        let asked = || {
            let pairs = url::form_urlencoded::parse(req.query_string().as_bytes()).into_owned();
            Asked::from_pairs(pairs).and_then(Asked::read_only)
        };
        if let Some(refused) = GraphRoute::nobody(&api, &req) {
            return refused;
        }
        GraphRoute::answer(&api, &schema, &req, asked()).await
    }

    /// `{"query", "variables"?, "operationName"?}` as `application/json`,
    /// the type a form on another site cannot send with the cookie.
    async fn post(
        api: web::Data<Api>,
        schema: web::Data<Schema>,
        req: HttpRequest,
        body: web::Payload,
    ) -> HttpResponse {
        if let Some(refused) = GraphRoute::nobody(&api, &req) {
            Body::new(body).discard().await;
            return refused;
        }
        let body = match Body::new(body).read(Room::most()).await {
            Ok(body) => body,
            Err(unread) => return Reply::err(unread.status(), unread.sentence()),
        };
        let kind = req.headers().get("content-type");
        let kind = kind.and_then(|value| value.to_str().ok());
        GraphRoute::answer(&api, &schema, &req, Asked::from_post(kind, &body)).await
    }

    /// Runs what a known caller asked.
    async fn answer(
        api: &Api,
        schema: &Schema,
        req: &HttpRequest,
        asked: Result<Asked, Refused>,
    ) -> HttpResponse {
        let asked = match asked {
            Ok(asked) => asked,
            Err(refused) => return GraphRoute::refused(refused),
        };
        let loopback = GraphRoute::loopback(api, req);
        let response = schema.run(asked, Box::new(loopback)).await;
        HttpResponse::Ok()
            .insert_header(("Cache-Control", "no-store"))
            .json(response)
    }

    fn refused(refused: Refused) -> HttpResponse {
        let status = StatusCode::from_u16(refused.status()).unwrap_or(StatusCode::BAD_REQUEST);
        Reply::err(status, &refused.to_string())
    }

    /// The refusal of a caller this box does not know, or who has to slow
    /// down, as every route answers it. A known one goes on, whatever their
    /// part of the box. The throttle comes first: an address it holds back
    /// must not learn here that its guess was right.
    fn nobody(api: &Api, req: &HttpRequest) -> Option<HttpResponse> {
        let remote = Identity::remote_addr(req);
        let held = api.throttle.check(&remote, Instant::now()).is_err();
        if !held && Identity::identify(api, req).is_some() {
            api.throttle.record_success(&remote);
            return None;
        }
        let writes = req.method() != Method::GET;
        Gate::gate_at(api, req, "/api/graphql", None, writes)
            .err()
            .map(|refused| *refused)
    }

    /// The way to the fields' routes, as the same caller.
    fn loopback(api: &Api, req: &HttpRequest) -> Loopback {
        Loopback::build()
            .port(api.port)
            .remote(Identity::remote_addr(req))
            .passed(GraphRoute::passed(req))
            .terminal(req.headers().contains_key("x-losos-terminal"))
            .reads(req.method() == Method::GET)
            .done()
    }

    /// The headers a field's route reads: who calls, what they confirmed and
    /// their language. The host goes on as the forwarded one, since the inner
    /// call has its own. An empty header is none, as `identify` reads it.
    fn passed(req: &HttpRequest) -> Vec<(String, String)> {
        let header = |name: &str| {
            let value = req.headers().get(name)?.to_str().ok()?.trim();
            (!value.is_empty()).then(|| value.to_string())
        };
        let host = header("x-forwarded-host").or_else(|| header("host"));
        [
            "authorization",
            "remote-user",
            "x-losos-as",
            "x-losos-via-edge",
            "x-losos-edge",
            "x-losos-edge-by",
            "x-losos-confirm",
            "accept-language",
        ]
        .into_iter()
        .filter_map(|name| Some((name.to_string(), header(name)?)))
        .chain(host.map(|host| ("x-forwarded-host".to_string(), host)))
        .collect()
    }
}

#[cfg(test)]
mod body_tests;
#[cfg(test)]
mod edge_tests;
#[cfg(test)]
pub(in crate::http) mod test_box;
