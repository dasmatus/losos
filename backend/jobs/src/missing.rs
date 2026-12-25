//! A job whose service is not on the Swarm.

use crate::{Record, Seen};

/// The limit on waiting for a service.
enum Patience {
    /// How long a new job's service may take to appear.
    Appear,
}

impl Patience {
    fn seconds(&self) -> u64 {
        match self {
            Self::Appear => 60,
        }
    }
}

impl Record {
    /// What to make of its service not being there: nothing while the job is
    /// new and it may still appear, and that it is lost after that.
    #[must_use]
    pub fn missing(&self, now: u64) -> Option<Seen> {
        let appeared = self.created_at() + Patience::Appear.seconds();
        (now >= appeared).then(Seen::lost)
    }
}
