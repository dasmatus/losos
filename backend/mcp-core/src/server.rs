//! MCP 2024-11-05 over JSON-RPC 2.0, one object a line: `initialize`,
//! `tools/list` and `tools/call`. No state is kept between two lines.

use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use serde_json::{json, Value};

use crate::envelope::{Envelope, Outcome};
use crate::graph::Graph;
use crate::listed::Listed;
use crate::local::Local;
use crate::lososd::Lososd;
use crate::registry::Registry;
use crate::tools::{Kind, Reach, Tool};
use crate::trouble::Trouble;
use crate::written::Written;

/// JSON-RPC's own error codes.
enum Fault {
    NotJson = -32700,
    NoMethod = -32600,
    UnknownMethod = -32601,
}

/// The server, as the person of its token.
pub struct Server<'env, Kept> {
    graph: Graph<'env>,
    registry: &'env Kept,
    version: &'env str,
    tools: Vec<Tool>,
}

impl<'env, Kept: Registry> Server<'env, Kept> {
    /// A server that answers from `lososd` and `registry`, and calls itself
    /// `version`.
    #[must_use]
    pub fn new(lososd: &'env dyn Lososd, registry: &'env Kept, version: &'env str) -> Self {
        Self {
            graph: Graph::new(lososd),
            registry,
            version,
            tools: Tool::all(),
        }
    }

    /// The line that answers `line`, without its newline. A notification and
    /// an empty line get none.
    #[must_use]
    pub fn answer(&self, line: &str) -> Option<String> {
        if line.trim().is_empty() {
            return None;
        }
        self.reply(line).map(|reply| reply.to_string())
    }

    /// The reply to one line; none for a notification.
    fn reply(&self, line: &str) -> Option<Value> {
        let Ok(call) = serde_json::from_str::<Value>(line) else {
            return Some(Self::fault(None, Fault::NotJson, "not JSON"));
        };
        let id = call.get("id");
        let Some(method) = call.get("method").and_then(Value::as_str) else {
            let why = "every call names a method";
            return Some(Self::fault(id, Fault::NoMethod, why));
        };
        let result = match method {
            "initialize" => json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "losos-mcp", "version": self.version },
            }),
            "tools/list" => self.list(),
            "tools/call" => self.called(&call["params"]),
            _ if method.starts_with("notifications/") => return None,
            _ => {
                let why = format!("no such method: {method}");
                return Some(Self::fault(id, Fault::UnknownMethod, &why));
            }
        };
        Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    fn fault(id: Option<&Value>, fault: Fault, why: &str) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "error": { "code": fault as i32, "message": why } })
    }

    /// The tools list, as MCP answers it: this server's own, and what the
    /// box lists when it answers.
    pub(crate) fn list(&self) -> Value {
        let own: Vec<&str> = self.tools.iter().map(Tool::name).collect();
        let ready = self.graph.ready().is_ok();
        let who = ready.then(|| self.graph.briefly("whoami"));
        let person = matches!(&who, Some(Ok(me)) if me["companion"] != true);
        let mut list: Vec<Value> = self
            .tools
            .iter()
            .filter(|tool| person || !tool.never_for_agents())
            .map(Tool::listing)
            .collect();
        // A box that did not say who asks would only be waited for again.
        if !matches!(who, None | Some(Err(Trouble::Unreached(_)))) {
            if let Ok(listed) = Listed::fetch(self.graph) {
                list.extend(listed.listings(&own));
            }
        }
        json!({ "tools": list })
    }

    /// One `tools/call`, as MCP answers it.
    fn called(&self, params: &Value) -> Value {
        let name = params["name"].as_str().unwrap_or("");
        let args = params.get("arguments").cloned();
        let args = args.unwrap_or_else(|| json!({}));
        let (text, failed) = match self.call(name, &args) {
            Ok(envelope) => {
                let failed = envelope["validation"]["status"] == "failed";
                (envelope.to_string(), failed)
            }
            Err(why) => (why, true),
        };
        json!({ "content": [{ "type": "text", "text": text }], "isError": failed })
    }

    /// Calls one tool by name, its answer and validation in one envelope.
    pub(crate) fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
        self.graph.ready()?;
        let Some(tool) = self.tools.iter().find(|tool| tool.name() == name) else {
            let listed = Listed::fetch(self.graph).map_err(|why| why.sentence())?;
            return Listed::call(listed.named(name)?, args, self.graph);
        };
        Ok(Envelope::of(tool, args, self.own(tool, args)))
    }

    /// Calls one of this server's own tools. After a write the box is asked
    /// for LosOS Tag's state again, to tell what it carries now.
    fn own(&self, tool: &Tool, args: &Value) -> Result<Outcome, Trouble> {
        let graph = self.graph;
        let answer = match tool.reach() {
            Reach::Local(_) => return Local::call(tool, args, graph, self.registry),
            Reach::Field(field) => graph.field(field, args)?,
        };
        if tool.kind() == Kind::Read {
            return Ok(Outcome::read(answer));
        }
        let state = graph.field("tagView", &json!({}));
        let state = state.unwrap_or_else(|_| json!({}));
        Ok(Written::new(tool, args, answer, &state).outcome())
    }
}
