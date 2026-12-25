//! `/api/logs/graphql`: the journal as GraphQL (`logs.graphql`), behind the
//! reader's own sign-in, so it answers while lososd does not.

use super::server::Reader;
use crate::graph_http::Endpoint;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_graph::{Answer, BadSchema, Call, Carried, Carrier, Schema};
use losos_logs::{Access, Gate, Reply, Request};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::Semaphore;

/// The schema, and how many fields may read the journal at once.
pub struct Api {
    schema: Schema,
    scans: Arc<Semaphore>,
}

/// Journal reads at once, over all requests: one request can hold 32.
enum Scans {
    Together = 2,
}

/// Carries a field to the log reader as whoever asked.
pub struct Graph {
    reader: web::Data<Reader>,
    headers: Vec<(String, String)>,
}

impl Graph {
    /// The schema, for [`Reader::graph`].
    /// # Errors
    /// When `logs.graphql` is no schema.
    pub fn schema() -> Result<Api, BadSchema> {
        Ok(Api {
            schema: Schema::parse(include_str!("logs.graphql"))?,
            scans: Arc::new(Semaphore::new(Scans::Together as usize)),
        })
    }

    /// POST and GET `/api/logs/graphql`.
    pub(super) async fn serve(
        reader: web::Data<Reader>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let headers = Reader::headers_of(&req);
        let graph = Graph { reader, headers };
        if graph.reader.logs().gate().access(&graph.request("")) == Access::Nobody {
            return Endpoint::refusal(StatusCode::UNAUTHORIZED, "signIn");
        }
        let asked = match Endpoint::asked(&req, &body) {
            Ok(asked) => asked,
            Err(why) => return Endpoint::refused(why),
        };
        let schema = graph.reader.graph().schema.clone();
        Endpoint::answer(&schema, asked, Box::new(graph)).await
    }

    /// The caller's own request, asking for `query`.
    fn request(&self, query: &str) -> Request {
        self.headers
            .iter()
            .fold(Request::new(query), |request, (name, value)| {
                request.with_header(name, value)
            })
    }

    fn read(reply: &Reply) -> Answer {
        Answer {
            status: reply.status,
            body: serde_json::from_str(&reply.body).unwrap_or(Value::Null),
        }
    }
}

impl Carrier for Graph {
    fn carry(&self, call: Call) -> Carried {
        let query = call.target.split_once('?').map_or("", |(_, query)| query);
        let (reader, request) = (self.reader.clone(), self.request(query));
        Box::pin(async move {
            // Never closed, so a turn always comes.
            let turn = reader.graph().scans.clone().acquire_owned().await.ok();
            // journalctl runs in here, so not on the server's own thread. The
            // turn goes along: a caller who hangs up does not stop it.
            let read = move || {
                let lines = reader.logs().lines(&request);
                drop(turn);
                lines
            };
            let lines = web::block(read).await;
            lines.map_or_else(
                |busy| Answer {
                    status: 503,
                    body: json!({ "error": busy.to_string() }),
                },
                |reply| Graph::read(&reply),
            )
        })
    }
}

#[cfg(test)]
mod tests;
