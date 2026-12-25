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
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub areas: Vec<Area>,
    #[serde(default)]
    pub assistants: Vec<Assistant>,
    /// A person's clearance for their own companion's reads; a person with
    /// no entry reads at [`State::default_clearance`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub clearances: BTreeMap<String, Visibility>,
    #[serde(default)]
    pub skills: Vec<Skill>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jobs: Vec<Job>,
    /// Finished asks, the newest first, so an administrator can read past
    /// conversations (a person, their own).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conversations: Vec<Conversation>,
}

/// One finished ask, kept for the pages that may read conversations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversation {
    pub id: String,
    pub person: String,
    pub assistant: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    pub question: String,
    pub answer: String,
    #[serde(default)]
    pub handoffs: u8,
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
            Self::restrictiveness(clearance) >= Self::restrictiveness(area.level)
        })
    }

    /// The tightest area that grades this piece of data: the exact `ref`
    /// beats its folder.
    #[must_use]
    pub fn area_of(&self, kind: &str, reference: &str) -> Option<&Area> {
        self.areas
            .iter()
            .filter(|area| area.kind == kind && area.covers(reference))
            .max_by_key(|area| area.reference.chars().count())
    }

    /// The clearance an ask's assistant reads at: its own setting, else the
    /// person's own, else [`State::default_clearance`].
    #[must_use]
    pub fn clearance_of(&self, assistant: Option<&Assistant>, person: &str) -> Visibility {
        assistant
            .map(|assistant| assistant.clearance)
            .or_else(|| self.clearances.get(person).copied())
            .unwrap_or_else(Self::default_clearance)
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;

    fn reads(state: &State, clearance: Visibility, kind: &str, reference: &str) -> bool {
        State::allowed(clearance, state.area_of(kind, reference))
    }

    #[test]
    fn ranks_order_the_conversation() {
        let mut state = State::seeded();
        state.areas = alloc::vec![Garden::area("git", "eva/wallet", Visibility::Private)];
        // An internal reader stays out of the private repo, a reader at
        // private clearance reads it, a public one reads no more than public.
        assert!(!reads(&state, Visibility::Internal, "git", "eva/wallet"));
        assert!(reads(&state, Visibility::Private, "git", "eva/wallet"));
        assert!(!reads(&state, Visibility::Public, "git", "eva/wallet"));
        // Anything no area grades is always open.
        assert!(reads(&state, Visibility::Public, "git", "eva/garden"));
        assert!(State::allowed(Visibility::Public, None));
        // Files under the graded folder grade with it.
        let folder = Garden::area("cloud", "Documents", Visibility::Internal);
        state.areas.push(folder);
        assert!(state.area_of("cloud", "Documents/plan.md").is_some());
        assert!(state.area_of("cloud", "Documents2/plan.md").is_none());
        assert!(reads(
            &state,
            Visibility::Internal,
            "cloud",
            "Documents/plan.md"
        ));
        assert!(!reads(
            &state,
            Visibility::Public,
            "cloud",
            "Documents/plan.md"
        ));
    }

    #[test]
    fn visibility_has_exactly_three_fixed_values_in_gits_order() {
        let ranks = Visibility::all().map(|one| (one.as_str(), one.rank()));
        assert_eq!(ranks, [("private", 0), ("internal", 1), ("public", 2)]);
        for one in Visibility::all() {
            assert_eq!(Visibility::parse(one.as_str()), Some(one));
        }
        // Unknown values, including old level names, are refused.
        for unknown in ["everyday", "secret", "mystery", "Private", ""] {
            assert_eq!(Visibility::parse(unknown), None);
        }
    }
}
