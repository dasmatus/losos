//! The custom roles of the gateway's people, and which access can be given.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_people_core::group::Group;
use losos_people_core::role_groups::Preset;

use super::Roster;
use crate::refusal::Refusal;

impl Roster {
    /// Save a custom role, under `id` or a new one. Everyone who has it
    /// moves with it.
    ///
    /// # Errors
    /// The name or a section is not one, or the name is taken.
    pub fn put_role(
        &mut self,
        id: Option<&str>,
        name: &str,
        parts: &[String],
        sections: &BTreeSet<String>,
    ) -> Result<String, Refusal> {
        let known: Vec<&str> = sections.iter().map(String::as_str).collect();
        let preset =
            Preset::checked(name, parts, &known).map_err(|why| Refusal::Rule(why.to_string()))?;
        let groups = preset.clone();
        let id = self
            .set
            .roles_mut()
            .put(id, preset)
            .map_err(|why| Refusal::Rule(why.to_string()))?;
        self.regroup(&id, &groups.groups(&id));
        Ok(id)
    }

    /// Forget a custom role. Whoever had it keeps their own account and
    /// nothing else.
    ///
    /// # Errors
    /// Nobody saved it.
    pub fn remove_role(&mut self, id: &str) -> Result<(), Refusal> {
        let removed = self.set.roles_mut().remove(id);
        removed.map_err(|_| Refusal::Rule(format!("there is no role called {id}")))?;
        self.regroup(id, &["losos-account".to_string()]);
        Ok(())
    }

    fn regroup(&mut self, id: &str, groups: &[String]) {
        for person in self.set.people_mut().values_mut() {
            if Group::custom_role(person.groups()) == Some(id) {
                person.set_groups(groups.to_vec());
            }
        }
    }

    /// `asked`, each one a group to hand out, as the role in them bundles
    /// them.
    pub(super) fn groups(
        &self,
        asked: &[String],
        sections: &BTreeSet<String>,
    ) -> Result<Vec<String>, Refusal> {
        let open = [Group::Admins, Group::Viewers, Group::Guests].map(Group::name);
        let may = |group: &str| {
            open.contains(&group)
                || Group::custom_role(&[group.to_string()]).is_some()
                || group
                    .strip_prefix("losos-")
                    .is_some_and(|part| sections.contains(part))
        };
        if let Some(group) = asked.iter().find(|group| !may(group)) {
            let why = format!("{group} is not a group a box hands out");
            return Err(Refusal::Rule(why));
        }
        Preset::normalize(asked, self.set.roles().roles()).map_err(Refusal::Rule)
    }
}
