//! The checks on a commit, counted by how they ended.

use losos_states::State;
use serde::Serialize;

/// What the counted checks add up to, the one that matters most first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TallyState {
    Failure,
    Pending,
    /// Some were stopped and none failed. That is no failure.
    Cancelled,
    Success,
    Skipped,
}

/// How many of a commit's checks ended how.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get)]
pub struct CheckTally {
    total: i64,
    success: i64,
    failure: i64,
    pending: i64,
    cancelled: i64,
    skipped: i64,
}

impl CheckTally {
    /// Counts `many` more checks in `state`. A warning passed; a word this
    /// version does not know has not passed yet.
    pub fn add(&mut self, state: State, many: i64) {
        self.total += many;
        *match state {
            State::Success | State::Warning => &mut self.success,
            State::Failure | State::Error => &mut self.failure,
            State::Cancelled => &mut self.cancelled,
            State::Skipped => &mut self.skipped,
            _ => &mut self.pending,
        } += many;
    }

    /// `None` with nothing counted.
    #[must_use]
    pub fn state(&self) -> Option<TallyState> {
        [
            (self.failure, TallyState::Failure),
            (self.pending, TallyState::Pending),
            (self.cancelled, TallyState::Cancelled),
            (self.success, TallyState::Success),
            (self.skipped, TallyState::Skipped),
        ]
        .into_iter()
        .find_map(|(many, state)| (many > 0).then_some(state))
    }
}
