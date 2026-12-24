//! What a model can do, from Ollama's `/api/show`, so that one without
//! tools never receives a `tools` field and one without thinking never a
//! reasoning one.

use serde_json::Value;

/// Ollama's word on one model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub tools: bool,
    pub thinking: bool,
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
mod tests {
    use super::*;
    use serde_json::json;

    fn read(shown: Option<&Value>) -> (bool, bool) {
        let can = Capabilities::read(shown);
        (can.tools, can.thinking)
    }

    #[test]
    fn a_silent_server_reads_as_tools_without_thinking() {
        assert_eq!(read(None), (true, false));
        assert_eq!(read(Some(&json!({ "error": "no model" }))), (true, false));
        let all = json!({ "capabilities": ["completion", "tools", "thinking"] });
        assert_eq!(read(Some(&all)), (true, true));
        let bare = json!({ "capabilities": ["completion"] });
        assert_eq!(read(Some(&bare)), (false, false));
    }
}
