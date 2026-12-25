//! A skill: instructions an ask names. It is prose and carries no tools of
//! its own, and never raises an ask's clearance.

use alloc::format;
use alloc::string::String;

use serde::{Deserialize, Serialize};

use super::{Limit, Slug};

/// One skill, the box's own or a person's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit(display, prompt), build)]
pub struct Skill {
    /// Lowercase letters, digits and `-`; unique per owner.
    slug: String,
    /// The name the ask's buttons show.
    display: String,
    /// What it says: plain instruction, no tools beyond the ask's own.
    prompt: String,
    /// Who wrote it; `everyone` comes on every box. Absent on the wire is
    /// the caller's own, or everyone's from the spare key.
    #[serde(default)]
    owner: String,
    /// A seeded LosOS skill: read-only for people, changed by
    /// administrators only.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    builtin: bool,
}

impl Skill {
    /// # Errors
    /// The reason, when it cannot be kept.
    pub fn checked(&self) -> Result<(), String> {
        Slug::new(&self.slug, "a skill's slug").check()?;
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
mod tests;
