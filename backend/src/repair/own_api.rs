//! What the box's own pages know of its services, asked over loopback: the
//! `services` plugin decides what counts as broken, for them and for here.

use losos_repair_core::Kind;
use losos_states::State;
use serde_json::Value;

use crate::access::{Hop, RawCall};

/// lososd's own port, and the token it takes.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct OwnApi {
    port: u16,
    token: String,
}

impl OwnApi {
    /// The rows of `GET /api/services`, none when it does not answer.
    pub(super) fn services(&self) -> Vec<Row> {
        let hop = Hop::build()
            .port(self.port)
            .admin_token(Some(self.token.as_str()))
            .remote("127.0.0.1")
            .person(None)
            .passed(&[])
            .terminal(false)
            .done();
        let call = RawCall::build().method("GET").path("/api/services");
        let answer = match hop.send(&call.content_type(None).payload(&[]).done()) {
            Ok(answer) if answer.status() == 200 => answer.into_body(),
            Ok(answer) => {
                tracing::warn!(status = answer.status(), "the services did not answer");
                return Vec::new();
            }
            Err(error) => {
                tracing::warn!(%error, "the services did not answer");
                return Vec::new();
            }
        };
        let doc: Value = serde_json::from_slice(&answer).unwrap_or_default();
        let rows = doc["services"].as_array().map_or_default(Vec::as_slice);
        rows.iter().filter_map(Row::read).collect()
    }
}

/// How one service stands.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(id, name, account, message), copy(kind, state))]
pub(super) struct Row {
    kind: Kind,
    id: String,
    name: String,
    account: String,
    state: State,
    message: Option<String>,
}

impl Row {
    fn read(row: &Value) -> Option<Self> {
        let text = |key: &str| row[key].as_str().map(str::to_string);
        Some(Self {
            kind: Kind::named(row["kind"].as_str()?)?,
            id: text("id")?,
            name: text("name")?,
            account: text("runAs")?,
            state: State::read(row["state"].as_str()?),
            message: text("message"),
        })
    }
}
