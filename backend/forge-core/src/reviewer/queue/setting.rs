//! A repository's AI review setting: who may change it, and its JSON.

use alloc::string::String;

use serde_json::{json, Value};

use super::Bot;
use crate::records::Permission;

/// The setting as the pages show it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Setting {
    enabled: bool,
    /// The box has a code model and LosOS Reviewer is on.
    available: bool,
    model: Option<String>,
    /// What the person asking may do in the repository.
    permission: Permission,
}

impl Setting {
    #[must_use]
    pub fn json(&self) -> Value {
        json!({
            "enabled": self.enabled,
            "available": self.available,
            "model": self.model,
            "reviewer": { "login": Bot::login(), "full_name": Bot::name() },
            "canChange": self.permission >= Permission::Admin,
        })
    }
}

/// Why the setting is not changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotAdmin,
    /// LosOS Reviewer is off in the box's AI settings.
    Off,
    /// The box has no code model to review with.
    NoModel,
}

impl Refusal {
    /// Why `permission` may not set it to `enabled`, if it may not. `blocked`:
    /// the AI settings refuse reviews. `model`: there is one to review with.
    #[must_use]
    pub fn of(permission: Permission, enabled: bool, blocked: bool, model: bool) -> Option<Self> {
        if permission < Permission::Admin {
            Some(Refusal::NotAdmin)
        } else if enabled && blocked {
            Some(Refusal::Off)
        } else if enabled && !model {
            Some(Refusal::NoModel)
        } else {
            None
        }
    }

    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Refusal::NotAdmin => "Only the repository's administrators may change it.",
            Refusal::Off => {
                "LosOS Reviewer is experimental and off. Turn it on under Settings → AI."
            }
            Refusal::NoModel => {
                "LosOS Reviewer needs the box's code model (the one Build with AI runs). Turn the master AI switch off under Settings → AI, then turn on LosOS Reviewer."
            }
        }
    }
}
