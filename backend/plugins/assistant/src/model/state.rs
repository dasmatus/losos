//! What is kept of an answer while it is written.

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// Where an ask stands, as the page polls it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(id, status, answer),
    set(status, answer, thinking, repeated, error),
    build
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
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

/// The owner rides in the cache but never to the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit(state), new)]
pub struct Kept {
    owner: String,
    state: State,
}
