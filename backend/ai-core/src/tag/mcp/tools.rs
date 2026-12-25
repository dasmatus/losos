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
            "name": PlainText(name).bounded(128),
            "description": PlainText(description.unwrap_or("")).bounded(1_000),
            "inputSchema": schema.cloned().unwrap_or_else(|| json!({})),
        }))
    }
}

/// One tool to call.
#[derive(Debug, Clone, Copy)]
pub struct ToolAsk<'a> {
    pub name: &'a str,
    pub arguments: &'a Value,
}

impl ToolAsk<'_> {
    /// The parameters of `tools/call`.
    /// # Errors
    /// When no tool is called that, or its arguments are no object.
    pub fn params(self) -> Result<Value, String> {
        if self.name.is_empty()
            || self.name.chars().count() > 128
            || PlainText(self.name).has_control()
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
                text.push_str(&PlainText(part).bounded(most));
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
mod tests {
    use super::*;

    #[test]
    fn a_list_keeps_only_named_tools_and_plain_text() {
        let answer = json!({ "tools": [
            { "name": "echo", "description": "Say\u{7} it", "inputSchema": { "type": "object" } },
            { "name": "", "description": "nameless" },
            { "name": "bare", "inputSchema": 7 },
        ] });
        let tools = ToolList::read(&answer).unwrap();
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[0]["description"], "Say it");
        assert_eq!(tools[1]["inputSchema"], json!({}));
        assert!(ToolList::read(&json!({})).is_err());
    }

    #[test]
    fn a_call_takes_an_object_or_nothing() {
        let params = |name, arguments: Value| {
            ToolAsk {
                name,
                arguments: &arguments,
            }
            .params()
        };
        let empty = json!({ "name": "echo", "arguments": {} });
        assert_eq!(params("echo", Value::Null), Ok(empty));
        assert!(params("echo", json!([1])).is_err());
        assert!(params("", json!({})).is_err());
        assert!(params("a\nb", json!({})).is_err());
    }

    #[test]
    fn only_text_is_taken_and_an_error_is_none() {
        let content = json!([
            { "type": "image", "data": "x" },
            { "type": "text", "text": "po" },
            { "type": "text", "text": "ng" },
        ]);
        let answer = |failed: bool, content: Value| {
            ToolAnswer::text(&json!({ "content": content, "isError": failed }))
        };
        assert_eq!(answer(false, content.clone()), Ok("pong".into()));
        assert!(answer(true, content).is_err());
        assert!(answer(false, json!([])).is_err());
        assert!(ToolAnswer::text(&json!({})).is_err());
        let long = json!([{ "type": "text", "text": "x".repeat(9_000) }]);
        assert_eq!(answer(false, long).unwrap().len(), 8_000);
    }
}
