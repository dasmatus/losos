//! The rest of the box's API as tools: what its `agentTools` field lists for
//! the token's person, beyond the hand-made tools of this server. The
//! box decides what is listed and checks every call again, so a write or a
//! destructive call passes only where the person's grants allow it.

use losos_ctl::agents;
use serde_json::{json, Value};

use crate::envelope::Envelope;
use crate::graph::{Graph, Trouble};
use crate::request::Request;

/// The tools the box listed for this token.
pub(crate) struct Listed {
    tools: Vec<Value>,
}

impl Listed {
    /// Asks the box; a box that does not answer lists nothing.
    pub(crate) fn fetch(graph: &Graph) -> Listed {
        let answer = graph.field("agentTools", &json!({}));
        let tools = answer
            .ok()
            .and_then(|mut answer| match answer["tools"].take() {
                Value::Array(tools) => Some(tools),
                _ => None,
            });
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
    pub(crate) fn call(tool: &Value, args: &Value, graph: &Graph) -> Result<Value, String> {
        let request = Request::of(tool, args)?;
        let sent = graph.document(
            &request.document,
            &request.variables,
            request.confirm.as_deref(),
        );
        let reads = tool["_meta"]["losos/kind"] == "read";
        let (status, code, answer) = match sent {
            Ok(answer) if reads => ("read", 200, answer),
            Ok(answer) => ("written", 200, answer),
            Err(Trouble::Refused { code, answer }) => ("failed", code, answer),
            Err(Trouble::Unreached(why)) => return Err(why),
        };
        let route = agents::Tool::field(tool["name"].as_str().unwrap_or(""));
        Ok(json!({
            "answer": answer,
            "validation": {
                "tool": tool["name"], "route": route, "options": args, "status": status,
                "code": code, "document": answer, "digest": Envelope::digest(&answer),
                "matched": status != "failed",
            },
        }))
    }
}
