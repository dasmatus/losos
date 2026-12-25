//! The rest of the box's API as tools: what its `agentTools` field lists for
//! the token's person, beyond the hand-made tools of this server. The
//! box decides what is listed and checks every call again, so a write or a
//! destructive call passes only where the person's grants allow it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use losos_agents_core::Catalogue;
use serde_json::{json, Value};

use crate::envelope::Envelope;
use crate::graph::Graph;
use crate::request::Request;
use crate::trouble::Trouble;

/// The tools the box listed for this token.
pub(crate) struct Listed {
    tools: Vec<Value>,
}

impl Listed {
    /// Asks the box.
    /// # Errors
    /// Why it did not list any.
    pub(crate) fn fetch(graph: Graph) -> Result<Listed, Trouble> {
        let answer = graph.briefly("agentTools")?;
        match answer.get("tools") {
            Some(Value::Array(tools)) => Ok(Listed::of_tools(tools.clone())),
            _ => Err(Trouble::Unreached("the box listed no tools".into())),
        }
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
    /// # Errors
    /// Whether there is none, or none for this token.
    pub(crate) fn named(&self, name: &str) -> Result<&Value, String> {
        let listed = self.tools.iter().find(|tool| tool["name"] == name);
        listed.ok_or_else(|| match Catalogue::bare().named(name) {
            Some(_) => format!(
                "the box does not offer {name} to this token; AI tools get more with \
                 losos agents grant"
            ),
            None => format!("no such tool: {name}"),
        })
    }

    /// Calls `tool` and wraps its answer in this server's envelope.
    /// # Errors
    /// What is wrong with `args`, or that the box did not answer.
    pub(crate) fn call(tool: &Value, args: &Value, graph: Graph) -> Result<Value, String> {
        let request = Request::of(tool, args)?;
        let field = losos_agents_core::Tool::field(tool["name"].as_str().unwrap_or(""));
        let mut validation = json!({ "tool": tool["name"], "route": field, "options": args });
        let answer = match graph.document(&request) {
            Ok(answer) => {
                let reads = tool["_meta"]["losos/kind"] == "read";
                validation["status"] = json!(if reads { "read" } else { "written" });
                validation["code"] = json!(200);
                validation["digest"] = json!(Envelope::digest(&answer));
                validation["document"] = answer.clone();
                validation["matched"] = json!(true);
                answer
            }
            Err(Trouble::Unreached(why)) => return Err(why),
            Err(Trouble::Refused { code, answer }) => {
                validation["status"] = json!("failed");
                validation["code"] = json!(code);
                validation["matched"] = json!(false);
                validation["error"] = json!(Trouble::words(code, &answer));
                answer
            }
        };
        Ok(json!({ "answer": answer, "validation": validation }))
    }
}
