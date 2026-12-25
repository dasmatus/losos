//! What a person lets the AI tools on their computers do beyond reading:
//! change things, act as the administrator they are, and reach super duper
//! secure messaging. Each is off until the person turns it on.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::tool::{Kind, Tool};

/// One person's grants.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields,
)]
#[fields(get(write, admin), edit, with)]
#[serde(default, rename_all = "camelCase")]
pub struct Grants {
    /// Calls that change something; a destructive one is still confirmed.
    write: bool,
    /// The person's administrator rights, when they have them.
    admin: bool,
    /// Super duper secure messaging.
    secure: bool,
}

/// Why the companion may not make a call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The route is no tool (`agents.json`'s `never`).
    NotATool,
    /// A tool of super duper secure messaging, not granted.
    Secure,
    /// A write, not granted.
    ReadOnly,
    /// A destructive call without its own name in `X-Losos-Confirm`.
    Unconfirmed(String),
}

impl Refusal {
    /// The sentence the caller is answered with.
    #[must_use]
    pub fn sentence(&self) -> String {
        match self {
            Refusal::NotATool => "AI tools cannot make this call on a LosOS box".into(),
            Refusal::Secure => "super duper secure messaging is closed to your AI tools; \
                                open it with losos agents grant --secure"
                .into(),
            Refusal::ReadOnly => "your AI tools only read; let them change things with \
                                  losos agents grant --write"
                .into(),
            Refusal::Unconfirmed(name) => {
                format!("{name} cannot be undone: ask the person, then confirm it by name")
            }
        }
    }
}

impl Grants {
    /// Whether the companion may call `tool`, confirmed with `confirm`.
    /// # Errors
    /// The [`Refusal`] that stops it.
    pub fn check(self, tool: Option<&Tool>, confirm: Option<&str>) -> Result<(), Refusal> {
        let tool = tool.ok_or(Refusal::NotATool)?;
        if tool.secure() && !self.secure {
            return Err(Refusal::Secure);
        }
        match tool.kind() {
            Kind::Read => Ok(()),
            _ if !self.write => Err(Refusal::ReadOnly),
            Kind::Destructive if confirm != Some(tool.name().as_str()) => {
                Err(Refusal::Unconfirmed(tool.name().clone()))
            }
            Kind::Write | Kind::Destructive => Ok(()),
        }
    }

    /// Shape `groups`, a person's, to what their AI tools act with: without
    /// `admins`, the administrators' group, unless that is granted.
    pub fn shape(self, groups: &mut Vec<String>, admins: &str) {
        if !self.admin {
            groups.retain(|group| group != admins);
        }
    }
}
