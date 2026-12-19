//! What a person lets the AI tools on their computers do beyond reading:
//! change things, act as the administrator they are, and reach super duper
//! secure messaging. Each is off until the person turns it on, and kept in
//! `$LOSOS_STATE_DIR/agent-grants.json`, by sign-in name.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::tool::{Kind, Tool};
use crate::people::Person;

/// One person's grants.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Grants {
    /// Calls that change something; a destructive one is still confirmed.
    pub write: bool,
    /// The person's administrator rights, when they have them.
    pub admin: bool,
    /// Super duper secure messaging.
    pub secure: bool,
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
            Kind::Destructive if confirm != Some(tool.name.as_str()) => {
                Err(Refusal::Unconfirmed(tool.name.clone()))
            }
            Kind::Write | Kind::Destructive => Ok(()),
        }
    }

    /// `person` as their AI tools act: no administrator unless granted.
    #[must_use]
    pub fn shape(self, mut person: Person) -> Person {
        if !self.admin {
            person.groups.retain(|group| group != crate::people::ADMINS);
        }
        person
    }
}

/// The file the grants are kept in.
#[derive(Debug, Clone)]
pub struct GrantFile {
    path: PathBuf,
}

impl GrantFile {
    /// `agent-grants.json` in `$LOSOS_STATE_DIR`.
    #[must_use]
    pub fn from_env() -> GrantFile {
        let dir = std::env::var("LOSOS_STATE_DIR").unwrap_or_else(|_| "/var/lib/losos".into());
        GrantFile::at(&PathBuf::from(dir))
    }

    /// `agent-grants.json` in `dir`.
    #[must_use]
    pub fn at(dir: &Path) -> GrantFile {
        GrantFile {
            path: dir.join("agent-grants.json"),
        }
    }

    /// `person` as the AI tools they signed in act, by their grants.
    #[must_use]
    pub fn agent(person: Person) -> Person {
        GrantFile::from_env().of(&person.name).shape(person)
    }

    fn all(&self) -> BTreeMap<String, Grants> {
        std::fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// `person`'s grants; none when they set none.
    #[must_use]
    pub fn of(&self, person: &str) -> Grants {
        self.all().get(person).copied().unwrap_or_default()
    }

    /// Keep `grants` for `person`: written beside, then renamed over.
    /// # Errors
    /// When the file cannot be written.
    pub fn set(&self, person: &str, grants: Grants) -> std::io::Result<()> {
        let mut all = self.all();
        if grants == Grants::default() {
            all.remove(person);
        } else {
            all.insert(person.to_string(), grants);
        }
        let next = self.path.with_extension("json.new");
        std::fs::write(&next, serde_json::to_vec_pretty(&all)?)?;
        std::fs::rename(&next, &self.path)
    }
}
