//! Takes a GraphQL field to its route inside this process: the same axum
//! router the route is served from, so its limits, its time budget and its
//! sign-in are the ones every caller gets.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::{header, HeaderMap, HeaderValue, Method, Request, StatusCode};
use axum::Router;
use losos_edge_graph::Signed;
use losos_graph::{Answer, Asked, Call, Carried, Carrier, Payload, Schema};
use serde_json::{json, Value};
use tokio::sync::Semaphore;
use tower::ServiceExt as _;

/// How a route learns who calls it.
#[derive(Clone)]
pub(in crate::server) enum Sign {
    /// A box's name and token, put into the body where its routes read them.
    Box(Signed),
    /// The caller's own headers, for routes that read a key there.
    Headers(HeaderMap),
}

/// One request's way to the routes.
#[derive(Clone)]
pub(in crate::server) struct Inside {
    routes: Router,
    sign: Sign,
    called: Arc<AtomicUsize>,
    turn: Arc<Semaphore>,
}

/// What one request may take of the edge.
enum Limit {
    /// Routes one request may call.
    Calls = 8,
    /// Routes one request may hold at once, as a box on the old routes.
    Together = 1,
    /// The largest answer of one route, which is Mesh CI's: four logs of
    /// 1 MiB whose bytes JSON may spell as six. A box reads as much.
    AnswerBytes = 34 * 1024 * 1024,
}

impl Inside {
    pub(in crate::server) fn new(routes: Router, sign: Sign) -> Inside {
        Inside {
            routes,
            sign,
            called: Arc::default(),
            turn: Arc::new(Semaphore::new(Limit::Together as usize)),
        }
    }

    /// Runs `asked`. The status is 400 when the request was refused before
    /// any route was called, which tells a box that nothing was done.
    pub(in crate::server) async fn run(
        self,
        schema: &Schema,
        asked: Asked,
    ) -> (StatusCode, HeaderMap, String) {
        let called = Arc::clone(&self.called);
        let said = schema.run(asked, Box::new(self)).await;
        let ran = called.load(Ordering::Relaxed) > 0;
        let status = if said.errors.is_empty() || ran {
            StatusCode::OK
        } else {
            StatusCode::BAD_REQUEST
        };
        let Ok(said) = serde_json::to_string(&said) else {
            let failed = StatusCode::INTERNAL_SERVER_ERROR;
            return (failed, HeaderMap::new(), String::new());
        };
        let mut headers = HeaderMap::new();
        let json = HeaderValue::from_static("application/json");
        headers.insert(header::CONTENT_TYPE, json);
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        (status, headers, said)
    }

    fn request(&self, call: Call) -> Option<Request<Body>> {
        let method = Method::from_bytes(call.method.as_bytes()).ok()?;
        let mut request = Request::builder().method(&method).uri(call.target);
        let mut body = match call.payload {
            Payload::None => json!({}),
            Payload::Json(value) => value,
            Payload::Text(_) => return None,
        };
        match &self.sign {
            Sign::Box(signed) => {
                body["appliance_id"] = json!(signed.appliance_id());
                body["token"] = json!(signed.token());
            }
            Sign::Headers(headers) => request.headers_mut()?.extend(headers.clone()),
        }
        if method == Method::GET {
            return request.body(Body::empty()).ok();
        }
        request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .ok()
    }

    async fn fetch(self, call: Call) -> Answer {
        let Ok(_turn) = self.turn.acquire().await else {
            return Self::failed(StatusCode::SERVICE_UNAVAILABLE, "the edge is stopping");
        };
        let Some(request) = self.request(call) else {
            return Self::failed(StatusCode::BAD_REQUEST, "that does not fit in a request");
        };
        let Ok(response) = self.routes.oneshot(request).await;
        let status = response.status();
        let Ok(body) = to_bytes(response.into_body(), Limit::AnswerBytes as usize).await else {
            return Self::failed(StatusCode::BAD_GATEWAY, "the answer is too large");
        };
        if status.is_success() {
            let body = if body.is_empty() {
                json!(true)
            } else {
                serde_json::from_slice(&body).unwrap_or(Value::Null)
            };
            return Answer {
                status: status.as_u16(),
                body,
            };
        }
        match serde_json::from_slice(&body) {
            Ok(Value::Object(said)) => Answer {
                status: status.as_u16(),
                body: Value::Object(said),
            },
            _ => Self::failed(status, &String::from_utf8_lossy(&body)),
        }
    }

    fn failed(status: StatusCode, words: &str) -> Answer {
        Answer {
            status: status.as_u16(),
            body: json!({ "error": words }),
        }
    }
}

impl Carrier for Inside {
    fn carry(&self, call: Call) -> Carried {
        if self.called.fetch_add(1, Ordering::Relaxed) >= Limit::Calls as usize {
            let refused = Self::failed(StatusCode::TOO_MANY_REQUESTS, "too many fields at once");
            return Box::pin(async move { refused });
        }
        Box::pin(self.clone().fetch(call))
    }
}

#[cfg(test)]
mod tests;
