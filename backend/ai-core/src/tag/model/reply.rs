//! What the model answered.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// One native tool call the model emitted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit, build)]
pub struct ToolCall {
    id: String,
    name: String,
    /// Raw JSON arguments string, as the model wrote it.
    arguments: String,
}

/// What one streamed turn produced: the final answer, the thinking trace
/// (empty when the model emits none), and any native tool calls.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get,
    set(answer, used_tools),
    edit(answer, thinking, tool_calls),
    with(answer, thinking, tool_calls),
    take(answer),
    build
)]
pub struct Reply {
    answer: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    thinking: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tool_calls: Vec<ToolCall>,
    /// Whether a tool ran on the way to the answer.
    #[serde(default)]
    used_tools: bool,
}
