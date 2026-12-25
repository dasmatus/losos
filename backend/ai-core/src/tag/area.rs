//! An area: a piece of the box's data and the visibility it is graded at.
//! The more private the grade, the tighter the clearance a reader needs.

use alloc::format;
use alloc::string::String;

use losos_visibility::Visibility;
use serde::{Deserialize, Serialize};

use super::Limit;

/// One mapping of a piece of the box's data to a visibility.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(kind, owner, reference),
    copy(level),
    set(owner),
    with(owner, level),
    build
)]
pub struct Area {
    /// One of [`Area::kinds`].
    kind: String,
    /// Whose data this covers: a person's name, or `everyone` when an
    /// administrator grades shared ground. Absent on the wire grades the
    /// caller's own, or everyone's from the spare key.
    #[serde(default)]
    owner: String,
    /// What it grades, in the kind's `ref` shape.
    #[serde(rename = "ref")]
    reference: String,
    /// The visibility it carries.
    level: Visibility,
}

impl Area {
    /// The kinds, one `ref` shape each: `cloud` is a path from a person's
    /// LosOS Cloud root, `git` is `owner/repo`, `chat` is a room id, `mail`
    /// is a mailbox id, `logs` a journal unit.
    #[must_use]
    pub fn kinds() -> [&'static str; 5] {
        ["cloud", "git", "chat", "mail", "logs"]
    }

    /// # Errors
    /// The reason, when no such area can be graded.
    pub fn checked(&self) -> Result<(), String> {
        if !Self::kinds().contains(&self.kind.as_str()) {
            return Err(format!(
                "an area grades one of {}",
                Self::kinds().join(", ")
            ));
        }
        let reference = self.reference.chars().count();
        if reference == 0 || reference > Limit::RefChars.count() {
            return Err("an area carries one ref, at most 255 characters".into());
        }
        if self.reference.chars().any(char::is_control) {
            return Err("a ref has no control characters".into());
        }
        if self.owner.is_empty() {
            return Err("an area covers someone or everyone".into());
        }
        Ok(())
    }

    /// Whether this area covers `wanted`: that ref itself, or a path below
    /// it (`Documents/` grades `Documents/plan.md`).
    pub(super) fn covers(&self, wanted: &str) -> bool {
        let graded = self.reference.trim_end_matches('/');
        let wanted = wanted.trim_end_matches('/');
        graded.is_empty()
            || wanted
                .strip_prefix(graded)
                .is_some_and(|below| below.is_empty() || below.starts_with('/'))
    }
}

#[cfg(test)]
mod tests;
