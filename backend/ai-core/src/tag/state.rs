//! What LosOS Tag keeps in `tag.json`, and whether a reader may touch a
//! piece of the box's data.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use losos_visibility::Visibility;
use serde::{Deserialize, Serialize};

use super::job::Job;
use super::{Area, Assistant, Skill};

/// Areas, assistants, skills, each person's clearance, and the asks.
/// Visibility is one shared scale of three.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set(areas), edit, with(assistants, skills))]
pub struct State {
    #[serde(default)]
    areas: Vec<Area>,
    #[serde(default)]
    assistants: Vec<Assistant>,
    /// A person's clearance for their own companion's reads; a person with
    /// no entry reads at [`State::default_clearance`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    clearances: BTreeMap<String, Visibility>,
    #[serde(default)]
    skills: Vec<Skill>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    jobs: Vec<Job>,
    /// Finished asks, the newest first, so an administrator can read past
    /// conversations (a person, their own).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    conversations: Vec<Conversation>,
}

/// One finished ask, kept for the pages that may read conversations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Conversation {
    id: String,
    person: String,
    assistant: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    room: Option<String>,
    question: String,
    answer: String,
    #[serde(default)]
    handoffs: u8,
}

impl State {
    /// The clearance a reader has when nothing says otherwise: everything
    /// on the box, nothing held back.
    #[must_use]
    pub fn default_clearance() -> Visibility {
        Visibility::Internal
    }

    /// How restricted reading is, most open first. Git lists the three
    /// private first; reading order is the reverse.
    fn restrictiveness(visibility: Visibility) -> u8 {
        2 - visibility.rank()
    }

    /// Whether a reader at `clearance` may touch this data. Data no area
    /// grades is readable; graded data is when its visibility is not more
    /// private than the clearance.
    #[must_use]
    pub fn allowed(clearance: Visibility, area: Option<&Area>) -> bool {
        area.is_none_or(|area| {
            Self::restrictiveness(clearance) >= Self::restrictiveness(area.level())
        })
    }

    /// The tightest area that grades this piece of data: the exact `ref`
    /// beats its folder.
    #[must_use]
    pub fn area_of(&self, kind: &str, reference: &str) -> Option<&Area> {
        self.areas
            .iter()
            .filter(|area| *area.kind() == kind && area.covers(reference))
            .max_by_key(|area| area.reference().chars().count())
    }

    /// The clearance an ask's assistant reads at: its own setting, else the
    /// person's own, else [`State::default_clearance`].
    #[must_use]
    pub fn clearance_of(&self, assistant: Option<&Assistant>, person: &str) -> Visibility {
        assistant
            .map(Assistant::clearance)
            .or_else(|| self.clearances.get(person).copied())
            .unwrap_or_else(Self::default_clearance)
    }
}

#[cfg(test)]
mod tests;
