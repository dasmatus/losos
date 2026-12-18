//! `losos mcp`: the companion as an MCP server on stdin and stdout, the way
//! an AI tool starts one. Its tools only look: each is one GET to the box
//! with the companion's `LosOS` Login token, on a route the box lets the
//! companion read (`losos_access::COMPANION_ROUTES`; the test at the end
//! keeps the two lists together).
//!
//! The wire is JSON-RPC 2.0, one message per line. The server answers
//! `initialize`, `ping`, `tools/list` and `tools/call`, takes notifications
//! without a word, and answers anything else with "method not found". It
//! reaches the box only when a tool is called, so a tool that lists its
//! servers at start-up does not wait on the network.

use std::io::{BufRead, Write};

use serde_json::{json, Map, Value};

use crate::envelope::{Answer, Transport};
use crate::problem::Result;

/// The versions of the protocol this server speaks, newest first.
pub const PROTOCOL_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// The longest argument a tool takes, in characters.
const MAX_ARGUMENT_CHARS: usize = 500;

/// One argument of a tool: what the agent calls it, and the query
/// parameter it becomes, or the `{id}` of its route it fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Param {
    pub name: &'static str,
    pub query: &'static str,
    pub description: &'static str,
    pub required: bool,
}

/// One tool: a GET of `route` with its arguments as the query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpTool {
    pub name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub route: &'static str,
    pub params: &'static [Param],
}

const QUERY: Param = Param {
    name: "query",
    query: "q",
    description: "The words to look for.",
    required: true,
};

pub const MCP_TOOLS: &[McpTool] = &[
    McpTool {
        name: "whoami",
        title: "Who the tools act as",
        description: "The LosOS account these tools read as, and its role on the box.",
        route: "/api/me",
        params: &[],
    },
    McpTool {
        name: "box_status",
        title: "Box status",
        description: "How the LosOS box is doing: its storage, its sharing and its last update.",
        route: "/api/status",
        params: &[],
    },
    McpTool {
        name: "cloud_list_folder",
        title: "List a LosOS Cloud folder",
        description: "The files and folders in one folder of LosOS Cloud, with their sizes and \
                      dates. Start at / and go down.",
        route: "/api/cloud/files",
        params: &[Param {
            name: "path",
            query: "path",
            description: "The folder, from the top of LosOS Cloud, such as / or /Documents.",
            required: false,
        }],
    },
    McpTool {
        name: "cloud_find_files",
        title: "Find files in LosOS Cloud",
        description: "Files and folders anywhere in LosOS Cloud whose name holds the words.",
        route: "/api/cloud/files",
        params: &[QUERY],
    },
    McpTool {
        name: "cloud_search_text",
        title: "Search inside LosOS Cloud files",
        description: "Files in LosOS Cloud whose text holds the words, with the lines that \
                      match.",
        route: "/api/cloud/text",
        params: &[QUERY],
    },
    McpTool {
        name: "git_list_repositories",
        title: "List LosOS Repos repositories",
        description: "The owner's repositories on LosOS Repos, or those whose name holds the \
                      words.",
        route: "/api/repos/repos",
        params: &[Param {
            required: false,
            ..QUERY
        }],
    },
    McpTool {
        name: "git_search_code",
        title: "Search code in LosOS Repos",
        description: "Lines on the default branch of every LosOS Repos repository that hold the \
                      words, with the repository and file of each.",
        route: "/api/repos/text",
        params: &[QUERY],
    },
    McpTool {
        name: "mail_list_folders",
        title: "List LosOS Mail folders",
        description: "The owner's mail address and LosOS Mail folders, with each folder's id, \
                      name and unread count. LosOS Mail is on a box that shares its storage \
                      in a mesh; elsewhere this says there is no mail.",
        route: "/api/mail",
        params: &[],
    },
    McpTool {
        name: "mail_search",
        title: "Search LosOS Mail",
        description: "The newest messages in one LosOS Mail folder, or those that hold the \
                      words, with sender, subject, date, a preview and each message's id.",
        route: "/api/mail/messages",
        params: &[
            Param {
                name: "folder",
                query: "mailbox",
                description: "The folder's id, from mail_list_folders.",
                required: true,
            },
            Param {
                required: false,
                ..QUERY
            },
        ],
    },
    McpTool {
        name: "mail_read",
        title: "Read a LosOS Mail message",
        description: "One message in LosOS Mail, with its text and the names of its \
                      attachments. Reading it here leaves it unread for the owner.",
        route: "/api/mail/messages/{id}",
        params: &[Param {
            name: "id",
            query: "{id}",
            description: "The message's id, from mail_search.",
            required: true,
        }],
    },
];

