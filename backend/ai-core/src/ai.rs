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
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    fn with_flags(pairs: &'static [(&str, &str)]) -> Switches<impl Fn(&str) -> Option<String>> {
        Switches::of(|name| {
            let (_, value) = pairs.iter().find(|(known, _)| *known == name)?;
            Some(value.to_string())
        })
    }

    #[test]
    fn unset_flags_block_nothing() {
        let ai = with_flags(&[]);
        assert!(!ai.disable());
        assert!(!ai.blocked("BUILDER"));
        assert!(!ai.blocked("ISSUES"));
        assert!(ai.allowed("OFFICE"));
    }

    #[test]
    fn master_on_blocks_every_feature() {
        let ai = with_flags(&[("LOSOS_AI_DISABLE", "1"), ("LOSOS_AI_OFFICE", "1")]);
        assert!(ai.disable());
        assert!(ai.blocked("OFFICE"));
        assert!(ai.blocked("ASSISTANT"));
        assert!(ai.blocked("ISSUES"));
        assert!(ai.blocked("REVIEW"));
        let view = ai.view();
        assert_eq!(view["disable"], true);
        assert_eq!(view["office"], false);
        assert_eq!(view["issues"], false);
    }

    #[test]
    fn master_off_office_on_issues_off() {
        let ai = with_flags(&[
            ("LOSOS_AI_DISABLE", "0"),
            ("LOSOS_AI_OFFICE", "1"),
            ("LOSOS_AI_ASSISTANT", "0"),
            ("LOSOS_AI_ISSUES", "0"),
            ("LOSOS_AI_REVIEW", "0"),
        ]);
        assert!(!ai.disable());
        assert!(ai.allowed("OFFICE"));
        assert!(ai.blocked("ASSISTANT"));
        assert!(ai.blocked("ISSUES"));
        assert!(ai.blocked("REVIEW"));
        let view = ai.view();
        assert_eq!(view["disable"], false);
        assert_eq!(view["office"], true);
        assert_eq!(view["assistant"], false);
        assert_eq!(view["issues"], false);
    }
}
