//! One of the box's tools as its `agentTools` field lists it, and the
//! question its arguments make.

use serde_json::{Map, Value};

use crate::graph::Question;

/// A tool: the listing an agent reads, and the document behind it.
#[derive(Debug, Clone)]
pub struct BoxTool {
    pub listing: Value,
    pub name: String,
    document: String,
    destructive: bool,
}

impl BoxTool {
    /// The tool a listing describes, or nothing for one without its document.
    /// The agent's copy goes without the document, which it has no use for.
    #[must_use]
    pub fn from_listing(listing: &Value) -> Option<BoxTool> {
        let mut listing = listing.clone();
        let name = listing.get("name")?.as_str()?.to_string();
        let meta = listing.get_mut("_meta")?.as_object_mut()?;
        let document = meta.remove("losos/document")?.as_str()?.to_string();
        let destructive = meta.get("losos/kind")?.as_str()? == "destructive";
        Some(BoxTool {
            listing,
            name,
            document,
            destructive,
        })
    }

    /// The question `arguments` make, or what is wrong with them.
    /// # Errors
    /// What is wrong with `arguments`, as a sentence for the agent.
    pub fn question(&self, arguments: &Value) -> Result<Question, String> {
        let mut given = match arguments {
            Value::Object(map) => map.clone(),
            Value::Null => Map::new(),
            _ => return Err("the arguments are not an object".into()),
        };
        self.known(&given)?;
        let confirm = self.confirm(given.remove("confirm").as_ref())?;
        Ok(Question {
            confirm,
            ..Question::new(self.document.clone(), Value::Object(given))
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
            .find(|key| *key != "confirm" && given.get(*key).is_none_or(Value::is_null))
        {
            Some(missing) => Err(format!("{} needs {missing}", self.name)),
            None => Ok(()),
        }
    }

    fn confirm(&self, given: Option<&Value>) -> Result<Option<String>, String> {
        if !self.destructive {
            return Ok(None);
        }
        match given.and_then(Value::as_str) {
            Some(name) if name == self.name => Ok(Some(name.to_string())),
            _ => Err(format!(
                "{} cannot be undone: ask the person first, then pass confirm: \"{}\"",
                self.name, self.name
            )),
        }
    }
}
