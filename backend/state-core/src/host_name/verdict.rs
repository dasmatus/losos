//! Whether a clash means the box draws a new name.

use super::pace::Pace;
use super::{HostName, Sighting};
use crate::model::{RebuildState, State};

/// What to do about the box's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing: no clash, a chosen name, a rename already on its way, or a
    /// busy box.
    Keep,
    /// Another box holds this name, but it was drawn less than a day ago:
    /// the box keeps answering as before.
    TooSoon(HostName),
    /// Give this name up and draw another.
    Redraw(HostName),
}

impl Verdict {
    /// Redraw when the running name clashes, is one the box picked, and
    /// nobody chose it. `overrides` is the settings file as it stands.
    #[must_use]
    pub fn decide(sighting: &Sighting, state: &State, overrides: &str, now: u64) -> Self {
        let busy = state.erase().is_some()
            || state
                .rebuild()
                .as_ref()
                .is_some_and(|rebuild| rebuild.state() == RebuildState::Building);
        let current = HostName::read_from(overrides);
        // A rename written but not yet running (or a rebuild that failed)
        // waits: the running system still answers as the old name.
        if !sighting.clashes()
            || busy
            || state.host_name_chosen()
            || current.0 != *sighting.running()
            || !current.is_picked()
        {
            Self::Keep
        } else if Pace::Daily.holds(state.host_name_redrawn_at(), now) {
            Self::TooSoon(current)
        } else {
            Self::Redraw(current)
        }
    }
}
