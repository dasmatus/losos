//! Every tool, read from `backend/agents.json` with the bodies
//! `backend/schema.json` documents joined in.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use serde::Deserialize;
use serde_json::{json, Value};

use super::tool::{Entry, Tool};

/// `agents.json` as it is written.
#[derive(Debug, Deserialize)]
struct Table {
    never: BTreeMap<String, String>,
    tools: BTreeMap<String, Entry>,
}

/// Every tool, and the routes that are never one.
#[derive(Debug)]
pub struct Catalogue {
    pub tools: Vec<Tool>,
    pub never: BTreeMap<String, String>,
}

impl Catalogue {
    /// The catalogue compiled into lososd.
    /// # Panics
    /// When `agents.json` or `schema.json` does not parse, which the tests
    /// of this crate rule out before a build ships.
    #[must_use]
    pub fn load() -> Catalogue {
        let schema: Value =
            serde_json::from_str(include_str!("../../schema.json")).expect("schema.json parses");
        Catalogue::with(&schema)
    }

    /// The catalogue without the bodies `schema.json` documents: enough to
    /// place a call, at a tenth of the parsing.
    /// # Panics
    /// When `agents.json` does not parse, as [`Catalogue::load`].
    #[must_use]
    pub fn bare() -> Catalogue {
        Catalogue::with(&Value::Null)
    }

    fn with(schema: &Value) -> Catalogue {
        let table: Table =
            serde_json::from_str(include_str!("../../agents.json")).expect("agents.json parses");
        let tools = table
            .tools
            .into_iter()
            .map(|(name, entry)| Catalogue::tool(schema, name, entry))
            .collect();
        Catalogue {
            tools,
            never: table.never,
        }
    }

    fn tool(schema: &Value, name: String, entry: Entry) -> Tool {
        let (method, path) = entry.route.split_once(' ').unwrap_or(("", ""));
        let (method, path) = (method.to_string(), path.to_string());
        let documented = if entry.raw {
            None
        } else {
            Catalogue::documented(schema, &entry.route)
        };
        Tool {
            name,
            method,
            path,
            entry,
            documented,
        }
    }

    /// The body `schema.json` documents for `route`: a `$defs` schema with
    /// its references filled in, or its own words.
    fn documented(schema: &Value, route: &str) -> Option<Value> {
        let input = schema["http"]["routes"][route]["in"].as_str()?;
        if input.is_empty() || input == "none" {
            return None;
        }
        let defs = &schema["$defs"];
        Some(match defs.get(input) {
            Some(def) => Catalogue::resolve(defs, def),
            None => json!({ "type": "object", "description": format!("The JSON body: {input}") }),
        })
    }

    /// `value` with every `#/$defs/<name>` reference replaced by that schema.
    fn resolve(defs: &Value, value: &Value) -> Value {
        match value {
            Value::Object(map) => {
                let target = map
                    .get("$ref")
                    .and_then(Value::as_str)
                    .and_then(|r| r.strip_prefix("#/$defs/"))
                    .and_then(|name| defs.get(name));
                let mut out = match target {
                    Some(def) => Catalogue::resolve(defs, def),
                    None => json!({}),
                };
                for (key, inner) in map.iter().filter(|(k, _)| *k != "$ref") {
                    out[key] = Catalogue::resolve(defs, inner);
                }
                out
            }
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| Catalogue::resolve(defs, item))
                    .collect(),
            ),
            other => other.clone(),
        }
    }

    /// The tool called `name`.
    #[must_use]
    pub fn named(&self, name: &str) -> Option<&Tool> {
        self.tools.iter().find(|tool| tool.name == name)
    }

    /// The tool for `method` on `pattern`, the route as actix matched it.
    #[must_use]
    pub fn for_route(&self, method: &str, pattern: &str) -> Option<&Tool> {
        self.tools
            .iter()
            .find(|tool| tool.method.eq_ignore_ascii_case(method) && tool.path == pattern)
    }
}
