//! One ask on the queue.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use losos_states::State as Progress;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::prompts::MadeFrom;

/// Why an ask came in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// A person tagged the assistant in a room: a person waiting.
    Mention,
    /// The composer's suggestion or a button push: background work the
    /// gate may pause under pressure, never drops.
    Suggestion,
}

/// One ask, in the file while it lives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub origin: Origin,
    pub person: String,
    /// The assistant's Matrix localpart (`tag-losos-tag`, …).
    pub assistant: String,
    /// The room the answer posts into, when it came from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    pub question: String,
    /// `queued`, `running`, `paused`, `done`, `failed` or `stopped`.
    pub state: Progress,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub answer: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// How many assistant handoffs brought this job about: the reply of
    /// `@gardener` to an ask for `@losos` carries one.
    #[serde(default)]
    pub handoffs: u8,
    /// When the ask took its place, in unix ms; the handoff throttle
    /// counts a room's handoffs per minute against this.
    #[serde(default)]
    pub created_ms: u64,
    /// The material the ask's search gathered, JSON, ready for the turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<Value>,
    /// The rooms the asker had joined when they asked: the only rooms a
    /// search the turn makes may read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rooms: Vec<String>,
    /// What the question was made from, when it is another assistant's answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question_from: Option<MadeFrom>,
}

/// A new ask's id and time, which the caller draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamp {
    pub id: String,
    /// Unix ms.
    pub created_ms: u64,
}

impl Stamp {
    /// The id twelve random bytes make, in hex.
    #[must_use]
    pub fn id_of(bytes: [u8; 12]) -> String {
        bytes.iter().fold(String::new(), |mut id, byte| {
            let _ = write!(id, "{byte:02x}");
            id
        })
    }
}

impl Job {
    /// A new ask, waiting for its turn.
    #[must_use]
    pub fn queued(
        stamp: Stamp,
        person: &str,
        assistant: &str,
        origin: Origin,
        question: &str,
    ) -> Self {
        Job {
            id: stamp.id,
            origin,
            person: person.into(),
            assistant: assistant.into(),
            room: None,
            question: question.into(),
            state: Progress::Queued,
            answer: String::new(),
            error: None,
            handoffs: 0,
            created_ms: stamp.created_ms,
            material: None,
            rooms: Vec::new(),
            question_from: None,
        }
    }

    /// An id the file carries and the page may read back.
    #[must_use]
    pub fn valid_id(id: &str) -> bool {
        id.len() == 24 && id.bytes().all(|b| b.is_ascii_hexdigit())
    }

    /// Whether the ask ended and waits for its page to read it.
    pub(super) fn is_finished(&self) -> bool {
        self.state == Progress::Done || self.state == Progress::Failed
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;

    #[test]
    fn an_ask_id_is_checked() {
        let id = Stamp::id_of([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 255]);
        assert_eq!(id, "000102030405060708090aff");
        assert!(Job::valid_id(&id));
        assert!(!Job::valid_id("../../../etc"));
    }

    #[test]
    fn a_job_knows_where_it_came_from() {
        let mention = Garden::ask(1, "tag-losos-tag", "hi");
        assert_eq!(mention.origin, Origin::Mention);
        assert_eq!(mention.state, Progress::Queued);
        assert_eq!(mention.handoffs, 0);
    }
}
