//! The request one of the box's listed tools makes, and its sending.

use std::process::Command;

use serde_json::{Map, Value};

/// One request a tool's arguments make.
pub(crate) struct Request {
    pub(crate) method: String,
    pub(crate) path: String,
    pub(crate) body: Option<String>,
    pub(crate) confirm: Option<String>,
}

impl Request {
    /// The request `args` make for `tool`, or what is wrong with them.
    /// # Errors
    /// What is wrong, as a sentence for the agent.
    pub(crate) fn of(tool: &Value, args: &Value) -> Result<Request, String> {
        let name = tool["name"].as_str().unwrap_or("");
        let meta = &tool["_meta"];
        let empty = Map::new();
        let given = match args {
            Value::Object(map) => map,
            Value::Null => &empty,
            _ => return Err("the arguments are not an object".into()),
        };
        Request::known(tool, given)?;
        let mut path = meta["losos/path"]
            .as_str()
            .ok_or("the listing has no route")?
            .to_string();
        for param in Request::params(&path) {
            let value = given.get(&param).and_then(Value::as_str);
            let value = value.ok_or(format!("{name} needs {param}"))?;
            path = path.replace(&format!("{{{param}}}"), Request::segment(&param, value)?);
        }
        let query: Vec<String> = meta["losos/query"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter_map(|key| {
                Some(format!(
                    "{key}={}",
                    crate::url_encode(&Request::text(given.get(key)?)?)
                ))
            })
            .collect();
        if !query.is_empty() {
            path = format!("{path}?{}", query.join("&"));
        }
        Ok(Request {
            method: meta["losos/method"]
                .as_str()
                .ok_or("the listing has no method")?
                .to_string(),
            path,
            body: Request::body(given.get("body"), meta["losos/rawBody"] == true)?,
            confirm: Request::confirm(name, meta["losos/kind"] == "destructive", given)?,
        })
    }

    /// Refuses an argument the tool does not take, or a needed one missing.
    fn known(tool: &Value, given: &Map<String, Value>) -> Result<(), String> {
        let name = tool["name"].as_str().unwrap_or("");
        let schema = &tool["inputSchema"];
        if let Some(stranger) = given
            .keys()
            .find(|key| schema["properties"].get(*key).is_none())
        {
            return Err(format!("{name} takes no argument {stranger}"));
        }
        let required = schema["required"].as_array().into_iter().flatten();
        match required
            .filter_map(Value::as_str)
            .find(|key| *key != "confirm" && !given.contains_key(*key))
        {
            Some(missing) => Err(format!("{name} needs {missing}")),
            None => Ok(()),
        }
    }

    fn params(path: &str) -> Vec<String> {
        path.split('/')
            .filter_map(|part| part.strip_prefix('{')?.strip_suffix('}'))
            .map(str::to_string)
            .collect()
    }

    /// One path segment: nothing that could step out of it.
    fn segment<'v>(param: &str, value: &'v str) -> Result<&'v str, String> {
        let fits = (1..=255).contains(&value.len())
            && value != "."
            && value != ".."
            && value
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || "-_.@:+~".contains(ch));
        fits.then_some(value)
            .ok_or(format!("{param} is not one path segment"))
    }

    fn text(value: &Value) -> Option<String> {
        match value {
            Value::String(text) => Some(text.trim().to_string()).filter(|t| !t.is_empty()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(on) => Some(on.to_string()),
            _ => None,
        }
    }

    fn body(given: Option<&Value>, raw: bool) -> Result<Option<String>, String> {
        match (given, raw) {
            (None | Some(Value::Null), _) => Ok(None),
            (Some(Value::String(text)), true) => Ok(Some(text.clone())),
            (Some(_), true) => Err("body is the text to send, as a string".into()),
            (Some(json @ (Value::Object(_) | Value::Array(_))), false) => {
                Ok(Some(json.to_string()))
            }
            (Some(_), false) => Err("body is a JSON object".into()),
        }
    }

    fn confirm(
        name: &str,
        destructive: bool,
        given: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        if !destructive {
            return Ok(None);
        }
        match given.get("confirm").and_then(Value::as_str) {
            Some(said) if said == name => Ok(Some(name.to_string())),
            _ => Err(format!(
                "{name} cannot be undone: ask the person first, then pass confirm: \"{name}\""
            )),
        }
    }

    /// Sends it to lososd: the status code and the answer, JSON or text.
    pub(crate) fn send(&self, token: &str) -> Result<(u16, Value), String> {
        if token.is_empty() {
            return Err("run losos-mcp with LOSOS_MCP_TOKEN".into());
        }
        let mut call = Command::new("curl");
        call.args([
            "-sS",
            "--max-time",
            "30",
            "-w",
            "\n%{http_code}",
            "-X",
            &self.method,
        ])
        .args(["-H", &format!("Authorization: Bearer {token}")]);
        if let Some(said) = &self.confirm {
            call.args(["-H", &format!("X-Losos-Confirm: {said}")]);
        }
        if let Some(body) = &self.body {
            call.args([
                "-H",
                "Content-Type: application/json",
                "--data-binary",
                body,
            ]);
        }
        let out = call
            .arg(format!("{}{}", crate::HOST, self.path))
            .output()
            .map_err(|why| format!("the box did not answer: {why}"))?;
        let text = String::from_utf8_lossy(&out.stdout);
        let (body, code) = text.rsplit_once('\n').unwrap_or(("", &text));
        let code = code
            .trim()
            .parse()
            .map_err(|_| "the box did not answer".to_string())?;
        let answer = serde_json::from_str(body).unwrap_or_else(|_| Value::String(body.to_string()));
        Ok((code, answer))
    }
}
