//! One of the box's tools as `GET /api/agents/tools` lists it, and the call
//! its arguments make.

use serde_json::{Map, Value};

use crate::envelope::Call;

/// A tool: the listing an agent reads, and the route behind it.
#[derive(Debug, Clone)]
pub struct BoxTool {
    pub listing: Value,
    pub name: String,
    method: String,
    path: String,
    query: Vec<String>,
    raw: bool,
    destructive: bool,
}

impl BoxTool {
    /// The tool a listing describes, or nothing for one without its route.
    #[must_use]
    pub fn from_listing(listing: &Value) -> Option<BoxTool> {
        let meta = listing.get("_meta")?;
        let text = |key: &str| meta.get(key).and_then(Value::as_str).map(str::to_string);
        let query = meta.get("losos/query").and_then(Value::as_array);
        Some(BoxTool {
            listing: listing.clone(),
            name: listing.get("name")?.as_str()?.to_string(),
            method: text("losos/method")?,
            path: text("losos/path")?,
            query: query
                .into_iter()
                .flatten()
                .filter_map(|key| key.as_str().map(str::to_string))
                .collect(),
            raw: meta.get("losos/rawBody") == Some(&Value::Bool(true)),
            destructive: text("losos/kind").as_deref() == Some("destructive"),
        })
    }

    /// The request `arguments` make, or what is wrong with them.
    /// # Errors
    /// What is wrong with `arguments`, as a sentence for the agent.
    pub fn call(&self, arguments: &Value) -> Result<Call, String> {
        let empty = Map::new();
        let given = match arguments {
            Value::Object(map) => map,
            Value::Null => &empty,
            _ => return Err("the arguments are not an object".into()),
        };
        self.known(given)?;
        let mut path = self.path.clone();
        for param in self.path_params() {
            let value = given.get(&param).and_then(Value::as_str);
            let value = value.ok_or(format!("{} needs {param}", self.name))?;
            path = path.replace(&format!("{{{param}}}"), BoxTool::segment(&param, value)?);
        }
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        let mut any = false;
        for key in &self.query {
            if let Some(value) = given.get(key).and_then(BoxTool::text) {
                query.append_pair(key, &value);
                any = true;
            }
        }
        if any {
            path = format!("{path}?{}", query.finish());
        }
        Ok(Call {
            method: self.method.clone(),
            path,
            body: self.body(given)?,
            raw: self.raw,
            confirm: self.confirm(given)?,
        })
    }

    /// Refuses an argument the tool does not take, or one it needs left out.
    fn known(&self, given: &Map<String, Value>) -> Result<(), String> {
        let schema = &self.listing["inputSchema"];
        if let Some(stranger) = given
            .keys()
            .find(|key| schema["properties"].get(*key).is_none())
        {
            return Err(format!("{} takes no argument {stranger}", self.name));
        }
        let required = schema["required"].as_array().into_iter().flatten();
        // A missing confirmation gets its own sentence, from `confirm`.
        match required
            .filter_map(Value::as_str)
            .find(|key| *key != "confirm" && !given.contains_key(*key))
        {
            Some(missing) => Err(format!("{} needs {missing}", self.name)),
            None => Ok(()),
        }
    }

    fn path_params(&self) -> Vec<String> {
        self.path
            .split('/')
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
                .all(|c| c.is_ascii_alphanumeric() || "-_.@:+~".contains(c));
        if fits {
            Ok(value)
        } else {
            Err(format!("{param} is not one path segment"))
        }
    }

    fn text(value: &Value) -> Option<String> {
        match value {
            Value::String(text) => Some(text.trim().to_string()).filter(|t| !t.is_empty()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(on) => Some(on.to_string()),
            _ => None,
        }
    }

    fn body(&self, given: &Map<String, Value>) -> Result<Value, String> {
        match (given.get("body"), self.raw) {
            (None | Some(Value::Null), _) => Ok(Value::Null),
            (Some(text @ Value::String(_)), true) => Ok(text.clone()),
            (Some(_), true) => Err("body is the text to send, as a string".into()),
            (Some(json @ (Value::Object(_) | Value::Array(_))), false) => Ok(json.clone()),
            (Some(_), false) => Err("body is a JSON object".into()),
        }
    }

    fn confirm(&self, given: &Map<String, Value>) -> Result<Option<String>, String> {
        if !self.destructive {
            return Ok(None);
        }
        match given.get("confirm").and_then(Value::as_str) {
            Some(name) if name == self.name => Ok(Some(name.to_string())),
            _ => Err(format!(
                "{} cannot be undone: ask the person first, then pass confirm: \"{}\"",
                self.name, self.name
            )),
        }
    }
}
