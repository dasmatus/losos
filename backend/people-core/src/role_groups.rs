//! The groups a role puts a person in.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

use serde::{Deserialize, Serialize};

use crate::group::Group;

/// One custom role as the administrator saved it. Change its sections and
/// everyone with the role moves with them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, take(name), new)]
pub struct Preset {
    name: String,
    /// Section names, without the `losos-` prefix.
    sections: Vec<String>,
}

impl Preset {
    /// The groups this role puts a person in: its mark with `id`, and a
    /// group for each section.
    #[must_use]
    pub fn groups(&self, id: &str) -> Vec<String> {
        let mut out = vec![format!("{}{id}", Group::custom_prefix())];
        out.extend(self.sections.iter().map(|part| format!("losos-{part}")));
        out
    }

    /// The groups to write for a request's `groups`: a role's bundle
    /// replaces the rest, so no administrator is also a guest.
    ///
    /// # Errors
    /// With the name of a custom role nobody saved.
    pub fn normalize(
        groups: &[String],
        presets: &BTreeMap<String, Preset>,
    ) -> Result<Vec<String>, String> {
        if Group::Admins.is_in(groups) {
            return Ok(vec![Group::Admins.name().to_string()]);
        }
        if Group::Guests.is_in(groups) {
            return Ok(vec![
                Group::Guests.name().to_string(),
                "losos-account".to_string(),
            ]);
        }
        if let Some(id) = Group::custom_role(groups) {
            return presets
                .get(id)
                .map(|preset| preset.groups(id))
                .ok_or_else(|| format!("there is no role called {id} on this box"));
        }
        Ok(groups
            .iter()
            .filter(|group| *group != Group::Owner.name())
            .cloned()
            .collect())
    }
}

impl Group {
    /// What a custom role's mark starts with; the role's id follows.
    #[must_use]
    pub const fn custom_prefix() -> &'static str {
        "losos-role-"
    }

    /// The id of the first custom role in `groups`.
    #[must_use]
    pub fn custom_role(groups: &[String]) -> Option<&str> {
        groups
            .iter()
            .find_map(|group| group.strip_prefix(Self::custom_prefix()))
    }
}
