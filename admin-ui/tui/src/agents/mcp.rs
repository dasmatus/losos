//! `losos mcp`: the companion as an MCP server on stdin and stdout, the way
//! an AI tool starts one. Its tools are the box's: `GET /api/agents/tools`
//! lists those the person who signed the companion in lets it call, and
//! each call is one request to the box with the companion's token. The
//! last list is kept, so a box out of reach still lists its tools.

use std::io::{BufRead, Write};
use std::path::PathBuf;

use serde_json::{json, Value};

use crate::envelope::Transport;
use crate::problem::Result;

pub mod box_tools;
mod protocol;
mod reply;

pub use box_tools::BoxTool;
pub use protocol::Protocol;
use reply::Reply;

/// Makes the connection to the box, once it is needed.
pub type Connect<'a> = Box<dyn FnMut() -> Result<Box<dyn Transport>> + 'a>;

/// The server: how to reach the box, the connection once made, the tools
/// once listed, and the file the last list is kept in.
pub struct Server<'a> {
    connect: Connect<'a>,
    transport: Option<Box<dyn Transport>>,
    tools: Option<Vec<BoxTool>>,
    kept: Option<PathBuf>,
}

impl<'a> Server<'a> {
    #[must_use]
    pub fn new(connect: Connect<'a>) -> Server<'a> {
        Server {
            connect,
            transport: None,
            tools: None,
            kept: None,
        }
    }

    /// Keep the last list of tools in `file`, for a box out of reach.
    #[must_use]
    pub fn keeping(mut self, file: PathBuf) -> Server<'a> {
        self.kept = Some(file);
        self
    }

    /// Read messages from `input` until it ends, answering each on `output`.
    /// # Errors
    /// When `input` or `output` fails.
    pub fn serve(&mut self, input: impl BufRead, output: &mut dyn Write) -> std::io::Result<()> {
        for line in input.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            if let Some(answer) = self.handle_line(&line) {
                writeln!(output, "{answer}")?;
                output.flush()?;
            }
        }
        Ok(())
    }

    /// The answer to one line, or nothing for a notification.
    pub fn handle_line(&mut self, line: &str) -> Option<Value> {
        match serde_json::from_str::<Value>(line) {
            Err(_) => Some(Reply::failure(&Value::Null, -32700, "parse error")),
            Ok(Value::Array(batch)) if !batch.is_empty() => {
                let answers: Vec<Value> = batch.iter().filter_map(|m| self.handle(m)).collect();
                (!answers.is_empty()).then_some(Value::Array(answers))
            }
            Ok(message) => self.handle(&message),
        }
    }

    /// The answer to one message, or nothing for a notification.
    pub fn handle(&mut self, message: &Value) -> Option<Value> {
        let (Some(id), Some(method)) = (
            message.get("id").cloned(),
            message.get("method").and_then(Value::as_str),
        ) else {
            return Reply::unasked(message);
        };
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        tracing::debug!(%method, "mcp");
        Some(match method {
            "initialize" => Reply::ok(&id, &Server::initialize(&params)),
            "ping" => Reply::ok(&id, &json!({})),
            "tools/list" => match self.tools() {
                Ok(tools) => {
                    let listed: Vec<&Value> = tools.iter().map(|tool| &tool.listing).collect();
                    Reply::ok(&id, &json!({ "tools": listed }))
                }
                Err(why) => Reply::failure(&id, -32603, &why),
            },
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let arguments = params.get("arguments").unwrap_or(&Value::Null);
                match self.call(name, arguments) {
                    Some(result) => Reply::ok(&id, &result),
                    None => Reply::failure(&id, -32602, &format!("no tool is called {name:?}")),
                }
            }
            _ => Reply::failure(&id, -32601, "method not found"),
        })
    }

    /// The connection, made on first need.
    fn transport(&mut self) -> std::result::Result<&dyn Transport, String> {
        if self.transport.is_none() {
            let made = (self.connect)().map_err(|problem| Reply::problem_text(&problem))?;
            self.transport = Some(made);
        }
        Ok(self.transport.as_deref().expect("connected above"))
    }

    /// The box's tools: asked once, else the list kept from last time.
    fn tools(&mut self) -> std::result::Result<&[BoxTool], String> {
        if self.tools.is_none() {
            let listing = self
                .ask_tools()
                .or_else(|why| self.kept_tools().ok_or(why))?;
            let tools = listing["tools"].as_array().into_iter().flatten();
            self.tools = Some(tools.filter_map(BoxTool::from_listing).collect());
        }
        Ok(self.tools.as_deref().unwrap_or_default())
    }

    fn ask_tools(&mut self) -> std::result::Result<Value, String> {
        let answer = self
            .transport()?
            .request("GET", "/api/agents/tools", Value::Null);
        let listing = answer.map_err(|problem| Reply::problem_text(&problem))?;
        if !listing.ok() {
            return Err(listing.error_text());
        }
        if let Some(file) = &self.kept {
            let _ = std::fs::write(file, listing.body.to_string());
        }
        Ok(listing.body)
    }

    fn kept_tools(&self) -> Option<Value> {
        let text = std::fs::read_to_string(self.kept.as_ref()?).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// The result of calling `name`, or nothing for a tool there is not.
    fn call(&mut self, name: &str, arguments: &Value) -> Option<Value> {
        let call = match self.tools() {
            Err(why) => return Some(Reply::tool_error(&why)),
            Ok(tools) => tools.iter().find(|tool| tool.name == name)?.call(arguments),
        };
        let call = match call {
            Ok(call) => call,
            Err(why) => return Some(Reply::tool_error(&why)),
        };
        Some(match self.transport() {
            Err(why) => Reply::tool_error(&why),
            Ok(transport) => match transport.call(&call) {
                Ok(answer) => Reply::answer(answer),
                Err(problem) => Reply::tool_error(&Reply::problem_text(&problem)),
            },
        })
    }

    fn initialize(params: &Value) -> Value {
        let asked = params
            .get("protocolVersion")
            .and_then(Value::as_str)
            .unwrap_or("");
        let version = Protocol::all()
            .into_iter()
            .find(|v| v.word() == asked)
            .unwrap_or(Protocol::V20251125);
        json!({
            "protocolVersion": version.word(),
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": { "name": super::NAME, "title": "LosOS", "version": crate::VERSION },
            "instructions": Reply::instructions(),
        })
    }
}

#[cfg(test)]
mod protocol_tests;
#[cfg(test)]
mod serve_tests;
#[cfg(test)]
mod tests;
