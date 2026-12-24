//! The box's GraphQL API: `backend/graphql/` says which route of this
//! daemon answers each field, and a field's call is that route's, made over
//! loopback as whoever asked. So every section, guest, mute, companion and
//! audit rule holds for a field as it does for its route.

pub(crate) mod body;

use std::time::Duration;

use losos_graph::{Answer, Call, Carried, Carrier, Payload, Schema};
use serde_json::json;

use crate::access::{Hop, RawAnswer, RawCall};

/// The schema compiled into lososd.
pub(crate) struct Graph;

impl Graph {
    /// Reads it, once for each of lososd's HTTP workers.
    /// # Panics
    /// When the files under `backend/graphql/` make no schema, which the
    /// tests below rule out before a build ships.
    pub(crate) fn schema() -> Schema {
        Schema::parse(include_str!(concat!(env!("OUT_DIR"), "/schema.graphql")))
            .unwrap_or_else(|bad| panic!("backend/graphql: {bad}"))
    }
}

/// Carries a field's call to this daemon's own route.
#[derive(Clone)]
pub(crate) struct Loopback {
    pub(crate) port: u16,
    pub(crate) remote: String,
    /// The headers that say who asked, as they came.
    pub(crate) passed: Vec<(String, String)>,
    /// A terminal token's request, which some routes are closed to.
    pub(crate) terminal: bool,
    /// Asked with a GET, which is all a read-only terminal token may send:
    /// its fields reach only GET routes.
    pub(crate) reads: bool,
}

/// How long a field's route may take to answer.
enum Patience {
    /// As long as nginx gives any route: growing a disk or the first start
    /// of Docker takes minutes, and the box carries on after a call is cut.
    Usual = 600,
    /// A model split across boxes thinks for minutes; nginx gives its route
    /// as long (modules/containers.nix).
    Model = 1200,
}

impl Patience {
    fn of(call: &Call) -> Duration {
        let patience = match call.pattern.as_str() {
            "/api/market/llm/chat" => Patience::Model,
            _ => Patience::Usual,
        };
        Duration::from_secs(patience as u64)
    }
}

impl Carrier for Loopback {
    fn carry(&self, call: Call) -> Carried {
        if let Some(refused) = self.refusal(&call) {
            return Box::pin(async move { refused });
        }
        let hop = self.clone();
        Box::pin(async move { hop.fetch(&call).await })
    }
}

impl Loopback {
    /// What the terminal's own call and a GET of the route would be refused:
    /// the inner call no longer shows either.
    fn refusal(&self, call: &Call) -> Option<Answer> {
        let (status, why) = if self.terminal && Hop::kept_from_terminal(&call.target) {
            (403, "a terminal token does not reach this")
        } else if self.reads && call.method != "GET" {
            (405, "a GET reaches only what reads: ask for this with POST")
        } else {
            return None;
        };
        let body = json!({ "error": why });
        Some(Answer { status, body })
    }

    /// Makes the call and reads the answer.
    async fn fetch(&self, call: &Call) -> Answer {
        let (content_type, payload) = match &call.payload {
            Payload::None => (None, Vec::new()),
            Payload::Json(value) => (Some("application/json"), value.to_string().into_bytes()),
            Payload::Text(text) => (Some("text/plain"), text.clone().into_bytes()),
        };
        let hop = Hop {
            port: self.port,
            admin_token: None,
            remote: &self.remote,
            person: None,
            passed: &self.passed,
            terminal: self.terminal,
        };
        let raw = RawCall {
            method: &call.method,
            path: &call.target,
            content_type,
            payload: &payload,
        };
        match hop.send_within(&raw, Patience::of(call)).await {
            Ok(raw) => Loopback::read(&raw),
            Err(error) => {
                tracing::error!(%error, route = %call.pattern, "a GraphQL field's call failed");
                Loopback::failed()
            }
        }
    }

    /// A document or a download is one string, whatever it happens to say.
    fn read(raw: &RawAnswer) -> Answer {
        let document = raw.content_type.as_deref().is_some_and(|kind| {
            kind.starts_with("text/html") || kind == "application/octet-stream"
        });
        let body = if document && raw.status == 200 {
            String::from_utf8_lossy(&raw.body).into()
        } else {
            raw.json_or_text()
        };
        Answer {
            status: raw.status,
            body,
        }
    }

    fn failed() -> Answer {
        Answer {
            status: 502,
            body: json!({ "error": "the call failed on the box" }),
        }
    }
}

#[cfg(test)]
mod tests;
