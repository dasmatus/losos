//! A tool's `inputSchema`: its GraphQL field's arguments, with what the box
//! documents about them and, for a destructive tool, the confirmation.

use alloc::format;
use alloc::string::String;

use serde_json::{json, Value};

use super::tool::{Kind, Tool};

/// What `schema.json` says of a body.
#[derive(Debug, Clone)]
pub enum Documented {
    /// Its JSON schema, with the words and limits GraphQL's types lack.
    Schema(Value),
    /// Its shape in words.
    Words(String),
}

/// The longest string an argument in the route takes.
enum Longest {
    Segment = 255,
}

/// Builds the JSON schema of one tool's arguments.
pub struct Input<'a> {
    tool: &'a Tool,
    schema: Value,
}

impl<'a> Input<'a> {
    /// The schema of `tool`'s arguments.
    #[must_use]
    pub fn of(tool: &'a Tool) -> Value {
        let none = || json!({ "type": "object", "properties": {}, "required": [] });
        let field = tool.operation().as_ref();
        let mut input = Input {
            tool,
            schema: field.map_or_else(none, |field| field.arguments().clone()),
        };
        input.path();
        input.body();
        input.confirm();
        input.schema
    }

    /// The argument called `name`, if the field takes it.
    fn argument(&mut self, name: &str) -> Option<&mut Value> {
        self.schema["properties"].get_mut(name)
    }

    fn path(&mut self) {
        for name in self.tool.path_params() {
            let Some(argument) = self.argument(name) else {
                continue;
            };
            argument["minLength"] = json!(1);
            argument["maxLength"] = json!(Longest::Segment as usize);
            if argument.get("description").is_none() {
                argument["description"] = json!(format!("The {name} to call this on."));
            }
        }
    }

    fn body(&mut self) {
        let words = match (self.tool.documented(), self.tool.entry().body()) {
            (Some(Documented::Schema(schema)), _) => {
                if let Some(input) = self.argument("input") {
                    *input = schema.clone();
                }
                return;
            }
            (Some(Documented::Words(words)), _) | (None, Some(words)) => words,
            (None, None) => return,
        };
        if let Some(input) = self.argument("input") {
            input["description"] = json!(words);
        }
    }

    fn confirm(&mut self) {
        if self.tool.kind() != Kind::Destructive {
            return;
        }
        self.schema["properties"]["confirm"] = json!({
            "type": "string",
            "const": self.tool.name(),
            "description": "This tool's own name, passed once the person agreed to the call.",
        });
        if let Some(required) = self.schema["required"].as_array_mut() {
            required.push(json!("confirm"));
        }
    }
}
