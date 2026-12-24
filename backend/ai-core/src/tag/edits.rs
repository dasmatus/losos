//! Editing the areas, the assistants, the skills and the clearances, and
//! who may.

use alloc::format;
use alloc::string::{String, ToString};

use losos_visibility::Visibility;

use super::job::Job;
use super::{Area, Assistant, Conversation, Limit, Skill, State, TagName};

impl State {
    /// Grade one piece of the box's data. A person grades their own, an
    /// administrator anyone's, everyone's included.
    /// # Errors
    /// The reason, when the area is refused.
    pub fn put_area(&mut self, who: &str, admin: bool, next: Area) -> Result<(), String> {
        next.checked()?;
        let owner = if admin {
            next.owner.clone()
        } else {
            who.to_string()
        };
        let next = Area { owner, ..next };
        let same = |area: &&mut Area| area.kind == next.kind && area.reference == next.reference;
        if let Some(kept) = self.areas.iter_mut().find(same) {
            *kept = next;
            return Ok(());
        }
        let most = Limit::Areas.count();
        if self.areas.len() >= most {
            return Err(format!("a box grades at most {most} areas"));
        }
        self.areas.push(next);
        Ok(())
    }

    /// Add or replace an assistant. Only its maker edits it, and an
    /// administrator the built-in one, whose maker is everyone.
    /// # Errors
    /// The reason, when the assistant is refused or another person's.
    pub fn put_assistant(&mut self, who: &str, admin: bool, next: Assistant) -> Result<(), String> {
        next.checked()?;
        if let Some(kept) = self.assistants.iter_mut().find(|a| a.slug == next.slug) {
            let editable = kept.owner == who || (admin && kept.owner == TagName::Everyone.text());
            if !editable {
                return Err(format!("not {}'s assistant: {}", who, next.slug));
            }
            let minted = kept.minted;
            *kept = Assistant { minted, ..next };
            return Ok(());
        }
        let most = Limit::Assistants.count();
        if self.assistants.len() >= most {
            return Err(format!("a box carries at most {most} assistants"));
        }
        self.assistants.push(Assistant {
            owner: who.into(),
            ..next
        });
        Ok(())
    }

    /// Add or replace one skill. A person puts in their own; the seeded
    /// ones are read-only unless an administrator does it.
    /// # Errors
    /// The reason, when the skill is refused or not the caller's.
    pub fn put_skill(&mut self, who: &str, admin: bool, next: Skill) -> Result<(), String> {
        next.checked()?;
        match self.skills.iter_mut().find(|s| s.slug == next.slug) {
            Some(kept) if kept.builtin && !admin => Err(format!(
                "LosOS's {} skill is not yours to change",
                kept.slug
            )),
            Some(kept) if !kept.builtin && kept.owner != who => {
                Err(format!("not {}'s skill: {}", who, kept.slug))
            }
            Some(kept) => {
                *kept = next;
                Ok(())
            }
            None => {
                let most = Limit::Skills.count();
                if self.skills.len() >= most {
                    return Err(format!("a box carries at most {most} skills"));
                }
                self.skills.push(next);
                Ok(())
            }
        }
    }

    /// Drop a skill someone made; the built-in only an administrator does.
    /// # Errors
    /// The reason, when there is no such skill or it is not the caller's.
    pub fn drop_skill(&mut self, who: &str, admin: bool, slug: &str) -> Result<(), String> {
        let Some(kept) = self.skills.iter().find(|s| s.slug == slug) else {
            return Err(format!("no such skill: {slug}"));
        };
        if kept.builtin && !admin {
            return Err(format!("LosOS's {slug} skill is not yours to retire"));
        }
        if !kept.builtin && kept.owner != who {
            return Err(format!("not {who}'s skill: {slug}"));
        }
        self.skills.retain(|s| s.slug != slug);
        Ok(())
    }

    /// A person sets their own companion's clearance.
    pub fn put_clearance(&mut self, who: &str, level: Visibility) {
        self.clearances.insert(who.into(), level);
    }

    /// Keep one finished ask as a conversation, newest first, capped.
    pub fn archive(&mut self, id: String, job: &Job, answer: &str) {
        let kept = Conversation {
            id,
            person: job.person.clone(),
            assistant: job.assistant.clone(),
            room: job.room.clone(),
            question: job.question.clone(),
            answer: answer.to_string(),
            handoffs: job.handoffs,
        };
        self.conversations.insert(0, kept);
        self.conversations.truncate(Limit::Conversations.count());
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;

    #[test]
    fn a_person_grades_their_own_and_replaces_the_same_ref() {
        let mut state = State::seeded();
        let of_matus = Area {
            owner: "matus".into(),
            ..Garden::area("git", "x/y", Visibility::Private)
        };
        state.put_area("eva", false, of_matus.clone()).unwrap();
        assert_eq!(state.areas[0].owner, "eva");
        state.put_area("eva", true, of_matus).unwrap();
        assert_eq!((state.areas.len(), &*state.areas[0].owner), (1, "matus"));
    }

    #[test]
    fn only_its_maker_edits_an_assistant_and_minted_is_kept() {
        let mut state = State::seeded();
        state
            .put_assistant("eva", false, Garden::gardener())
            .unwrap();
        state.assistants[1].minted = true;
        let refused = state.put_assistant("jan", true, Garden::gardener());
        assert_eq!(refused, Err("not jan's assistant: gardener".into()));
        state
            .put_assistant("eva", false, Garden::gardener())
            .unwrap();
        assert!(state.assistants[1].minted);
        let builtin = state.assistants[0].clone();
        assert!(state.put_assistant("eva", false, builtin.clone()).is_err());
        assert!(state.put_assistant("eva", true, builtin).is_ok());
    }

    #[test]
    fn a_seeded_skill_is_an_administrators() {
        let mut state = State::seeded();
        let find = state.skills[0].clone();
        assert!(state.put_skill("eva", false, find.clone()).is_err());
        assert!(state.drop_skill("eva", false, "find").is_err());
        assert!(state.put_skill("eva", true, find).is_ok());
        assert!(state.drop_skill("eva", true, "find").is_ok());
        assert_eq!(
            state.drop_skill("eva", true, "find"),
            Err("no such skill: find".into())
        );
    }

    #[test]
    fn conversations_are_capped_newest_first() {
        let mut state = State::seeded();
        let ask = Garden::ask(1, "tag-losos-tag", "hi");
        for number in 0..=Limit::Conversations.count() {
            state.archive(number.to_string(), &ask, "hello");
        }
        assert_eq!(state.conversations.len(), Limit::Conversations.count());
        assert_eq!(state.conversations[0].id, "512");
    }
}