/// What `initialize` tells the agent about the server as a whole.
const INSTRUCTIONS: &str = "Reads the owner's LosOS box: files and notes in LosOS Cloud, \
     repositories in LosOS Repos, and mail in LosOS Mail. Every tool only looks; none changes \
     anything, and a message read here stays unread. When the owner asks about their own \
     files, notes, code or mail, look here, and say which file, repository or message an \
     answer came from.";

impl McpTool {
    fn schema(&self) -> Value {
        let mut properties = Map::new();
        for p in self.params {
            properties.insert(
                p.name.into(),
                json!({ "type": "string", "description": p.description, "maxLength": MAX_ARGUMENT_CHARS }),
            );
        }
        let required: Vec<&str> = self
            .params
            .iter()
            .filter(|p| p.required)
            .map(|p| p.name)
            .collect();
        json!({
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false,
        })
    }

    fn listing(&self) -> Value {
        json!({
            "name": self.name,
            "title": self.title,
            "description": self.description,
            "inputSchema": self.schema(),
            "annotations": {
                "title": self.title,
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false,
            },
        })
    }

    /// The path and query for these arguments, or what is wrong with them.
    /// # Errors
    /// What is wrong with `arguments`, as a sentence.
    pub fn path(&self, arguments: &Value) -> std::result::Result<String, String> {
        let empty = Map::new();
        let given = match arguments {
            Value::Object(map) => map,
            Value::Null => &empty,
            _ => return Err("the arguments are not an object".into()),
        };
        if let Some(stranger) = given
            .keys()
            .find(|k| !self.params.iter().any(|p| p.name == *k))
        {
            return Err(format!("{} takes no argument {stranger}", self.name));
        }
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        let mut any = false;
        let mut route = self.route.to_string();
        for p in self.params {
            match given.get(p.name) {
                None | Some(Value::Null) if p.required => {
                    return Err(format!("{} needs {}", self.name, p.name))
                }
                None | Some(Value::Null) => {}
                Some(Value::String(s)) => {
                    let s = s.trim();
                    if s.is_empty() && p.required {
                        return Err(format!("{} needs {}", self.name, p.name));
                    }
                    if s.chars().count() > MAX_ARGUMENT_CHARS {
                        return Err(format!(
                            "{} is longer than {MAX_ARGUMENT_CHARS} characters",
                            p.name
                        ));
                    }
                    if p.query.starts_with('{') {
                        // One path segment: nothing that could step out of it.
                        if !s
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                        {
                            return Err(format!("{} is not an id", p.name));
                        }
                        route = route.replace(p.query, s);
                    } else if !s.is_empty() {
                        query.append_pair(p.query, s);
                        any = true;
                    }
                }
                Some(_) => return Err(format!("{} is not a string", p.name)),
            }
        }
        Ok(if any {
            format!("{route}?{}", query.finish())
        } else {
            route
        })
    }
}

#[must_use]
pub fn tool(name: &str) -> Option<&'static McpTool> {
    MCP_TOOLS.iter().find(|t| t.name == name)
}

/// Makes the connection to the box, once a tool is called.
pub type Connect<'a> = Box<dyn FnMut() -> Result<Box<dyn Transport>> + 'a>;

/// The server: how to reach the box, and the connection once made.
pub struct Server<'a> {
    connect: Connect<'a>,
    transport: Option<Box<dyn Transport>>,
}

