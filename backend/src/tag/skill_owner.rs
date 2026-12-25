//! Who may change or remove a skill.

use super::{Skill, EVERYONE};

impl Skill {
    /// Whether `who` may change or remove it: its maker, or an
    /// administrator when it came with the box or belongs to everyone.
    pub(super) fn is_kept_by(&self, who: &str, admin: bool) -> bool {
        if self.builtin || self.owner == EVERYONE {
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
    use crate::tag::{Skill, Tag, EVERYONE};

    fn skill(owner: &str, display: &str) -> Skill {
        Skill {
            slug: "notes".into(),
            display: display.into(),
            prompt: "Answer from the notes.".into(),
            owner: owner.into(),
            builtin: false,
        }
    }

    fn tag(name: &str) -> (assert_fs::TempDir, Tag) {
        let dir = assert_fs::TempDir::new().unwrap();
        let tag = Tag::new(dir.path().join(name));
        (dir, tag)
    }

    #[test]
    fn an_administrator_changes_and_removes_everyones_skill() {
        let (_dir, tag) = tag("everyone.json");
        tag.put_skill("ada", true, skill(EVERYONE, "Notes"))
            .unwrap();
        assert!(tag.put_skill("eva", false, skill("eva", "Mine")).is_err());
        assert!(tag.drop_skill("eva", false, "notes").is_err());
        tag.put_skill("bob", true, skill(EVERYONE, "All notes"))
            .unwrap();
        let kept = tag.state().skills;
        assert!(kept.iter().any(|kept| kept.display == "All notes"));
        tag.drop_skill("ada", true, "notes").unwrap();
        assert!(tag.state().skills.iter().all(|kept| kept.slug != "notes"));
    }

    #[test]
    fn a_persons_skill_stays_their_own() {
        let (_dir, tag) = tag("own.json");
        tag.put_skill("eva", false, skill("eva", "Notes")).unwrap();
        assert!(tag.put_skill("ada", true, skill("ada", "Taken")).is_err());
        assert!(tag.drop_skill("ada", true, "notes").is_err());
        tag.drop_skill("eva", false, "notes").unwrap();
    }
}
