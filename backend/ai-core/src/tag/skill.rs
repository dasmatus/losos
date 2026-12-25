//! A skill: instructions an ask names. It is prose and carries no tools of
//! its own, and never raises an ask's clearance.

use alloc::format;
use alloc::string::String;

use serde::{Deserialize, Serialize};

use super::{Limit, Slug};

/// One skill, the box's own or a person's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skill {
    /// Lowercase letters, digits and `-`; unique per owner.
    pub slug: String,
    /// The name the ask's buttons show.
    pub display: String,
    /// What it says: plain instruction, no tools beyond the ask's own.
    pub prompt: String,
    /// Who wrote it; `everyone` comes on every box. Absent on the wire is
    /// the caller's own, or everyone's from the spare key.
    #[serde(default)]
    pub owner: String,
    /// A seeded LosOS skill: read-only for people, changed by
    /// administrators only.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub builtin: bool,
}

impl Skill {
    /// # Errors
    /// The reason, when it cannot be kept.
    pub fn checked(&self) -> Result<(), String> {
        Slug {
            name: &self.slug,
            what: "a skill's slug",
        }
        .check()?;
        if self.display.trim().is_empty()
            || self.display.chars().count() > Limit::DisplayChars.count()
        {
            return Err("a skill shows one name, at most 64 characters".into());
        }
        let most = Limit::SkillChars.count();
        if self.prompt.chars().count() > most {
            return Err(format!("a skill is at most {most} characters"));
        }
        if self.owner.is_empty() {
            return Err("a skill has a maker".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skills_never_raise_a_clearance() {
        let skill = Skill {
            slug: "mine".into(),
            display: "Mine".into(),
            prompt: "x".repeat(Limit::SkillChars.count() + 1),
            owner: "eva".into(),
            builtin: false,
        };
        assert!(skill.checked().is_err());
        let good = Skill {
            prompt: "short".into(),
            ..skill
        };
        assert!(good.checked().is_ok());
        let bad = Skill {
            slug: "mine!".into(),
            ..good
        };
        assert!(bad.checked().is_err());
    }
}
