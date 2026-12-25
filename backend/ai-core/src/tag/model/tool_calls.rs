//! The native tool calls a model streams in pieces, put back together. The
//! model says which call a piece belongs to, so how many there may be is
//! decided here before any is made room for.

use alloc::string::{String, ToString};

use serde_json::Value;

use super::{Reply, ToolCall};

impl Reply {
    /// The most tools one round may call.
    fn most_tool_calls() -> usize {
        16
    }

    /// Fold streamed pieces into whole calls, by index.
    pub(super) fn merge_tool_calls(&mut self, calls: &[Value]) -> Result<(), String> {
        for call in calls {
            let index = usize::try_from(call["index"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX);
            if index >= Self::most_tool_calls() {
                return Err("the box's model called too many tools at once".into());
            }
            if self.tool_calls().len() <= index {
                self.tool_calls_mut().resize(index + 1, ToolCall::default());
            }
            let slot = &mut self.tool_calls_mut()[index];
            let piece = |said: &Value| said.as_str().unwrap_or_default().to_string();
            slot.id_mut().push_str(&piece(&call["id"]));
            slot.name_mut().push_str(&piece(&call["function"]["name"]));
            slot.arguments_mut()
                .push_str(&piece(&call["function"]["arguments"]));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
