//! One call of an edge's route, by `curl`: over the edge's GraphQL when it
//! has one, else on the route itself. The route is called only when the
//! edge says it ran nothing ([`Reply::NoGraph`]). After a timeout, a broken
//! connection or any answer it is not, because the edge may have done the
//! work, and an order or a payment must not be sent twice.

use curl::{Answer, Sent};
use losos_edge_graph::{Ask, EdgeGraph, Reply, Who};
use serde_json::{json, Value};
use std::path::Path;

mod curl;
#[cfg(test)]
pub(crate) mod fake_curl;
#[cfg(test)]
mod ops;
#[cfg(test)]
pub(crate) mod recorder;
#[cfg(test)]
mod tests;

/// The edge, this box's name on it, and how long and how much to read.
pub(crate) struct EdgeCall<'a> {
    curl: &'a Path,
    /// The registrar's address.
    url: &'a str,
    who: Who<'a>,
    schemes: Schemes,
    /// The TLS key the edge must hold, base64 of its SHA-256.
    pin: Option<&'a str>,
    /// For one request. An edge without GraphQL says so at once, so the
    /// second request gets all of it again.
    timeout_secs: u64,
    max_reply: usize,
}

/// What curl may speak to the edge.
#[derive(Clone, Copy)]
enum Schemes {
    Https,
    /// An edge on the LAN may have no certificate.
    HttpsOrHttp,
}

impl<'a> EdgeCall<'a> {
    /// The edge at `url`, whose certificate is not checked against a key.
    pub(crate) fn new(curl: &'a Path, url: &'a str, who: Who<'a>) -> EdgeCall<'a> {
        EdgeCall {
            curl,
            url,
            who,
            schemes: Schemes::HttpsOrHttp,
            pin: None,
            timeout_secs: 15,
            max_reply: 64 * 1024,
        }
    }

    /// Https alone, and only with this TLS key.
    pub(crate) fn pinned(self, pin: &'a str) -> EdgeCall<'a> {
        EdgeCall {
            schemes: Schemes::Https,
            pin: Some(pin),
            ..self
        }
    }

    pub(crate) fn within(self, timeout_secs: u64) -> EdgeCall<'a> {
        EdgeCall {
            timeout_secs,
            ..self
        }
    }

    pub(crate) fn at_most(self, max_reply: usize) -> EdgeCall<'a> {
        EdgeCall { max_reply, ..self }
    }

    /// The route's answer to `body`, `None` for a GET. GraphQL always gets
    /// the credentials; the route itself gets them only within a `body`.
    /// # Errors
    /// When curl gets no answer, or one that is too long.
    pub(crate) fn run(
        &self,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> anyhow::Result<Answer> {
        if let Some(ask) = self.ask(method, path, body.as_ref()) {
            let said = self.send(&self.to_graph(&ask))?;
            if let Some(answer) = Self::read(&ask, &said) {
                return Ok(answer);
            }
        }
        self.send(&self.to_route(method, path, body))
    }

    /// [`EdgeCall::run`] on tokio: dropping it stops curl.
    /// # Errors
    /// As [`EdgeCall::run`].
    pub(crate) async fn run_async(
        &self,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> anyhow::Result<Answer> {
        if let Some(ask) = self.ask(method, path, body.as_ref()) {
            let said = self.send_async(&self.to_graph(&ask)).await?;
            if let Some(answer) = Self::read(&ask, &said) {
                return Ok(answer);
            }
        }
        self.send_async(&self.to_route(method, path, body)).await
    }

    fn ask(&self, method: &str, path: &str, body: Option<&Value>) -> Option<Ask> {
        let graph = EdgeGraph::new().ok()?;
        graph.ask(method, path, body.unwrap_or(&Value::Null), self.who)
    }

    /// The route's answer in the edge's GraphQL one, or `None` when the edge
    /// ran nothing.
    fn read(ask: &Ask, (status, said): &Answer) -> Option<Answer> {
        match ask.read(*status, &String::from_utf8_lossy(said)) {
            Reply::NoGraph => None,
            Reply::Answer { status, body } => Some((status, body.into_bytes())),
        }
    }

    /// GraphQL adds an envelope and a null for each key the route leaves
    /// out, so its answer may be a quarter longer.
    fn to_graph(&self, ask: &Ask) -> Sent {
        Sent::new(
            "POST",
            self.address(EdgeGraph::path()),
            Some(ask.body().to_string()),
            self.max_reply + self.max_reply / 4,
        )
    }

    fn to_route(&self, method: &str, path: &str, body: Option<Value>) -> Sent {
        let signed = body.map(|mut fields| {
            fields["appliance_id"] = json!(self.who.appliance_id());
            fields["token"] = json!(self.who.token());
            fields.to_string()
        });
        Sent::new(method, self.address(path), signed, self.max_reply)
    }

    fn address(&self, path: &str) -> String {
        format!("{}{path}", self.url.trim_end_matches('/'))
    }
}
