//! The GraphQL request a call of a tool makes.

use losos_ctl::agents::Catalogue;
use losos_ctl::patience::Patience;
use serde_json::{Map, Value};

/// One request a tool's arguments make.
#[derive(Debug, losos_fields::Fields)]
#[fields(
    get(document, variables, confirm),
    copy(patience),
    set(patience),
    build
)]
pub(crate) struct Request {
    document: String,
    /// The arguments without `confirm`.
    variables: Value,
    /// The tool's own name, once the person agreed to a destructive call.
    confirm: Option<String>,
    /// How long the box itself waits for the answer.
    patience: Patience,
}

impl Request {
    /// Whether a second try could do the thing twice.
    pub(crate) fn writes(&self) -> bool {
        self.document.starts_with("mutation")
    }

    /// The request `args` make for `tool`, one the box listed.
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
            confirm: Request::confirmed(name, destructive, said.as_ref())?,
            patience: Request::patience_for(name),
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

    /// The patience of the box with the route of the tool called `name`.
    fn patience_for(name: &str) -> Patience {
        let catalogue = Catalogue::bare();
        let tool = catalogue.named(name);
        tool.map_or(Patience::Usual, |tool| Patience::of(tool.path()))
    }

    /// The name a destructive tool's call was confirmed with.
    /// # Errors
    /// When it was not, in words for the agent.
    pub(crate) fn confirmed(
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
