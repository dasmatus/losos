//! The AI master switch and each feature's own toggle, over the
//! `LOSOS_AI_*` values that `modules/ai.nix` writes.

use alloc::format;
use alloc::string::String;

use serde_json::{json, Value};

/// The switches, over a lookup of the environment's values by name. A name
/// that is unset refuses nothing: the older variables still decide whether
/// a feature has a model.
pub struct Switches<Lookup>(Lookup);

impl<Lookup: Fn(&str) -> Option<String>> Switches<Lookup> {
    #[must_use]
    pub fn of(lookup: Lookup) -> Self {
        Switches(lookup)
    }

    fn flag(&self, name: &str) -> Option<bool> {
        match (self.0)(name)?.trim() {
            "1" | "true" | "yes" => Some(true),
            "0" | "false" | "no" => Some(false),
            _ => None,
        }
    }

    /// The master switch is on: no AI feature may run.
    pub fn disable(&self) -> bool {
        self.flag("LOSOS_AI_DISABLE") == Some(true)
    }

    /// Whether this feature is refused: the master switch, or its own
    /// toggle set to off.
    pub fn blocked(&self, feature: &str) -> bool {
        self.disable() || self.flag(&format!("LOSOS_AI_{feature}")) == Some(false)
    }

    /// Whether this feature was turned on. One that sends anything off the
    /// box needs the word: silence keeps it off.
    fn is_on(&self, feature: &str) -> bool {
        !self.disable() && self.flag(&format!("LOSOS_AI_{feature}")) == Some(true)
    }

    /// Whether this feature may run.
    pub fn allowed(&self, feature: &str) -> bool {
        !self.blocked(feature)
    }

    /// `GET /api/ai`: the master switch and each feature as they are now.
    pub fn view(&self) -> Value {
        json!({
            "disable": self.disable(),
            "office": self.allowed("OFFICE"),
            "assistant": self.allowed("ASSISTANT"),
            "builder": self.allowed("BUILDER"),
            "tag": self.allowed("TAG"),
            "review": self.allowed("REVIEW"),
            "issues": self.allowed("ISSUES"),
            "lend": self.allowed("LEND"),
            "callsAgent": self.allowed("CALLS_AGENT"),
            "faces": self.allowed("FACES"),
            "repair": self.is_on("REPAIR"),
        })
    }
}

#[cfg(test)]
mod tests;
