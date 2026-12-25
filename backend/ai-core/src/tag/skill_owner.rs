//! Who may change or remove a skill.

use alloc::format;
use alloc::string::String;

use super::{Skill, TagName};

impl Skill {
    /// Whether `who` may change or remove it: its maker, or an
    /// administrator when it came with the box or belongs to everyone.
    pub(super) fn is_kept_by(&self, who: &str, admin: bool) -> bool {
        if self.builtin || self.owner == TagName::Everyone.text() {
            admin
        } else {
            self.owner == who
        }
    }

    /// The sentence that tells `who` they may not `change` or `retire` it.
    pub(super) fn refusal(&self, who: &str, action: &str) -> String {
        let slug = &self.slug;
        if self.builtin {
            format!("LosOS's {slug} skill is not yours to {action}")
        } else {
            format!("not {who}'s skill: {slug}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tag::State;

    fn skill(owner: &str, display: &str) -> Skill {
        Skill {
            slug: "notes".into(),
            display: display.into(),
            prompt: "Answer from the notes.".into(),
            owner: owner.into(),
            builtin: false,
        }
    }

    #[test]
    fn an_administrator_changes_and_removes_everyones_skill() {
        let mut state = State::seeded();
        let everyone = TagName::Everyone.text();
        state
            .put_skill("ada", true, skill(everyone, "Notes"))
            .unwrap();
        assert!(state.put_skill("eva", false, skill("eva", "Mine")).is_err());
        assert!(state.drop_skill("eva", false, "notes").is_err());
        state
            .put_skill("bob", true, skill(everyone, "All notes"))
            .unwrap();
        assert!(state.skills.iter().any(|kept| kept.display == "All notes"));
        state.drop_skill("ada", true, "notes").unwrap();
        assert!(state.skills.iter().all(|kept| kept.slug != "notes"));
    }

    #[test]
    fn a_persons_skill_stays_their_own() {
        let mut state = State::seeded();
        state
            .put_skill("eva", false, skill("eva", "Notes"))
            .unwrap();
        assert!(state.put_skill("ada", true, skill("ada", "Taken")).is_err());
        assert!(state.drop_skill("ada", true, "notes").is_err());
        state.drop_skill("eva", false, "notes").unwrap();
    }
}
