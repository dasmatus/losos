//! An assistant people tag: its persona, its clearance, its looks and the
//! MCP servers it may call.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use losos_visibility::Visibility;
use serde::{Deserialize, Serialize};

use super::{Limit, Slug};

/// One assistant, a person's or the built-in one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assistant {
    /// Letters, digits and `-`; the Matrix user is `@tag-<slug>:<server>`.
    pub slug: String,
    /// The name people see and may tag.
    pub display: String,
    /// The persona, appended to the system prompt.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub prompt: String,
    /// The clearance this assistant may read up to.
    pub clearance: Visibility,
    /// Who made it: a person, or `everyone` for the built-in, whom only an
    /// administrator may change. Absent on the wire is the caller's own, or
    /// everyone's from the spare key.
    #[serde(default)]
    pub owner: String,
    /// A tag that reaches a disabled assistant is refused.
    #[serde(default = "Assistant::starts_enabled")]
    pub enabled: bool,
    /// Whether the assistant's Matrix user has ever been minted.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub minted: bool,
    /// The slugs of the MCP servers it may call; none unless it names them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcps: Vec<String>,
    /// Its own model on the box; empty is the box's default.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
    /// One of [`Assistant::colors`]; empty is purple. A `tag.json` from
    /// before there were colours loads with empty, and so with icons.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// One of [`Assistant::icons`]; empty is the star.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
}

impl Assistant {
    fn starts_enabled() -> bool {
        true
    }

    /// The accent colours an assistant may have, by the names the page maps
    /// to swatches.
    #[must_use]
    pub fn colors() -> [&'static str; 11] {
        [
            "black", "brown", "red", "orange", "amber", "green", "teal", "blue", "purple", "pink",
            "grey",
        ]
    }

    /// The icons an assistant may have.
    #[must_use]
    pub fn icons() -> [&'static str; 12] {
        [
            "star", "sparkles", "bot", "brain", "robot", "heart", "leaf", "sun", "moon", "bolt",
            "book", "shield",
        ]
    }

    /// # Errors
    /// The reason, when it cannot be kept.
    pub fn checked(&self) -> Result<(), String> {
        Slug {
            name: &self.slug,
            what: "an assistant's slug",
        }
        .check()?;
        if self.display.trim().is_empty()
            || self.display.chars().count() > Limit::DisplayChars.count()
        {
            return Err("an assistant shows one name, at most 64 characters".into());
        }
        let most = Limit::SkillChars.count();
        if self.prompt.chars().count() > most {
            return Err(format!("a persona is at most {most} characters"));
        }
        if self.owner.is_empty() {
            return Err("an assistant has a maker".into());
        }
        self.mcps_checked()?;
        let most = Limit::ModelChars.count();
        if self.model.chars().count() > most {
            return Err(format!("a model id is at most {most} characters"));
        }
        if self.model.chars().any(char::is_control) {
            return Err("a model id has no control characters".into());
        }
        if !self.color.is_empty() && !Self::colors().contains(&self.color.as_str()) {
            return Err(format!("no such colour: {}", self.color));
        }
        if !self.icon.is_empty() && !Self::icons().contains(&self.icon.as_str()) {
            return Err(format!("no such icon: {}", self.icon));
        }
        Ok(())
    }

    fn mcps_checked(&self) -> Result<(), String> {
        let most = Limit::Mcps.count();
        if self.mcps.len() > most {
            return Err(format!("an assistant names at most {most} MCPs"));
        }
        let mut seen = BTreeSet::new();
        for slug in &self.mcps {
            Slug {
                name: slug,
                what: "an MCP's slug",
            }
            .check()?;
            if !seen.insert(slug) {
                return Err(format!("an MCP is named once: {slug}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;

    #[test]
    fn an_old_level_is_no_clearance() {
        let old = r#"{"slug":"g","display":"G","clearance":"everyday","owner":"eva"}"#;
        assert!(serde_json::from_str::<Assistant>(old).is_err());
    }

    #[test]
    fn a_slug_is_letters_digits_and_dash() {
        assert!(Garden::gardener().checked().is_ok());
        for slug in ["Gardener!", "-a"] {
            let bad = Assistant {
                slug: slug.into(),
                ..Garden::gardener()
            };
            assert!(bad.checked().is_err(), "{slug}");
        }
    }

    #[test]
    fn a_bot_color_and_icon_are_from_the_fixed_sets() {
        let good = Assistant {
            color: "teal".into(),
            icon: "leaf".into(),
            ..Garden::gardener()
        };
        assert!(good.checked().is_ok());
        let bad = Assistant {
            color: "neon".into(),
            ..good.clone()
        };
        assert!(bad.checked().is_err());
        let bad = Assistant {
            icon: "not-an-icon".into(),
            ..good
        };
        assert!(bad.checked().is_err());
    }
}
