//! How a box, or a local edge, calls a route of an edge: over the edge's
//! GraphQL (`edge/graph`) first, and on the old route when the edge has none.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use losos_edge_graph::{Ask, EdgeGraph, Reply, Who};
use reqwest::{header, RequestBuilder, StatusCode};
use serde::de::IgnoredAny;
use serde::Serialize;
use tokio::time::Instant;

use crate::action::Action;
use crate::bounded::{AnswerLimit, BodyFault, BoundedBody};

#[cfg(test)]
mod tests;

/// The caller's HTTP client, with the schema and what is known of the edge.
pub(crate) struct EdgeClient {
    http: reqwest::Client,
    graph: Option<EdgeGraph>,
    /// The edge that had no GraphQL when it was last asked, and when.
    without: Mutex<Option<(String, Instant)>>,
}

/// The route's status and body, whichever way it was called.
#[derive(Debug)]
pub(crate) struct Answered {
    status: StatusCode,
    body: String,
}

/// Why there is no answer of the edge's own.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Unanswered {
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error("the request was led away to {0}")]
    Elsewhere(String),
    #[error("the answer is not the edge's: it is no JSON")]
    NotJson,
    #[error(transparent)]
    Unread(#[from] BodyFault),
}

enum Limit {
    /// How long an edge without GraphQL is not asked for it again. Edges
    /// update at night, so an hour finds the new one soon enough.
    LookAgainSecs = 3600,
}

impl EdgeClient {
    /// Parses the schema, so make one and keep it.
    pub(crate) fn new(http: reqwest::Client) -> EdgeClient {
        let graph = EdgeGraph::new()
            .inspect_err(|fault| {
                tracing::error!(target: Action::Announce.target(), "no GraphQL schema: {fault}");
            })
            .ok();
        EdgeClient {
            http,
            graph,
            without: Mutex::new(None),
        }
    }

    /// The plain client, for the addresses that stay as they are.
    pub(crate) fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// POSTs `body`, which carries `who`'s credentials as the route takes
    /// them, to `path` on the edge at `base`. The old route is called only
    /// when the edge ran nothing, so no call is made twice.
    pub(crate) async fn post(
        &self,
        base: &str,
        path: &str,
        body: &impl Serialize,
        who: Who<'_>,
    ) -> Result<Answered, Unanswered> {
        if let Some(ask) = self.ask(base, path, body, who) {
            if let Some(answered) = self.over_graph(base, path, &ask).await? {
                return Ok(answered);
            }
            self.remember(base);
        }
        let request = self.http.post(format!("{base}{path}")).json(body);
        let answered = self.send(request, Self::limit(path)).await?;
        let empty = answered.body.trim().is_empty();
        if answered.status.is_success() && !empty && !answered.is_json() {
            return Err(Unanswered::NotJson);
        }
        Ok(answered)
    }

    /// The GraphQL request, unless this edge is known to have no GraphQL.
    fn ask(&self, base: &str, path: &str, body: &impl Serialize, who: Who<'_>) -> Option<Ask> {
        if self.lacks_graph(base) {
            return None;
        }
        let body = serde_json::to_value(body).ok()?;
        self.graph.as_ref()?.ask("POST", path, &body, who)
    }

    /// The route's answer out of the edge's GraphQL; `None` when it has none.
    async fn over_graph(
        &self,
        base: &str,
        path: &str,
        ask: &Ask,
    ) -> Result<Option<Answered>, Unanswered> {
        let request = self
            .http
            .post(format!("{base}{}", EdgeGraph::path()))
            .header(header::CONTENT_TYPE, "application/json")
            .body(ask.body().to_string());
        let said = self.send(request, Self::limit(path)).await?;
        if said.status.is_success() && !said.is_json() {
            return Err(Unanswered::NotJson);
        }
        Ok(match ask.read(said.status.as_u16(), &said.body) {
            Reply::NoGraph => None,
            Reply::Answer { status, body } => Some(Answered {
                status: StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_GATEWAY),
                body,
            }),
        })
    }

    /// Sends one request. A redirect may lead to an edge's new address, but
    /// not to another page.
    async fn send(
        &self,
        request: RequestBuilder,
        limit: AnswerLimit,
    ) -> Result<Answered, Unanswered> {
        let request = request.build()?;
        let asked = request.url().clone();
        let response = self.http.execute(request).await?;
        let from = response.url();
        if from.path() != asked.path() {
            let place = from.host_str().unwrap_or_default();
            return Err(Unanswered::Elsewhere(format!("{place}{}", from.path())));
        }
        let status = response.status();
        let body = response.text_within(limit).await?;
        Ok(Answered { status, body })
    }

    /// How much of `path`'s answer is read, whichever way it is asked.
    fn limit(path: &str) -> AnswerLimit {
        match path {
            "/relay" => AnswerLimit::Relay,
            _ => AnswerLimit::Heartbeat,
        }
    }

    fn lacks_graph(&self, base: &str) -> bool {
        let without = self.without.lock().unwrap_or_else(PoisonError::into_inner);
        let hour = Duration::from_secs(Limit::LookAgainSecs as u64);
        without
            .as_ref()
            .is_some_and(|(edge, asked)| edge == base && asked.elapsed() < hour)
    }

    fn remember(&self, base: &str) {
        let mut without = self.without.lock().unwrap_or_else(PoisonError::into_inner);
        *without = Some((base.to_string(), Instant::now()));
    }
}

impl Answered {
    pub(crate) fn status(&self) -> StatusCode {
        self.status
    }

    pub(crate) fn body(&self) -> &str {
        &self.body
    }

    fn is_json(&self) -> bool {
        serde_json::from_str::<IgnoredAny>(&self.body).is_ok()
    }
}
