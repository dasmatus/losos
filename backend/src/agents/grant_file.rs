//! The grants on disk: `$LOSOS_STATE_DIR/agent-grants.json`, by sign-in
//! name.

use std::path::{Path, PathBuf};

use super::{GrantBook, Grants};
use crate::people::{Person, ADMINS};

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
        GrantFile::from_env().shape(person)
    }

    /// `person` as their AI tools act: no administrator unless granted.
    #[must_use]
    pub fn shape(&self, mut person: Person) -> Person {
        self.of(person.name()).shape(person.groups_mut(), ADMINS);
        person
    }

    fn all(&self) -> GrantBook {
        std::fs::read(&self.path).map_or_default(|bytes| GrantBook::read(&bytes))
    }

    /// `person`'s grants; none when they set none.
    #[must_use]
    pub fn of(&self, person: &str) -> Grants {
        self.all().of(person)
    }

    /// Keep `grants` for `person`: written beside, then renamed over.
    /// # Errors
    /// When the file cannot be written.
    pub fn set(&self, person: &str, grants: Grants) -> std::io::Result<()> {
        let mut all = self.all();
        all.set(person, grants);
        let next = self.path.with_extension("json.new");
        std::fs::write(&next, serde_json::to_vec_pretty(&all)?)?;
        std::fs::rename(&next, &self.path)
    }
}
