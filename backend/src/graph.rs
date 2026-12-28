//! The box's GraphQL API: `backend/graphql/` says which route of this
//! daemon answers each field, and a field's call is that route's, made over
//! loopback as whoever asked. So every section, guest, mute, companion and
//! audit rule holds for a field as it does for its route.

pub(crate) mod body;

use std::io::ErrorKind;

use losos_graph::{Answer, Call, Carried, Carrier, Payload, Schema};
use serde_json::json;

use crate::access::{Hop, RawAnswer, RawCall};
use crate::graph_text::GraphText;
use crate::patience::Patience;

/// The schema compiled into lososd.
pub(crate) struct Graph;

impl Graph {
    /// Reads it, once for each of lososd's HTTP workers.
    /// # Panics
    /// When the files under `backend/graphql/` make no schema, which the
    /// tests below rule out before a build ships.
    pub(crate) fn schema() -> Schema {
        Schema::parse(GraphText::whole()).unwrap_or_else(|bad| panic!("backend/graphql: {bad}"))
    }
}

/// Carries a field's call to this daemon's own route.
#[derive(Clone, losos_fields::Fields)]
#[fields(build)]
pub(crate) struct Loopback {
    port: u16,
    remote: String,
    /// The headers that say who asked, as they came.
    passed: Vec<(String, String)>,
    /// A terminal token's request, which some routes are closed to.
    terminal: bool,
    /// Asked with a GET, which is all a read-only terminal token may send:
    /// its fields reach only GET routes.
    reads: bool,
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
        let (status, why) = if self.terminal && Hop::kept_from_terminal(call.target()) {
            (403, "a terminal token does not reach this")
        } else if self.reads && call.method() != "GET" {
            (405, "a GET reaches only what reads: ask for this with POST")
        } else {
            return None;
        };
        let body = json!({ "error": why });
        Some(Answer::new(status, body))
    }

    /// Makes the call and reads the answer.
    async fn fetch(&self, call: &Call) -> Answer {
        let (content_type, payload) = match call.payload() {
            Payload::None => (None, Vec::new()),
            Payload::Json(value) => (Some("application/json"), value.to_string().into_bytes()),
            Payload::Text(text) => (Some("text/plain"), text.clone().into_bytes()),
        };
        let hop = Hop::build()
            .port(self.port)
            .admin_token(None)
            .remote(&self.remote)
            .person(None)
            .passed(&self.passed)
            .terminal(self.terminal)
            .done();
        let raw = RawCall::build()
            .method(call.method())
            .path(call.target())
            .content_type(content_type)
            .payload(&payload)
            .done();
        let patience = Patience::of(call.pattern()).limit();
        match hop.send_within(&raw, patience).await {
            Ok(raw) => Loopback::read(&raw),
            Err(error) => {
                tracing::error!(%error, route = %call.pattern(), "a GraphQL field's call failed");
                Loopback::failed(call.method(), error.kind())
            }
        }
    }

    /// A document or a download is one string, whatever it happens to say.
    fn read(raw: &RawAnswer) -> Answer {
        let document = raw.content_type().as_deref().is_some_and(|kind| {
            kind.starts_with("text/html") || kind == "application/octet-stream"
        });
        let body = if document && raw.status() == 200 {
            String::from_utf8_lossy(raw.body()).into()
        } else {
            raw.json_or_text()
        };
        Answer::new(raw.status(), body)
    }

    /// No answer. A write nobody waited out may still have been made.
    fn failed(method: &str, kind: ErrorKind) -> Answer {
        let why = if method != "GET" && kind == ErrorKind::TimedOut {
            "the call took too long on the box and its outcome is unknown: \
             check before trying again"
        } else {
            "the call failed on the box"
        };
        let body = json!({ "error": why });
        Answer::new(502, body)
    }
}

#[cfg(test)]
mod tests;
