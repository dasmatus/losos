//! The GraphQL request a call of one of the box's listed tools makes.

use serde_json::{Map, Value};

/// One request a tool's arguments make.
#[derive(Debug)]
pub(crate) struct Request {
    pub(crate) document: String,
    /// The arguments without `confirm`.
    pub(crate) variables: Value,
    /// The tool's own name, once the person agreed to a destructive call.
    pub(crate) confirm: Option<String>,
}

impl Request {
    /// The request `args` make for `tool`.
    /// # Errors
    /// What is wrong with them, as a sentence for the agent.
    pub(crate) fn of(tool: &Value, args: &Value) -> Result<Request, String> {
        let mut given = match args {
            Value::Object(map) => map.clone(),
            Value::Null => Map::new(),
            _ => return Err("the arguments are not an object".into()),
        };
        Request::known(tool, &given)?;
        let meta = &tool["_meta"];
        let document = meta["losos/document"].as_str();
        let destructive = meta["losos/kind"] == "destructive";
        let name = tool["name"].as_str().unwrap_or("");
        let said = given.shift_remove("confirm");
        Ok(Request {
            document: document.ok_or("the listing has no document")?.to_string(),
            variables: given.into(),
            confirm: Request::confirm(name, destructive, said.as_ref())?,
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

    fn confirm(
        name: &str,
        destructive: bool,
        said: Option<&Value>,
    ) -> Result<Option<String>, String> {
        if !destructive {
            return Ok(None);
        }
        match said.and_then(Value::as_str) {
            Some(said) if said == name => Ok(Some(name.to_string())),
            _ => Err(format!(
                "{name} cannot be undone: ask the person first, then pass confirm: \"{name}\""
            )),
        }
    }
}
