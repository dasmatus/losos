//! Which services of a project's file the one that matters needs. The rest
//! are proxies, updaters and tools the box has its own of.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::env_merge::EnvMerge;

/// The services of one file.
pub(crate) struct Reachable<'a>(&'a Map<String, Value>);

impl<'a> Reachable<'a> {
    pub(crate) fn new(services: &'a Map<String, Value>) -> Self {
        Self(services)
    }

    /// `first` and everything they depend on or name in a setting.
    pub(crate) fn from(&self, first: &[String]) -> Vec<String> {
        let mut found = first.to_vec();
        let mut at = 0;
        while let Some(service) = found.get(at).and_then(|name| self.0.get(name)) {
            let more: Vec<String> = self
                .0
                .keys()
                .filter(|name| !found.contains(name) && Self::needs(service, name))
                .cloned()
                .collect();
            found.extend(more);
            at += 1;
        }
        found
    }

    fn needs(service: &Value, name: &str) -> bool {
        let depends = match service.get("depends_on") {
            Some(Value::Array(names)) => names.iter().any(|one| one.as_str() == Some(name)),
            Some(Value::Object(names)) => names.contains_key(name),
            _ => false,
        };
        depends
            || EnvMerge::texts(service)
                .iter()
                .any(|text| Self::names(text, name))
    }

    /// Whether a word of `text` is `name`, the way a host is written.
    fn names(text: &str, name: &str) -> bool {
        let is_part = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_');
        text.split(|letter: char| !is_part(letter))
            .any(|word| word == name)
    }

    /// `depends_on` of `service` with only the services that are `kept`.
    pub(crate) fn depends(service: &Value, kept: &[String]) -> Option<Value> {
        let is_kept = |name: &str| kept.iter().any(|one| one == name);
        let value = match service.get("depends_on")? {
            Value::Array(names) => Value::Array(
                names
                    .iter()
                    .filter(|one| one.as_str().is_some_and(is_kept))
                    .cloned()
                    .collect(),
            ),
            Value::Object(names) => Value::Object(
                names
                    .iter()
                    .filter(|(name, _)| is_kept(name))
                    .map(|(name, how)| (name.to_owned(), how.clone()))
                    .collect(),
            ),
            _ => return None,
        };
        let is_empty = value.as_array().is_some_and(Vec::is_empty)
            || value.as_object().is_some_and(Map::is_empty);
        (!is_empty).then_some(value)
    }
}
