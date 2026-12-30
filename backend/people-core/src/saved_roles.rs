//! The custom roles an administrator saved, as `roles.json` holds them.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::refused::{BadDetails, Refused};
use crate::role_groups::Preset;

/// Every custom role, by id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct SavedRoles {
    #[serde(default)]
    roles: BTreeMap<String, Preset>,
}

impl SavedRoles {
    /// At most this many, so the role picker stays a picker.
    #[must_use]
    pub const fn most() -> usize {
        16
    }

    /// Save `preset` under `id`, or under a new id made from its name.
    /// Returns the id.
    ///
    /// # Errors
    /// When nobody saved `id`, the name is taken or the box is full.
    pub fn put(&mut self, id: Option<&str>, preset: Preset) -> anyhow::Result<String> {
        let id = match id {
            Some(id) if self.roles.contains_key(id) => id.to_string(),
            Some(id) => return Err(Refused::Unknown(id.to_string()).into()),
            None => self.new_id(preset.name())?,
        };
        if self
            .roles
            .iter()
            .any(|(other, saved)| *other != id && saved.name().eq_ignore_ascii_case(preset.name()))
        {
            return Err(Refused::Taken(preset.into_name()).into());
        }
        self.roles.insert(id.clone(), preset);
        Ok(id)
    }

    /// Put the edge gateway's roles in place of the ones it sent `before`.
    /// A role only this box has stays.
    pub fn take_shared(&mut self, before: &[String], shared: &SavedRoles) {
        self.roles.retain(|id, _| !before.contains(id));
        self.roles.extend(shared.roles.clone());
    }

    /// Forget a custom role.
    ///
    /// # Errors
    /// When nobody saved it.
    pub fn remove(&mut self, id: &str) -> Result<(), Refused> {
        match self.roles.remove(id) {
            Some(_) => Ok(()),
            None => Err(Refused::Unknown(id.to_string())),
        }
    }

    /// An id for a role called `name` that no other role has.
    fn new_id(&self, name: &str) -> Result<String, BadDetails> {
        if self.roles.len() >= Self::most() {
            return Err(BadDetails::new(format!(
                "a box keeps at most {} roles of its own",
                Self::most()
            )));
        }
        let base = match Self::slug(name) {
            slug if slug.starts_with(|first: char| first.is_ascii_lowercase()) => slug,
            slug => format!("role-{slug}").trim_end_matches('-').to_string(),
        };
        let mut id = base.clone();
        let mut next = 2;
        while self.roles.contains_key(&id) {
            id = format!("{base}-{next}");
            next += 1;
        }
        Ok(id)
    }

    /// The id a role's name gets: lower-case letters, digits and `-`.
    fn slug(name: &str) -> String {
        let mut out = String::new();
        for letter in name.chars().flat_map(char::to_lowercase) {
            if letter.is_ascii_alphanumeric() {
                out.push(letter);
            } else if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            if out.len() >= 24 {
                break;
            }
        }
        out.trim_end_matches('-').to_string()
    }
}

impl Preset {
    /// Check a role's name, and its sections against the `known` ones.
    ///
    /// # Errors
    /// With what is wrong with them.
    pub fn checked(name: &str, sections: &[String], known: &[&str]) -> Result<Preset, BadDetails> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 40 || name.chars().any(char::is_control) {
            return Err(BadDetails::new(
                "a role's name is one line of 1 to 40 characters".into(),
            ));
        }
        let mut parts: Vec<String> = Vec::new();
        for section in sections {
            if !known.contains(&section.as_str()) {
                return Err(BadDetails::new(format!(
                    "{section} is not a part of the box"
                )));
            }
            if !parts.contains(section) {
                parts.push(section.clone());
            }
        }
        Ok(Preset::new(name.to_string(), parts))
    }
}
