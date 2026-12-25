//! The rights a turn's tool calls run with. The assistant is the allowlist
//! of MCP servers, and the clearance grades what a search may read. A no-go
//! verb is refused before anything is started.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_visibility::Visibility;
use serde_json::{json, Value};

use super::mcp::{McpEntry, Registry};
use super::model::{Function, McpTool, ToolCall};
use super::{Assistant, NoGo, PlainText};

/// Whose tool calls these are, and what the box has registered.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Rights<'a> {
    assistant: Option<&'a Assistant>,
    clearance: Visibility,
    registry: &'a Registry,
}

/// A tool call that may run, with its arguments read.
#[derive(Debug, PartialEq, Eq)]
pub enum ToolRun<'a> {
    /// One of the box's own.
    Own(Function, Value),
    /// A registered MCP server's.
    Mcp {
        entry: &'a McpEntry,
        tool: String,
        arguments: Value,
    },
}

impl<'a> Rights<'a> {
    /// Whether this function may be advertised. The box's own always may;
    /// an MCP's needs a grant and a clearance above public, since its
    /// output cannot be graded afterwards.
    #[must_use]
    pub fn offers(&self, function: &Value) -> bool {
        let Some(name) = function.pointer("/function/name").and_then(Value::as_str) else {
            return false;
        };
        let Some(called) = McpTool::named(name) else {
            return true;
        };
        self.clearance != Visibility::Public
            && self
                .assistant
                .is_some_and(|one| one.enabled() && self.is_granted(one, called.slug()))
    }

    /// Whether the assistant may use the MCP `slug`: it names it, or a
    /// store add-on was installed into it (or into the whole box).
    fn is_granted(&self, assistant: &Assistant, slug: &str) -> bool {
        assistant.mcps().iter().any(|named| named == slug)
            || self
                .registry
                .find(slug)
                .is_some_and(|entry| entry.grants(assistant.slug()))
    }

    /// What a model's call comes to.
    /// # Errors
    /// Why it may not run; the model is told.
    pub fn allow(&self, call: &ToolCall) -> Result<ToolRun<'a>, String> {
        let arguments: Value = serde_json::from_str(call.arguments()).unwrap_or_else(|_| json!({}));
        if !arguments.is_object() {
            return Err("the tool arguments are not an object".into());
        }
        let path = ["path", "ref", "file", "uri"]
            .iter()
            .find_map(|key| arguments.get(*key).and_then(Value::as_str));
        if let Some(no_go) = NoGo::covering(call.name(), path) {
            return Err(no_go.text().to_string());
        }
        if let Some(own) = Function::named(call.name()) {
            return Ok(ToolRun::Own(own, arguments));
        }
        let Some((slug, tool)) = McpTool::named(call.name()).map(McpTool::into_parts) else {
            return Err(format!("no tool is called {}", call.name()));
        };
        let Some(entry) = self.registry.find(&slug) else {
            return Err(format!("no enabled MCP is called {slug}"));
        };
        let Some(assistant) = self.assistant else {
            return Err("only an assistant may call an MCP".into());
        };
        if !assistant.enabled() || !self.is_granted(assistant, &slug) {
            return Err(format!("{slug} is not granted to this assistant"));
        }
        // An MCP's result has no area grading it. A bot that reads only
        // public data must not receive such ungraded material.
        if self.clearance == Visibility::Public {
            return Err("an MCP tool is above this assistant's clearance".into());
        }
        Ok(ToolRun::Mcp {
            entry,
            tool,
            arguments,
        })
    }

    /// The words a search tool's arguments ask for.
    /// # Errors
    /// When they ask for nothing.
    pub fn search_terms(arguments: &Value) -> Result<Vec<String>, String> {
        let query = arguments.get("query").and_then(Value::as_str).unwrap_or("");
        if query.trim().is_empty() {
            return Err("a search needs a query".into());
        }
        Ok(query
            .split_whitespace()
            .take(8)
            .map(|word| PlainText::new(word).bounded(128))
            .collect())
    }
}

#[cfg(test)]
mod tests;
