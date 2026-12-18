//! The rest of the box's API as tools: what `GET /api/agents/tools` lists
//! for the token's person, beyond the hand-made tools of this server. The
//! box decides what is listed and checks every call again, so a write or a
//! destructive call passes only where the person's grants allow it.

use serde_json::{json, Value};

use crate::request::Request;

/// The tools the box listed for this token.
pub(crate) struct Listed {
    tools: Vec<Value>,
}

impl Listed {
    /// Asks the box; a box that does not answer lists nothing.
    pub(crate) fn fetch(token: &str) -> Listed {
        let tools = crate::ask("/api/agents/tools", "GET", None, token.trim())
            .ok()
            .and_then(|answer| answer.get("tools").and_then(Value::as_array).cloned());
        Listed::of_tools(tools.unwrap_or_default())
    }

    /// The listing as the box sent it.
    pub(crate) fn of_tools(tools: Vec<Value>) -> Listed {
        Listed { tools }
    }

    /// The listings whose names this server does not already answer.
    pub(crate) fn listings(&self, own: &[&str]) -> Vec<Value> {
        self.tools
            .iter()
            .filter(|tool| !own.contains(&tool["name"].as_str().unwrap_or("")))
            .cloned()
            .collect()
    }

    /// The listed tool of that name.
    pub(crate) fn named(&self, name: &str) -> Option<&Value> {
        self.tools.iter().find(|tool| tool["name"] == name)
    }

    /// Calls `tool` and wraps its answer in this server's envelope.
    /// # Errors
    /// What is wrong with `args`, or that the box did not answer.
    pub(crate) fn call(tool: &Value, args: &Value, token: &str) -> Result<Value, String> {
        let request = Request::of(tool, args)?;
        let route = format!("{} {}", request.method, request.path);
        let (code, answer) = request.send(token.trim())?;
        let fine = (200..300).contains(&code);
        let status = match (fine, request.method.as_str()) {
            (false, _) => "failed",
            (true, "GET") => "read",
            (true, _) => "written",
        };
        Ok(json!({
            "answer": answer,
            "validation": {
                "tool": tool["name"], "route": route, "options": args, "status": status,
                "code": code, "document": answer, "digest": crate::digest(&answer),
                "matched": fine,
            },
        }))
    }
}
