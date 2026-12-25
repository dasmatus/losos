//! What a model can do, from Ollama's `/api/show`, so that one without
//! tools never receives a `tools` field and one without thinking never a
//! reasoning one.

use serde_json::Value;

/// Ollama's word on one model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Capabilities {
    tools: bool,
    thinking: bool,
}

impl Capabilities {
    /// From the server's answer. One that did not answer, or does not know
    /// the model yet, reads as tools without thinking, and the ask's own
    /// error then says what is wrong.
    #[must_use]
    pub fn read(shown: Option<&Value>) -> Self {
        let list = shown
            .and_then(|value| value.get("capabilities"))
            .and_then(Value::as_array);
        let has = |name: &str| list.map(|all| all.iter().any(|one| one.as_str() == Some(name)));
        Self {
            tools: has("tools").unwrap_or(true),
            thinking: has("thinking").unwrap_or(false),
        }
    }
}

#[cfg(test)]
mod tests;
