//! The messages of QEMU's monitor (QMP), one line of JSON each.

use alloc::format;
use alloc::string::String;

use anyhow::{bail, ensure};
use serde_json::{json, Value};

/// What is asked of QEMU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Ends the greeting; QEMU takes nothing else before it.
    Capabilities,
    Status,
    PowerButton,
}

impl Ask {
    /// The line to send.
    #[must_use]
    pub fn line(self) -> String {
        let command = match self {
            Self::Capabilities => "qmp_capabilities",
            Self::Status => "query-status",
            Self::PowerButton => "system_powerdown",
        };
        format!("{}\n", json!({ "execute": command }))
    }
}

/// The message that is waited for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Awaited {
    Greeting,
    Answer,
}

impl Awaited {
    /// What `line` brings, or nothing when it is an event in between.
    ///
    /// # Errors
    /// It is no message, or QEMU refuses what was asked.
    pub fn read(self, line: &str) -> anyhow::Result<Option<Value>> {
        let key = match self {
            Self::Greeting => "QMP",
            Self::Answer => "return",
        };
        let mut message: Value = serde_json::from_str(line)?;
        if let Some(why) = message.get("error") {
            bail!("QEMU says {why}");
        }
        Ok(message.get_mut(key).map(Value::take))
    }

    /// Whether the answer to [`Ask::Status`] is of a guest that runs.
    ///
    /// # Errors
    /// It does not run.
    pub fn running(status: &Value) -> anyhow::Result<()> {
        ensure!(status["running"] == true, "the machine is not running");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Ask, Awaited};
    use alloc::string::ToString as _;
    use serde_json::json;

    #[test]
    fn a_question_is_one_line() {
        assert_eq!(Ask::Status.line(), "{\"execute\":\"query-status\"}\n");
    }

    #[test]
    fn an_event_is_skipped_and_a_refusal_is_told() {
        let event = Awaited::Answer.read(r#"{"event":"RESUME"}"#);
        assert_eq!(event.expect("a message"), None);
        let greeting = Awaited::Greeting.read(r#"{"QMP":{}}"#);
        assert_eq!(greeting.expect("a message"), Some(json!({})));
        let why = Awaited::Answer.read(r#"{"error":{"desc":"no"}}"#);
        let why = why.expect_err("refused").to_string();
        assert_eq!(why, r#"QEMU says {"desc":"no"}"#);
        assert!(Awaited::Answer.read("hello").is_err());
    }

    #[test]
    fn only_a_guest_that_runs_is_well() {
        assert!(Awaited::running(&json!({ "running": true })).is_ok());
        assert!(Awaited::running(&json!({ "running": false })).is_err());
        assert!(Awaited::running(&json!({})).is_err());
    }
}
