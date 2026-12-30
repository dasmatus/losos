//! Roles: names for bundles of the groups `backend/sections.json` already
//! reads. Nothing here decides access on its own; `losos-people-core` says
//! which groups a role puts a person in, and [`crate::sections`] goes on
//! reading the groups. The custom roles an administrator saved live in
//! `/var/lib/losos/roles.json`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use losos_people_core::group::Group;
use losos_people_core::saved_roles::SavedRoles;

pub use losos_people_core::role::{Role, Standing};
pub use losos_people_core::role_groups::Preset;

/// Guests: their own account, and no part of the box to change.
pub const GUESTS: &str = Group::Guests.name();
/// What a custom role's mark starts with; the role's id follows.
pub const CUSTOM: &str = Group::custom_prefix();
/// Where custom roles are kept.
const DEFAULT_FILE: &str = "/var/lib/losos/roles.json";

/// [`Standing::of`].
#[must_use]
pub fn role_of(groups: &[String]) -> Standing {
    Standing::of(groups)
}

/// [`Role::may_moderate`].
pub(crate) fn may_moderate(actor: Role, target: Role) -> bool {
    actor.may_moderate(target)
}

/// [`Preset::groups`].
pub(crate) fn preset_groups(id: &str, preset: &Preset) -> Vec<String> {
    preset.groups(id)
}

/// [`Preset::normalize`].
pub(crate) fn normalize(
    groups: &[String],
    presets: &BTreeMap<String, Preset>,
) -> Result<Vec<String>, String> {
    Preset::normalize(groups, presets)
}

/// The custom roles. One lock around every read-modify-write.
pub struct Presets {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Presets {
    pub fn new(path: impl Into<PathBuf>) -> Presets {
        Presets {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }

    pub fn from_env() -> Presets {
        Presets::new(
            std::env::var_os("LOSOS_ROLES_FILE")
                .filter(|v| !v.is_empty())
                .map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from),
        )
    }

    fn read(&self) -> anyhow::Result<SavedRoles> {
        match std::fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| anyhow::anyhow!("reading {}: {e}", self.path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(SavedRoles::default()),
            Err(e) => Err(anyhow::anyhow!("reading {}: {e}", self.path.display())),
        }
    }

    fn write(&self, saved: &SavedRoles) -> anyhow::Result<()> {
        crate::moderation::write_atomic(&self.path, &serde_json::to_vec_pretty(saved)?)
    }

    /// Every custom role, by id.
    pub fn all(&self) -> BTreeMap<String, Preset> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.read().map_or_default(|saved| saved.roles().clone())
    }

    /// Save a role under `id`, or under a new id made from its name.
    /// Returns the id.
    pub(crate) fn put(
        &self,
        id: Option<&str>,
        name: &str,
        sections: &[String],
    ) -> anyhow::Result<String> {
        let preset = Preset::checked(name, sections, &crate::sections::names())?;
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut saved = self.read()?;
        let id = saved.put(id, preset)?;
        self.write(&saved)?;
        Ok(id)
    }

    /// Put the edge gateway's roles in place of those it sent `before`.
    pub(crate) fn take_shared(&self, before: &[String], shared: &SavedRoles) -> anyhow::Result<()> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut saved = self.read()?;
        saved.take_shared(before, shared);
        self.write(&saved)
    }

    /// Forget a custom role.
    pub(crate) fn remove(&self, id: &str) -> anyhow::Result<()> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut saved = self.read()?;
        saved.remove(id)?;
        self.write(&saved)
    }
}

#[cfg(test)]
mod tests;
