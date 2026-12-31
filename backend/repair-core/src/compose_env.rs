//! A service's settings, which Compose takes as a map or as a list of
//! `NAME=value`.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

/// One service's `environment`.
pub(crate) struct ComposeEnv<'a>(Option<&'a Value>);

impl<'a> ComposeEnv<'a> {
    pub(crate) fn of(service: &'a Value) -> Self {
        Self(service.get("environment"))
    }

    /// Every setting whose name a repair could write, with its value.
    pub(crate) fn pairs(&self) -> Vec<(String, String)> {
        match self.0 {
            Some(Value::Object(map)) => map
                .iter()
                .filter(|(name, _)| Self::is_name(name))
                .map(|(name, value)| (name.clone(), Self::text(value)))
                .collect(),
            Some(Value::Array(list)) => list
                .iter()
                .filter_map(Value::as_str)
                .map(|line| line.split_once('=').unwrap_or((line, "")))
                .filter(|(name, _)| Self::is_name(name))
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn value(&self, name: &str) -> Option<String> {
        self.pairs()
            .into_iter()
            .find(|(one, _)| one == name)
            .map(|(_, value)| value)
    }

    /// Where `name` is in a list, `None` in a map or when it is new.
    pub(crate) fn place(&self, name: &str) -> Option<usize> {
        self.0?.as_array()?.iter().position(|line| {
            line.as_str()
                .is_some_and(|line| line.split('=').next() == Some(name))
        })
    }

    pub(crate) fn is_list(&self) -> bool {
        self.0.is_some_and(Value::is_array)
    }

    /// How many entries a list has.
    pub(crate) fn length(&self) -> usize {
        self.0.and_then(Value::as_array).map_or(0, Vec::len)
    }

    pub(crate) fn is_missing(&self) -> bool {
        self.0.is_none_or(Value::is_null)
    }

    pub(crate) fn is_name(name: &str) -> bool {
        name.len() <= 128
            && name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
            && name
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
    }

    fn text(value: &Value) -> String {
        match value {
            Value::String(text) => text.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        }
    }
}