fn reply(id: &Value, result: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// A tool's answer: the text for the agent, the same data as structured
/// content where it is an object, and whether it failed.
fn tool_result(text: &str, data: Option<Value>, error: bool) -> Value {
    let mut result = json!({
        "content": [{ "type": "text", "text": text }],
        "isError": error,
    });
    if let Some(data @ Value::Object(_)) = data {
        result["structuredContent"] = data;
    }
    result
}

impl<'a> Server<'a> {
    #[must_use]
    pub fn new(connect: Connect<'a>) -> Server<'a> {
        Server {
            connect,
            transport: None,
        }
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
            Err(_) => Some(failure(&Value::Null, -32700, "parse error")),
            Ok(Value::Array(batch)) if !batch.is_empty() => {
                let answers: Vec<Value> = batch.iter().filter_map(|m| self.handle(m)).collect();
                (!answers.is_empty()).then_some(Value::Array(answers))
            }
            Ok(message) => self.handle(&message),
        }
    }

    /// The answer to one message, or nothing for a notification.
    pub fn handle(&mut self, message: &Value) -> Option<Value> {
        let id = message.get("id").cloned();
        let method = message.get("method").and_then(Value::as_str);
        let (Some(id), Some(method)) = (id, method) else {
            // A notification, or an answer to a request this server never
            // makes; neither is answered. Anything else is not a request.
            return match (message.get("id"), message.get("method")) {
                (None, Some(_)) => None,
                (Some(_), None)
                    if message.get("result").is_some() || message.get("error").is_some() =>
                {
                    None
                }
                (id, _) => Some(failure(
                    id.unwrap_or(&Value::Null),
                    -32600,
                    "invalid request",
                )),
            };
        };
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        tracing::debug!(%method, "mcp");
        Some(match method {
            "initialize" => reply(&id, &initialize(&params)),
            "ping" => reply(&id, &json!({})),
            "tools/list" => reply(
                &id,
                &json!({ "tools": MCP_TOOLS.iter().map(McpTool::listing).collect::<Vec<_>>() }),
            ),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                match tool(name) {
                    Some(t) => reply(
                        &id,
                        &self.call(t, params.get("arguments").unwrap_or(&Value::Null)),
                    ),
                    None => failure(&id, -32602, &format!("no tool is called {name:?}")),
                }
            }
            _ => failure(&id, -32601, "method not found"),
        })
    }

    fn call(&mut self, t: &McpTool, arguments: &Value) -> Value {
        let path = match t.path(arguments) {
            Ok(path) => path,
            Err(why) => return tool_result(&why, None, true),
        };
        if self.transport.is_none() {
            match (self.connect)() {
                Ok(transport) => self.transport = Some(transport),
                Err(problem) => return tool_result(&problem_text(&problem), None, true),
            }
        }
        let transport = self.transport.as_ref().expect("connected above");
        match transport.request("GET", &path, Value::Null) {
            Ok(answer) => answer_result(answer),
            Err(problem) => tool_result(&problem_text(&problem), None, true),
        }
    }
}

fn problem_text(problem: &crate::problem::Problem) -> String {
    match &problem.help {
        Some(help) => format!("{problem} {help}"),
        None => problem.to_string(),
    }
}

fn answer_result(answer: Answer) -> Value {
    if !answer.ok() {
        return tool_result(&answer.error_text(), None, true);
    }
    // A search that is off answers 200 with `available: false` and the
    // reason; the agent should hear that as a failure it can explain.
    let off = answer.body.get("available") == Some(&Value::Bool(false));
    let text = serde_json::to_string_pretty(&answer.body).unwrap_or_default();
    tool_result(&text, Some(answer.body), off)
}

fn initialize(params: &Value) -> Value {
    let asked = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or("");
    let version = PROTOCOL_VERSIONS
        .iter()
        .find(|v| **v == asked)
        .unwrap_or(&PROTOCOL_VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": {
            "name": super::NAME,
            "title": "LosOS",
            "version": crate::VERSION,
        },
        "instructions": INSTRUCTIONS,
    })
}

#[cfg(test)]
mod serve_tests;
#[cfg(test)]
mod tests;
