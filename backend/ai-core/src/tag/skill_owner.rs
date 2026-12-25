//! Who may change or remove a skill.

use alloc::format;
use alloc::string::String;

use super::{Skill, TagName};

impl Skill {
    /// Whether `who` may change or remove it: its maker, or an
    /// administrator when it came with the box or belongs to everyone.
    pub(super) fn is_kept_by(&self, who: &str, admin: bool) -> bool {
        if self.builtin() || *self.owner() == TagName::Everyone.text() {
            admin
        } else {
            *self.owner() == who
        }
    }

    /// The sentence that tells `who` they may not `change` or `retire` it.
    pub(super) fn refusal(&self, who: &str, action: &str) -> String {
        let slug = self.slug();
        if self.builtin() {
            format!("LosOS's {slug} skill is not yours to {action}")
        } else {
            format!("not {who}'s skill: {slug}")
        }
    }
}

#[cfg(test)]
mod tests;
