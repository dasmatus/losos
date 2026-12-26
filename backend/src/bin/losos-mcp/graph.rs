//! One call of the box's GraphQL API, or of the log reader, as the token's
//! person.

use std::io::Write;
use std::process::{Command, Stdio};

use losos_ctl::graph_text::GraphText;
use losos_graph::Operations;
use serde_json::{json, Map, Value};

/// Why a call has no answer.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Trouble {
    /// Nothing was asked, or nobody answered.
    Unreached(String),
    /// The box refused, with its status and its own words.
    Refused { code: u16, answer: Value },
}

impl Trouble {
    /// The reason, as one sentence.
    pub(crate) fn sentence(&self) -> String {
        match self {
            Trouble::Unreached(why) => why.clone(),
            Trouble::Refused { code, answer } => answer["error"]
                .as_str()
                .map_or_else(|| format!("HTTP {code}"), str::to_string),
        }
    }
}

/// The box, asked as the person of a token.
pub(crate) struct Graph {
    token: String,
    operations: Operations,
}

impl Graph {
    /// The box as `token`'s person.
    pub(crate) fn with(token: &str) -> Graph {
        Graph {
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
        let (document, variables) = self
            .operation(name, args)
            .ok_or_else(|| Trouble::Unreached(format!("the box has no field {name}")))?;
        self.document(&document, &variables, None)
    }

    /// The document of the field called `name`, and `args` as its variables:
    /// whole as `input` where it takes one, else those it knows by name.
    pub(crate) fn operation(&self, name: &str, args: &Value) -> Option<(String, Value)> {
        let operation = self.operations.get(name)?;
        let known = &operation.arguments["properties"];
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
        Some((operation.document.clone(), variables))
    }

    /// The answer of the one field `document` asks for; `confirm` is the
    /// name of a destructive tool the person agreed to.
    pub(crate) fn document(
        &self,
        document: &str,
        variables: &Value,
        confirm: Option<&str>,
    ) -> Result<Value, Trouble> {
        let body = json!({ "query": document, "variables": variables });
        let mut call = self.curl("/api/graphql");
        call.args([
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ]);
        if let Some(name) = confirm {
            call.args(["-H", &format!("X-Losos-Confirm: {name}")]);
        }
        let (code, answer) = Graph::send(call, &body.to_string())?;
        Graph::unwrap(code, answer)
    }

    /// The log reader's JSON answer to a GET of `path`.
    pub(crate) fn logs(&self, path: &str) -> Result<Value, Trouble> {
        let (code, answer) = Graph::send(self.curl(path), "")?;
        if (200..300).contains(&code) {
            return Ok(answer);
        }
        Err(Graph::refused(code, answer))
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

    fn curl(&self, path: &str) -> Command {
        let mut call = Command::new("curl");
        call.args(["-sS", "--max-time", "30", "-w", "\n%{http_code}"])
            .args(["-H", &format!("Authorization: Bearer {}", self.token)])
            .arg(format!("http://127.0.0.1:8082{path}"));
        call
    }

    /// Runs `call` with `body` on its standard input: the status code and
    /// the answer, JSON or text.
    fn send(mut call: Command, body: &str) -> Result<(u16, Value), Trouble> {
        let silent = |why: &str| Trouble::Unreached(format!("the box did not answer: {why}"));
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
            return Err(silent(&why.chars().take(200).collect::<String>()));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let (body, code) = text.rsplit_once('\n').unwrap_or(("", &text));
        let code = code.trim().parse().map_err(|_| silent("no status"))?;
        let answer = serde_json::from_str(body).unwrap_or_else(|_| Value::String(body.to_string()));
        Ok((code, answer))
    }
}
