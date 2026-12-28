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
mod tests;
