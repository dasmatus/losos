//! The functions a turn offers the model.

use losos_ai_core::tag::model::{Function, McpTool};
use serde_json::Value;

use super::Unsloth;

impl Unsloth {
    /// The native tools the model may ask for, against one registry, so a turn
    /// can use the same allowlist it will dispatch from: the box's own graded
    /// search, one function per tool of each enabled registered MCP, and the
    /// read-only views. One MCP's bad `tools/list` costs only that MCP its
    /// tools; it never fails the turn.
    pub fn tools_for(registry: &crate::tag::mcps::Registry) -> Vec<Value> {
        let mut out = vec![Function::Search.definition()];
        for entry in registry.entries().iter().filter(|entry| entry.enabled()) {
            match crate::tag::mcps::list_tools(entry) {
                Ok(list) => out.extend(
                    list.iter()
                        .filter_map(|tool| McpTool::definition(entry.slug(), tool)),
                ),
                Err(why) => {
                    tracing::warn!(mcp = %entry.slug(), error = %why, "an MCP listed no tools");
                }
            }
        }
        out.extend(Function::read_only().map(Function::definition));
        out
    }
}
