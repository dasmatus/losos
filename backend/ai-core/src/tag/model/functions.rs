//! The functions a model may call, as `OpenAI` definitions: the box's own,
//! and one for each tool of a registered MCP server, namespaced
//! `mcp__<slug>__<tool>` so two servers cannot collide.

use alloc::format;
use alloc::string::{String, ToString};

use serde_json::{json, Value};

use super::super::{PlainText, Slug};

/// The box's own functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Function {
    /// The graded search over the box.
    Search,
    /// The services installed from the store.
    InstalledServices,
    /// The person's own assistants and the clearance they read at.
    TagConfig,
    /// The skills by name and text. A skill is prose, and listing it as data
    /// keeps it from becoming a tool the model could call.
    SkillList,
}

impl Function {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Function::Search => "losos_search",
            Function::InstalledServices => "store_installed_services",
            Function::TagConfig => "tag_config",
            Function::SkillList => "skill_list",
        }
    }

    /// The ones that only look, offered after the MCP servers' tools.
    #[must_use]
    pub fn read_only() -> [Function; 3] {
        [
            Function::InstalledServices,
            Function::TagConfig,
            Function::SkillList,
        ]
    }

    #[must_use]
    pub fn named(name: &str) -> Option<Function> {
        [Function::Search]
            .into_iter()
            .chain(Function::read_only())
            .find(|known| known.name() == name)
    }

    fn description(self) -> &'static str {
        match self {
            Function::Search => "Search this box's own files, repositories, mail and rooms, graded by confidentiality. Nothing leaves the box.",
            Function::InstalledServices => "List the services installed from this box's store, with their names and sources. Read-only; settings that may hold secrets are left out.",
            Function::TagConfig => "List this person's Tag areas, bots and their MCP grants, and the clearance they read at. Read-only.",
            Function::SkillList => "List the skills an ask may name, with their instructions. A skill is prose, not a callable tool: it says how to go about an ask and never widens clearance.",
        }
    }

    #[must_use]
    pub fn definition(self) -> Value {
        let parameters = match self {
            Function::Search => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "what to look for" }
                },
                "required": ["query"]
            }),
            _ => json!({ "type": "object", "properties": {} }),
        };
        json!({
            "type": "function",
            "function": {
                "name": self.name(),
                "description": self.description(),
                "parameters": parameters,
            }
        })
    }
}

/// One tool of a registered MCP server.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(slug), parts, new)]
pub struct McpTool {
    /// The server's slug, which cannot contain `_`: the first `__` after
    /// the prefix is the only boundary between server and tool.
    slug: String,
    tool: String,
}

impl McpTool {
    fn prefix() -> &'static str {
        "mcp__"
    }

    /// The name the model calls it by.
    fn full_name(slug: &str, tool: &str) -> String {
        format!("{}{slug}__{tool}", Self::prefix())
    }

    /// The tool a called name stands for, when it is an MCP server's.
    #[must_use]
    pub fn named(name: &str) -> Option<McpTool> {
        let (slug, tool) = name.strip_prefix(Self::prefix())?.split_once("__")?;
        let slug_checked = Slug::new(slug, "an MCP's slug").check();
        if slug_checked.is_err()
            || tool.is_empty()
            || tool.chars().count() > 128
            || PlainText::new(tool).has_control()
        {
            return None;
        }
        Some(McpTool {
            slug: slug.to_string(),
            tool: tool.to_string(),
        })
    }

    /// One entry of a server's `tools/list` as a definition. Description and
    /// schema are bounded, control-free data from an untrusted server.
    #[must_use]
    pub fn definition(slug: &str, listed: &Value) -> Option<Value> {
        let full = Self::full_name(slug, listed.get("name")?.as_str()?);
        if full.chars().count() > 160 || Self::named(&full).is_none() {
            return None;
        }
        let told = listed.get("description").and_then(Value::as_str);
        let description = PlainText::new(told.unwrap_or("")).bounded(1_000);
        let description = if description.trim().is_empty() {
            format!("A tool from the {slug} MCP server.")
        } else {
            description
        };
        let parameters = match listed.get("inputSchema") {
            Some(schema) if schema.is_object() => schema.clone(),
            _ => json!({ "type": "object", "properties": {} }),
        };
        Some(json!({
            "type": "function",
            "function": { "name": full, "description": description, "parameters": parameters },
        }))
    }
}

#[cfg(test)]
mod tests;
