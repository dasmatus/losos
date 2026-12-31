//! What is kept of an answer while it is written.

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// A place in the handbook the model read, for the person to open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(new)]
pub struct Place {
    title: String,
    href: String,
}

/// Where an ask stands, as the page polls it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(id, status, answer),
    set(status, answer, thinking, repeated, error, pages)
)]
#[serde(rename_all = "camelCase")]
pub struct State {
    id: String,
    /// `queued`, `running`, `done`, `failed` or `stopped`.
    #[serde(rename = "state")]
    status: losos_states::State,
    answer: String,
    cut: bool,
    /// The model is still reasoning before it answers.
    #[serde(default)]
    thinking: bool,
    /// The answer began to repeat itself and was cut there.
    #[serde(default)]
    repeated: bool,
    /// What the model read of the box's handbook, the best place first.
    #[serde(default)]
    pages: Vec<Place>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

impl State {
    /// An ask nothing has been done for yet.
    #[must_use]
    pub fn queued(id: String, cut: bool) -> Self {
        Self {
            id,
            status: losos_states::State::Queued,
            answer: String::new(),
            cut,
            thinking: false,
            repeated: false,
            pages: Vec::new(),
            error: None,
        }
    }
}

/// The owner rides in the cache but never to the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit(state), new)]
pub struct Kept {
    owner: String,
    state: State,
}
