//! A tool's `inputSchema`: the route's `{id}`s, its query keys, its body and,
//! for a destructive tool, the confirmation.

use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use serde_json::{json, Map, Value};

use super::tool::{Kind, Tool};

/// Builds the JSON schema of one tool's arguments.
pub struct Input<'a> {
    tool: &'a Tool,
    properties: Map<String, Value>,
    required: Vec<String>,
}

impl<'a> Input<'a> {
    /// The schema of `tool`'s arguments.
    #[must_use]
    pub fn of(tool: &'a Tool) -> Value {
        let mut input = Input {
            tool,
            properties: Map::new(),
            required: Vec::new(),
        };
        input.path();
        input.query();
        input.body();
        input.confirm();
        json!({
            "type": "object",
            "properties": input.properties,
            "required": input.required,
            "additionalProperties": false,
        })
    }

    fn path(&mut self) {
        for name in self.tool.path_params() {
            self.properties.insert(
                name.to_string(),
                json!({
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 255,
                    "description": format!("The {name} in the route, one path segment."),
                }),
            );
            self.required.push(name.to_string());
        }
    }

    fn query(&mut self) {
        for (key, what) in &self.tool.entry.query {
            self.properties.insert(
                key.clone(),
                json!({ "type": "string", "maxLength": 500, "description": what }),
            );
        }
    }

    fn body(&mut self) {
        let schema = if self.tool.entry.raw {
            let what = self.tool.entry.body.clone().unwrap_or_default();
            json!({ "type": "string", "description": format!("The body, as text: {what}.") })
        } else if let Some(documented) = &self.tool.documented {
            documented.clone()
        } else if let Some(shape) = &self.tool.entry.body {
            json!({ "type": "object", "description": format!("The JSON body: {shape}") })
        } else {
            return;
        };
        self.properties.insert("body".into(), schema);
        self.required.push("body".into());
    }

    fn confirm(&mut self) {
        if self.tool.kind() != Kind::Destructive {
            return;
        }
        self.properties.insert(
            "confirm".into(),
            json!({
                "type": "string",
                "const": self.tool.name,
                "description": "This tool's own name, passed once the person agreed to the call.",
            }),
        );
        self.required.push("confirm".into());
    }
}
