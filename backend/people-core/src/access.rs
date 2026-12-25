//! Which groups people are in: their access, and the marks lososd keeps.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use anyhow::bail;

use crate::document::Document;
use crate::group::Group;
use crate::refused::Refused;

impl Document {
    /// Give `name` the access groups in `groups` in place of the ones they
    /// have. Same refusals as [`Document::remove`].
    ///
    /// # Errors
    /// When the change is refused.
    pub fn set_access(
        &mut self,
        name: &str,
        groups: &[String],
        by: Option<&str>,
    ) -> Result<(), Refused> {
        self.within_reach(name, by)?.replace_access(groups);
        self.still_has_admin()
    }

    /// Put `name` in `group`, and say whether they were not in it yet.
    ///
    /// # Errors
    /// When nobody has that name.
    pub fn ensure_group(&mut self, name: &str, group: &str) -> anyhow::Result<bool> {
        let Some(record) = self.users_mut().get_mut(name) else {
            bail!("{name} has no account");
        };
        if record.groups().iter().any(|held| held == group) {
            return Ok(false);
        }
        record.groups_mut().push(group.to_string());
        Ok(true)
    }

    /// Put each person in exactly the marks `marks` names for them (none
    /// for a person it leaves out), and say whether anything changed.
    pub fn set_marks(&mut self, marks: &BTreeMap<String, Vec<&'static str>>) -> bool {
        let mut changed = false;
        for (name, record) in self.users_mut() {
            let want = marks.get(name).map_or(&[][..], Vec::as_slice);
            let mut next: Vec<String> = record
                .groups()
                .iter()
                .filter(|group| !Group::is_mark(group))
                .cloned()
                .collect();
            next.extend(want.iter().map(ToString::to_string));
            if next != *record.groups() {
                record.set_groups(next);
                changed = true;
            }
        }
        changed
    }
}
