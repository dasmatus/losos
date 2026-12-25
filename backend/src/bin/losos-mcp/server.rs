//! JSON-RPC over standard input and output, one object a line.

use std::io::{BufRead, Write};

use serde_json::{json, Value};

use crate::catalogue::Listed;
use crate::envelope::{Envelope, Outcome};
use crate::graph::Graph;
use crate::local::Local;
use crate::tools::{Kind, Reach, Tool};
use crate::trouble::Trouble;
use crate::verify::Written;

/// JSON-RPC's own error codes.
enum Fault {
    NotJson = -32700,
    NoMethod = -32600,
    UnknownMethod = -32601,
}

/// The server, as the person of its token.
pub(crate) struct Server {
    graph: Graph,
    tools: Vec<Tool>,
}

impl Server {
    /// The server for the person `graph` asks as.
    pub(crate) fn new(graph: Graph) -> Server {
        Server {
            graph,
            tools: Tool::all(),
        }
    }

    /// Answers every line of `input` until it ends.
    pub(crate) fn serve(&self, input: impl BufRead, output: &mut dyn Write) {
        for line in input.lines() {
            let Ok(line) = line else { return };
            if line.trim().is_empty() {
                continue;
            }
            if let Some(reply) = self.reply(&line) {
                // A client that is gone hears nothing more.
                let _ = writeln!(output, "{reply}");
            }
        }
    }

    /// The reply to one line; none for a notification.
    fn reply(&self, line: &str) -> Option<Value> {
        let Ok(call) = serde_json::from_str::<Value>(line) else {
            return Some(Server::fault(None, Fault::NotJson, "not JSON"));
        };
        let id = call.get("id");
        let Some(method) = call.get("method").and_then(Value::as_str) else {
            let why = "every call names a method";
            return Some(Server::fault(id, Fault::NoMethod, why));
        };
        let result = match method {
            "initialize" => json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "losos-mcp", "version": losos_ctl::version::VERSION },
            }),
            "tools/list" => self.list(),
            "tools/call" => self.answer(&call["params"]),
            _ if method.starts_with("notifications/") => return None,
            _ => {
                let why = format!("no such method: {method}");
                return Some(Server::fault(id, Fault::UnknownMethod, &why));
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
            .map(|tool| {
                json!({
                    "name": tool.name(), "description": tool.description(),
                    "inputSchema": tool.schema(),
                })
            })
            .collect();
        // A box that did not say who asks would only be waited for again.
        if !matches!(who, None | Some(Err(Trouble::Unreached(_)))) {
            if let Ok(listed) = Listed::fetch(&self.graph) {
                list.extend(listed.listings(&own));
            }
        }
        json!({ "tools": list })
    }

    /// One `tools/call`, as MCP answers it.
    fn answer(&self, params: &Value) -> Value {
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
            let listed = Listed::fetch(&self.graph).map_err(|why| why.sentence())?;
            return Listed::call(listed.named(name)?, args, &self.graph);
        };
        Ok(Envelope::of(
            tool,
            args,
            Server::own(tool, args, &self.graph),
        ))
    }

    /// Calls one of this server's own tools. After a write the box is asked
    /// for LosOS Tag's state again, to tell what it carries now.
    fn own(tool: &Tool, args: &Value, graph: &Graph) -> Result<Outcome, Trouble> {
        let answer = match tool.reach() {
            Reach::Local(_) => return Local::call(tool, args, graph),
            Reach::Field(field) => graph.field(field, args)?,
        };
        if tool.kind() == Kind::Read {
            return Ok(Outcome::read(answer));
        }
        let state = graph
            .field("tagView", &json!({}))
            .unwrap_or_else(|_| json!({}));
        let written = Written::build()
            .tool(tool)
            .args(args)
            .answer(answer)
            .state(&state)
            .done();
        Ok(written.outcome())
    }
}
