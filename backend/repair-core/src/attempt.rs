//! One attempt at repairing one service, as the pages show it.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use losos_states::State;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::Kind;

/// Its state is `running`, `done` (the service works again), `failed` (it
/// does not, and has its old settings back), `skipped` (a person has to do
/// it), `refused` (OpenCode was not asked or not followed) or `waiting`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(id, name, mark, at, cause, code),
    copy(state, looked),
    set(cause, changes, sources, model, looked)
)]
pub struct Attempt {
    kind: String,
    id: String,
    name: String,
    /// Unix seconds.
    at: u64,
    /// Started by a person, not by the box.
    by_hand: bool,
    /// The settings and the failure it was about, hashed. The box does not
    /// try the same thing twice by itself.
    #[serde(default)]
    mark: String,
    state: State,
    /// Why it ended as it did, for the pages to translate.
    #[serde(default)]
    code: String,
    /// The image the reason is about.
    #[serde(default)]
    image: Option<String>,
    /// Whether the project's own Compose file was looked for.
    #[serde(default)]
    looked: bool,
    #[serde(default)]
    model: String,
    #[serde(default)]
    cause: String,
    #[serde(default)]
    changes: Vec<Value>,
    #[serde(default)]
    sources: Vec<String>,
}

impl Attempt {
    #[must_use]
    pub fn new(kind: Kind, id: &str, name: &str, now: u64, by_hand: bool) -> Self {
        Self {
            kind: kind.as_str().to_owned(),
            id: id.to_owned(),
            name: name.to_owned(),
            at: now,
            by_hand,
            mark: String::new(),
            state: State::Running,
            code: String::new(),
            image: None,
            looked: false,
            model: String::new(),
            cause: String::new(),
            changes: Vec::new(),
            sources: Vec::new(),
        }
    }

    #[must_use]
    pub fn marked(mut self, mark: String) -> Self {
        self.mark = mark;
        self
    }

    /// End it: `code` says why.
    pub fn end(&mut self, state: State, code: &str, image: Option<&str>) {
        self.state = state;
        code.clone_into(&mut self.code);
        self.image = image.map(ToOwned::to_owned);
    }

    #[must_use]
    pub fn is_of(&self, kind: Kind, id: &str) -> bool {
        self.kind == kind.as_str() && self.id == id
    }

    /// Whether it ended for want of an answer, from a registry or a model.
    pub(crate) fn may_pass(&self) -> bool {
        self.state == State::Waiting || matches!(self.code.as_str(), "unproven" | "interrupted")
    }

    /// Whether the project's own file was tried and did not help, which
    /// leaves the models to ask.
    pub(crate) fn is_for_models(&self) -> bool {
        self.code == "projectNoHelp"
    }

    /// Whether a model was asked.
    #[must_use]
    pub fn asked(&self) -> bool {
        !self.model.is_empty()
    }

    #[must_use]
    pub fn view(&self) -> Value {
        json!({
            "kind": self.kind,
            "id": self.id,
            "name": self.name,
            "at": self.at,
            "byHand": self.by_hand,
            "state": self.state,
            "code": self.code,
            "image": self.image,
            "model": self.model,
            "cause": self.cause,
            "changes": self.changes,
            "sources": self.sources,
        })
    }
}
