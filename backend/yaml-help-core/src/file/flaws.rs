//! Whether a word is one a type takes, and what only Mesh CI can say.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_ci_core::workflow::Workflow;
use serde_json::{Map, Value};

use super::{checks::Checks, YamlFile};
use crate::{kind::Kind, types::Type};

impl YamlFile {
    /// The name in `data:/var/lib/data`.
    pub(super) fn referred(text: &str) -> &str {
        text.split(':').next().unwrap_or_default()
    }

    pub(super) fn takes(&self, one: &Type, text: &str) -> bool {
        match one {
            Type::Number => text.replace('_', "").parse::<f64>().is_ok(),
            Type::Truth => {
                // cloud-init reads the older YAML, which has more words for it.
                let old = ["yes", "no", "on", "off"].contains(&text.to_ascii_lowercase().as_str());
                matches!(text, "true" | "false" | "True" | "False" | "TRUE" | "FALSE")
                    || old && self.kind == Kind::CloudInit
            }
            Type::Literal(word) => word == text,
            Type::Named(_) => self.choices(one).iter().any(|word| word == text),
            Type::Reference(place) => {
                let name = Self::referred(text);
                let path = name.starts_with(['.', '/', '~']);
                path || self.names.top(place).iter().any(|own| own == name)
            }
            _ => false,
        }
    }

    pub(super) fn choices(&self, one: &Type) -> Vec<String> {
        match one {
            Type::Literal(word) => Vec::from([word.clone()]),
            Type::Named(name) => self.schema.choices(name).unwrap_or_default(),
            _ => Vec::new(),
        }
    }
}

impl Checks<'_> {
    /// What starts the workflow, and, when nothing else is wrong, what Mesh
    /// CI itself says to it.
    pub(super) fn workflow(&mut self) {
        let on = Checks::path(&["on"]);
        let entries = self.file().names.entries().iter();
        let events = entries.filter(|entry| {
            let key = entry.is_key() && entry.place() == on.as_slice();
            key || !entry.is_key() && entry.path().starts_with(&on) && entry.path().len() <= 2
        });
        let events: Vec<&String> = events.map(crate::entry::Entry::text).collect();
        let starts = |event: &&String| matches!(event.as_str(), "push" | "workflow_dispatch");
        let never = !events.is_empty() && !events.iter().any(starts);
        let key = |name: &str| {
            let path = Checks::path(&[name]);
            let mut entries = self.file().names.entries().iter();
            let entry = entries.find(|entry| entry.is_key() && *entry.path() == path)?;
            Some(entry.range().clone())
        };
        let (on, jobs) = (key("on"), key("jobs"));
        if let Some(on) = on.filter(|_| never) {
            self.say(&on, "event", None);
        }
        if self.found() {
            return;
        }
        let document = serde_yaml::from_str(&self.file().text).ok();
        let document: Option<Value> = document.map(|document| YamlFile::plain(&document));
        let read = document.map(|document| Workflow::from_document("", document));
        if let (Some(Err(why)), Some(jobs)) = (read, jobs) {
            let why = why.trim_start_matches(": ").to_string();
            self.say(&jobs, "workflow", Some(why));
        }
    }
}

impl YamlFile {
    /// YAML as JSON, which is how Mesh CI takes a workflow.
    fn plain(yaml: &serde_yaml::Value) -> Value {
        use serde_yaml::Value as Yaml;
        match yaml {
            Yaml::Null => Value::Null,
            Yaml::Bool(truth) => Value::Bool(*truth),
            Yaml::Number(number) => serde_json::to_value(number).unwrap_or_default(),
            Yaml::String(text) => Value::String(text.clone()),
            Yaml::Sequence(items) => items.iter().map(Self::plain).collect(),
            Yaml::Mapping(entries) => {
                let mut plain = Map::new();
                for (key, value) in entries {
                    let key = match Self::plain(key) {
                        Value::String(key) => key,
                        other => other.to_string(),
                    };
                    plain.insert(key, Self::plain(value));
                }
                Value::Object(plain)
            }
            Yaml::Tagged(tagged) => Self::plain(&tagged.value),
        }
    }
}
