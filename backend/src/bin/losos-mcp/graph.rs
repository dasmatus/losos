//! One call of the box's GraphQL API, as the person of the token.

use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

use losos_ctl::graph_text::GraphText;
use losos_ctl::patience::Patience;
use losos_graph::Operations;
use serde_json::{json, Map, Value};

use crate::request::Request;
use crate::trouble::Trouble;

/// How much longer than the box this server waits.
enum Slack {
    Seconds = 15,
}

/// The box, asked as the person of a token.
#[derive(Clone)]
pub(crate) struct Graph {
    /// Where it answers, as `http://<host>:<port>`.
    address: String,
    token: String,
    operations: Operations,
}

impl Graph {
    /// This box as `token`'s person.
    pub(crate) fn with(token: &str) -> Graph {
        Graph::at("http://127.0.0.1:8082", token)
    }

    /// The box at `address` as `token`'s person.
    pub(crate) fn at(address: &str, token: &str) -> Graph {
        Graph {
            address: address.to_string(),
            token: token.trim().to_string(),
            operations: GraphText::operations(),
        }
    }

    /// Refuses to ask without a token.
    /// # Errors
    /// When it is empty.
    pub(crate) fn ready(&self) -> Result<(), String> {
        if self.token.is_empty() {
            return Err(
                "run losos-mcp with LOSOS_MCP_TOKEN: a token of the person the tools \
                        read as (losos_access::COMPANION or the Access tokens pane)"
                    .into(),
            );
        }
        Ok(())
    }

    /// The whole answer of the field called `name`.
    pub(crate) fn field(&self, name: &str, args: &Value) -> Result<Value, Trouble> {
        let request = self
            .operation(name, args)
            .ok_or_else(|| Trouble::Unreached(format!("the box has no field {name}")))?;
        self.document(&request)
    }

    /// The answer of a field that takes nothing and that the box has at hand.
    pub(crate) fn briefly(&self, name: &str) -> Result<Value, Trouble> {
        let missing = || Trouble::Unreached(format!("the box has no field {name}"));
        let mut request = self.operation(name, &json!({})).ok_or_else(missing)?;
        request.set_patience(Patience::Brief);
        self.document(&request)
    }

    /// The request for the field called `name`, with `args` as its variables:
    /// whole as `input` where it takes one, else those it knows by name.
    pub(crate) fn operation(&self, name: &str, args: &Value) -> Option<Request> {
        let operation = self.operations.get(name)?;
        let known = &operation.arguments()["properties"];
        let variables = if known.get("input").is_some() {
            json!({ "input": args })
        } else {
            let given = args.as_object().into_iter().flatten();
            given
                .filter(|(key, _)| known.get(key.as_str()).is_some())
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect::<Map<_, _>>()
                .into()
        };
        Some(
            Request::build()
                .document(operation.document().clone())
                .variables(variables)
                .confirm(None)
                .patience(Patience::Usual)
                .done(),
        )
    }

    /// The answer of the one field `request` asks for.
    pub(crate) fn document(&self, request: &Request) -> Result<Value, Trouble> {
        let body = json!({ "query": request.document(), "variables": request.variables() });
        let mut call = self.curl(request.patience());
        call.args([
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ]);
        if let Some(name) = request.confirm() {
            call.args(["-H", &format!("X-Losos-Confirm: {name}")]);
        }
        let (code, answer) = Graph::send(call, &body.to_string(), request.writes())?;
        Graph::unwrap(code, answer)
    }

    /// The value of the answer's one field, or its first error.
    pub(crate) fn unwrap(code: u16, mut answer: Value) -> Result<Value, Trouble> {
        if let Some(error) = answer["errors"].get(0) {
            let mut said = match &error["extensions"] {
                Value::Object(details) => details.clone(),
                _ => Map::new(),
            };
            let status = said.shift_remove("status");
            let status = status.and_then(|status| u16::try_from(status.as_u64()?).ok());
            // An error of the document itself has no route's status.
            let code = status.unwrap_or(if code == 200 { 400 } else { code });
            said.insert("error".into(), error["message"].clone());
            return Err(Trouble::Refused {
                code,
                answer: said.into(),
            });
        }
        let data = answer.get_mut("data").and_then(Value::as_object_mut);
        match data.and_then(|data| data.values_mut().next()) {
            Some(value) if code == 200 => Ok(value.take()),
            _ => Err(Graph::refused(code, answer)),
        }
    }

    /// A refusal that is no GraphQL answer, such as a token nobody knows.
    fn refused(code: u16, answer: Value) -> Trouble {
        let answer = match answer {
            Value::Object(_) => answer,
            Value::String(text) if !text.is_empty() => {
                json!({ "error": text.chars().take(200).collect::<String>() })
            }
            _ => json!({ "error": format!("HTTP {code}") }),
        };
        Trouble::Refused { code, answer }
    }

    /// A call that waits longer than the box does itself, so
    /// that a slow answer is the box's own.
    fn curl(&self, patience: Patience) -> Command {
        let limit = patience.limit() + Duration::from_secs(Slack::Seconds as u64);
        let mut call = Command::new("curl");
        call.args(["-sS", "-w", "\n%{http_code}"])
            .args(["--max-time", &limit.as_secs().to_string()])
            .args(["-H", &format!("Authorization: Bearer {}", self.token)])
            .arg(format!("{}/api/graphql", self.address));
        call
    }

    /// Runs `call` with `body` on its standard input: the status code and
    /// the answer, JSON or text. `writes` when it may change something.
    fn send(mut call: Command, body: &str, writes: bool) -> Result<(u16, Value), Trouble> {
        let silent = |why: &str| Trouble::silent(None, why);
        let mut running = call
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|why| silent(&why.to_string()))?;
        if let Some(mut input) = running.stdin.take() {
            // A curl that has already given up says why on its own.
            let _ = input.write_all(body.as_bytes());
        }
        let out = running
            .wait_with_output()
            .map_err(|why| silent(&why.to_string()))?;
        if !out.status.success() {
            let why = String::from_utf8_lossy(&out.stderr);
            let ended = out.status.code().filter(|_| writes);
            return Err(Trouble::silent(ended, &why));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let (body, code) = text.rsplit_once('\n').unwrap_or(("", &text));
        let code = code.trim().parse().map_err(|_| silent("no status"))?;
        let answer = serde_json::from_str(body).unwrap_or_else(|_| Value::String(body.to_string()));
        Ok((code, answer))
    }
}
