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
            next.owner().clone()
        } else {
            who.to_string()
        };
        let next = next.with_owner(owner);
        let same = |area: &&mut Area| {
            *area.kind() == *next.kind() && *area.reference() == *next.reference()
        };
        if let Some(kept) = self.areas_mut().iter_mut().find(same) {
            *kept = next;
            return Ok(());
        }
        let most = Limit::Areas.count();
        if self.areas().len() >= most {
            return Err(format!("a box grades at most {most} areas"));
        }
        self.areas_mut().push(next);
        Ok(())
    }

    /// Add or replace an assistant. Only its maker edits it, and an
    /// administrator the built-in one, whose maker is everyone.
    /// # Errors
    /// The reason, when the assistant is refused or another person's.
    pub fn put_assistant(&mut self, who: &str, admin: bool, next: Assistant) -> Result<(), String> {
        next.checked()?;
        if let Some(kept) = self
            .assistants_mut()
            .iter_mut()
            .find(|a| *a.slug() == *next.slug())
        {
            let editable =
                *kept.owner() == who || (admin && *kept.owner() == TagName::Everyone.text());
            if !editable {
                return Err(format!("not {}'s assistant: {}", who, next.slug()));
            }
            let minted = kept.minted();
            *kept = next.with_minted(minted);
            return Ok(());
        }
        let most = Limit::Assistants.count();
        if self.assistants().len() >= most {
            return Err(format!("a box carries at most {most} assistants"));
        }
        self.assistants_mut().push(next.with_owner(who.into()));
        Ok(())
    }

    /// Add or replace one skill. A person puts in their own; the seeded
    /// ones and everyone's are an administrator's to change.
    /// # Errors
    /// The reason, when the skill is refused or not the caller's.
    pub fn put_skill(&mut self, who: &str, admin: bool, next: Skill) -> Result<(), String> {
        next.checked()?;
        match self
            .skills_mut()
            .iter_mut()
            .find(|s| *s.slug() == *next.slug())
        {
            Some(kept) if !kept.is_kept_by(who, admin) => Err(kept.refusal(who, "change")),
            Some(kept) => {
                *kept = next;
                Ok(())
            }
            None => {
                let most = Limit::Skills.count();
                if self.skills().len() >= most {
                    return Err(format!("a box carries at most {most} skills"));
                }
                self.skills_mut().push(next);
                Ok(())
            }
        }
    }

    /// Drop a skill, as its keeper ([`Skill::is_kept_by`]).
    /// # Errors
    /// The reason, when there is no such skill or it is not the caller's.
    pub fn drop_skill(&mut self, who: &str, admin: bool, slug: &str) -> Result<(), String> {
        let Some(kept) = self.skills().iter().find(|s| *s.slug() == slug) else {
            return Err(format!("no such skill: {slug}"));
        };
        if !kept.is_kept_by(who, admin) {
            return Err(kept.refusal(who, "retire"));
        }
        self.skills_mut().retain(|s| *s.slug() != slug);
        Ok(())
    }

    /// A person sets their own companion's clearance.
    pub fn put_clearance(&mut self, who: &str, level: Visibility) {
        self.clearances_mut().insert(who.into(), level);
    }

    /// Keep one finished ask as a conversation, newest first, capped.
    pub fn archive(&mut self, id: String, job: &Job, answer: &str) {
        let kept = Conversation::build()
            .id(id)
            .person(job.person().clone())
            .assistant(job.assistant().clone())
            .room(job.room().clone())
            .question(job.question().clone())
            .answer(answer.to_string())
            .handoffs(job.handoffs())
            .done();
        self.conversations_mut().insert(0, kept);
        self.conversations_mut()
            .truncate(Limit::Conversations.count());
    }
}

#[cfg(test)]
mod tests;
