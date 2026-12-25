//! One of the box's tools as its `agentTools` field lists it, and the
//! question its arguments make.

use serde_json::{Map, Value};

use crate::graph::Question;

/// A tool: the listing an agent reads, and the document behind it.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(listing, name))]
pub struct BoxTool {
    listing: Value,
    name: String,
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

    /// Every tool a list of them describes.
    #[must_use]
    pub fn all(list: &Value) -> Vec<BoxTool> {
        let listed = list["tools"].as_array().into_iter().flatten();
        listed.filter_map(BoxTool::from_listing).collect()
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
        self.tidy(&mut given);
        Ok(Question::new(self.document.clone(), Value::Object(given)).with_confirm(confirm))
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

    /// Trims the words an agent gave and leaves out the blank ones the tool
    /// can do without: a model fills an optional argument with "". What a
    /// person wrote, in `input` and `text`, stays as it is.
    fn tidy(&self, given: &mut Map<String, Value>) {
        let needed = self.listing["inputSchema"]["required"].as_array();
        let needed = |key: &str| needed.is_some_and(|keys| keys.iter().any(|name| name == key));
        given.retain(|key, value| {
            if let (false, Value::String(word)) = (matches!(&**key, "input" | "text"), value) {
                *word = word.trim().to_string();
                return !word.is_empty() || needed(key);
            }
            true
        });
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
