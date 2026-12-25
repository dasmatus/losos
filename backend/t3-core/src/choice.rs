//! Which box a new session goes to.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

/// What is known of a box when a session is about to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    id: String,
    load: Option<(u32, u64)>,
    sessions: u32,
    keys: BTreeSet<String>,
}

/// The weights of the choice.
#[repr(u64)]
enum Weight {
    /// What one open session counts, in hundredths of a core's load.
    Session = 25,
    /// The age in seconds from which a load says nothing any more.
    Stale = 90,
}

impl Candidate {
    /// A box nothing is known of yet but its id.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            load: None,
            sessions: 0,
            keys: BTreeSet::new(),
        }
    }

    /// With the load it last told: hundredths per core, `age` seconds ago.
    #[must_use]
    pub fn load(mut self, hundredths: u32, age: u64) -> Self {
        self.load = Some((hundredths, age));
        self
    }

    /// With one more open session, of `key`.
    #[must_use]
    pub fn session(mut self, key: impl Into<String>) -> Self {
        self.sessions += 1;
        self.keys.insert(key.into());
        self
    }

    /// The box's id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The load and its age in seconds, while they still say something.
    #[must_use]
    pub fn fresh(&self) -> Option<(u32, u64)> {
        self.load.filter(|(_, age)| *age <= Weight::Stale as u64)
    }

    fn holds(&self, key: &str) -> bool {
        !key.is_empty() && self.keys.contains(key)
    }

    /// The order of trying: the box of the same key, then a known load
    /// before an unknown one, then the least of load and sessions.
    fn rank(&self, key: &str) -> (bool, bool, u64) {
        let fresh = self.fresh().map(|(hundredths, _)| u64::from(hundredths));
        let sessions = u64::from(self.sessions) * Weight::Session as u64;
        (
            !self.holds(key),
            fresh.is_none(),
            fresh.unwrap_or(0) + sessions,
        )
    }
}

/// The boxes of one session, in the order to try them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice(Vec<String>);

impl Choice {
    /// Order `boxes` for a session of `key`. The empty key belongs to no
    /// other session. Boxes that are alike go by their id.
    #[must_use]
    pub fn of(key: &str, boxes: &[Candidate]) -> Self {
        let mut sorted: Vec<&Candidate> = boxes.iter().collect();
        sorted.sort_by_key(|candidate| (candidate.rank(key), &candidate.id));
        Self(sorted.into_iter().map(|one| one.id.clone()).collect())
    }

    /// The box to take when every one of them answers.
    #[must_use]
    pub fn first(&self) -> Option<&str> {
        self.0.first().map(String::as_str)
    }

    /// Every box, the best one first.
    pub fn each(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }
}
