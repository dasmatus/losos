//! What the host answered, and its value.

use super::Answer;
use serde_json::Value;

impl Answer {
    #[must_use]
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// The JSON when the call went through.
    #[must_use]
    pub fn value(self) -> Option<Value> {
        self.ok().then_some(self.json)
    }
}
