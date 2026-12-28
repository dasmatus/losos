//! `tools/list` and `tools/call`: what is asked, and what of an untrusted
//! server's answer reaches the model.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{json, Value};

use super::super::PlainText;
use super::McpLimit;

/// The tools a server advertises.
pub struct ToolList;

impl ToolList {
    /// The `{name, description, inputSchema}` of each, bounded.
    /// # Errors
    /// When the answer lists none.
    pub fn read(answer: &Value) -> Result<Vec<Value>, String> {
        let tools = answer
            .get("tools")
            .and_then(Value::as_array)
            .ok_or_else(|| "the MCP listed no tools".to_string())?;
        Ok(tools.iter().take(64).filter_map(Self::tool).collect())
    }

    fn tool(tool: &Value) -> Option<Value> {
        let name = tool.get("name")?.as_str()?;
        if name.is_empty() || name.chars().count() > 128 {
            return None;
        }
        let description = tool.get("description").and_then(Value::as_str);
        let schema = tool.get("inputSchema").filter(|schema| schema.is_object());
        Some(json!({
            "name": PlainText::new(name).bounded(128),
            "description": PlainText::new(description.unwrap_or("")).bounded(1_000),
            "inputSchema": schema.cloned().unwrap_or_else(|| json!({})),
        }))
    }
}

/// One tool to call.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct ToolAsk<'a> {
    name: &'a str,
    arguments: &'a Value,
}

impl ToolAsk<'_> {
    /// The parameters of `tools/call`.
    /// # Errors
    /// When no tool is called that, or its arguments are no object.
    pub fn params(self) -> Result<Value, String> {
        if self.name.is_empty()
            || self.name.chars().count() > 128
            || PlainText::new(self.name).has_control()
        {
            return Err("no such MCP tool".into());
        }
        let arguments = match self.arguments {
            Value::Object(_) => self.arguments.clone(),
            Value::Null => json!({}),
            _ => return Err("the tool arguments are not an object".into()),
        };
        Ok(json!({ "name": self.name, "arguments": arguments }))
    }
}

/// What a tool answered.
pub struct ToolAnswer;

impl ToolAnswer {
    /// Its text, bounded. `isError` is an error to the caller, not a result
    /// to show the model as fact.
    /// # Errors
    /// When the tool failed or said nothing.
    pub fn text(answer: &Value) -> Result<String, String> {
        if answer.get("isError") == Some(&Value::Bool(true)) {
            return Err("the MCP tool failed".into());
        }
        let content = answer
            .get("content")
            .and_then(Value::as_array)
            .ok_or_else(|| "the MCP tool answered nothing".to_string())?;
        let most = McpLimit::ToolTextChars.count();
        let mut text = String::new();
        for item in content.iter().take(16) {
            if item.get("type").and_then(Value::as_str) != Some("text") {
                continue;
            }
            if let Some(part) = item.get("text").and_then(Value::as_str) {
                text.push_str(&PlainText::new(part).bounded(most));
                if text.chars().count() >= most {
                    break;
                }
            }
        }
        if text.trim().is_empty() {
            return Err("the MCP tool answered no text".into());
        }
        Ok(text)
    }
}

#[cfg(test)]
mod tests;
