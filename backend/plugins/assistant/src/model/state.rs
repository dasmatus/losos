//! What is kept of an answer while it is written.

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// Where an ask stands, as the page polls it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub id: String,
    /// `queued`, `running`, `done`, `failed` or `stopped`.
    pub state: losos_states::State,
    pub answer: String,
    pub cut: bool,
    /// The model is still reasoning before it answers.
    #[serde(default)]
    pub thinking: bool,
    /// The answer began to repeat itself and was cut there.
    #[serde(default)]
    pub repeated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// The owner rides in the cache but never to the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub owner: String,
    pub state: State,
}
