//! How a job ended, as its run reads it.

use losos_states::State;

use super::db::Job;

impl Job {
    /// Whether it failed in a way that counts against its run.
    pub(super) fn broke(&self) -> bool {
        !self.continue_on_error && matches!(self.state, State::Failure | State::Error)
    }
}
