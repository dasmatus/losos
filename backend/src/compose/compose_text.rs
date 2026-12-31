//! A Compose file's text as the data the rules read. The check before a save
//! and the job that starts the app both read it here, so neither takes a
//! file the other refuses.

use crate::apps::Refusal;
use serde_json::Value;
use serde_yaml::Value as Yaml;

/// The text of a Compose file: YAML, or JSON.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(text), new)]
pub struct ComposeText<'a>(&'a str);

impl ComposeText<'_> {
    /// What the file says, with its anchors and merges put in place.
    ///
    /// # Errors
    /// It is empty or cannot be read; the sentence says where.
    pub fn read(self) -> Result<Value, Refusal> {
        if let Ok(doc) = serde_json::from_str::<Value>(self.0) {
            return Self::filled(doc);
        }
        let unread = |error: serde_yaml::Error| {
            Refusal::new(format!("The compose file could not be read: {error}."))
        };
        let mut doc: Yaml = serde_yaml::from_str(self.0).map_err(unread)?;
        doc.apply_merge().map_err(unread)?;
        Self::filled(Self::plain(doc)?)
    }

    fn filled(doc: Value) -> Result<Value, Refusal> {
        if doc.is_null() {
            return Refusal::because("The compose file is empty.");
        }
        Ok(doc)
    }

    fn plain(value: Yaml) -> Result<Value, Refusal> {
        Ok(match value {
            Yaml::Null => Value::Null,
            Yaml::Bool(yes) => Value::Bool(yes),
            Yaml::Number(number) => {
                let whole = number.as_i64().map(Value::from);
                whole
                    .or_else(|| number.as_u64().map(Value::from))
                    .or_else(|| number.as_f64().map(Value::from))
                    .unwrap_or(Value::Null)
            }
            Yaml::String(text) => Value::String(text),
            Yaml::Sequence(list) => Value::Array(
                list.into_iter()
                    .map(Self::plain)
                    .collect::<Result<_, _>>()?,
            ),
            Yaml::Mapping(map) => {
                let mut fields = serde_json::Map::new();
                for (key, value) in map {
                    fields.insert(Self::key(key)?, Self::plain(value)?);
                }
                Value::Object(fields)
            }
            Yaml::Tagged(tagged) => {
                return Refusal::because(format!(
                    "The compose file uses the tag {}, which the box does not read.",
                    tagged.tag
                ))
            }
        })
    }

    /// A number or `true` is a fine name for a setting, as Compose has it.
    fn key(key: Yaml) -> Result<String, Refusal> {
        match key {
            Yaml::String(text) => Ok(text),
            Yaml::Number(number) => Ok(number.to_string()),
            Yaml::Bool(yes) => Ok(yes.to_string()),
            _ => Refusal::because("The compose file has a list or a map as the name of a setting."),
        }
    }
}

#[cfg(test)]
mod tests;
