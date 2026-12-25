//! What the tests of LosOS Tag share: Eva's box with a gardener on it.

use alloc::string::String;
use alloc::vec::Vec;

use losos_visibility::Visibility;

use super::job::{Job, Origin, Stamp};
use super::{Area, Assistant, State};

pub(super) struct Garden;

impl Garden {
    pub(super) fn area(kind: &str, reference: &str, level: Visibility) -> Area {
        Area {
            kind: kind.into(),
            owner: "eva".into(),
            reference: reference.into(),
            level,
        }
    }

    pub(super) fn gardener() -> Assistant {
        Assistant {
            slug: "gardener".into(),
            display: "Gardener".into(),
            prompt: String::new(),
            clearance: State::default_clearance(),
            owner: "eva".into(),
            enabled: true,
            minted: false,
            mcps: Vec::new(),
            model: String::new(),
            color: String::new(),
            icon: String::new(),
        }
    }

    /// Eva's ask, with an id made of `seed`.
    pub(super) fn ask(seed: u8, assistant: &str, question: &str) -> Job {
        Job::queued(
            Self::stamp(seed),
            "eva",
            assistant,
            Origin::Mention,
            question,
        )
    }

    pub(super) fn stamp(seed: u8) -> Stamp {
        Stamp {
            id: Stamp::id_of([seed; 12]),
            created_ms: 1_000_000,
        }
    }
}
