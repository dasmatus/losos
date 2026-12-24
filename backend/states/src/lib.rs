//! Every state LosOS writes down, as one enum of one byte. The words are
//! the ones in the JSON and the databases. Which of them make sense is up
//! to each app, which asks with [`State::among`] where a word comes in.
#![no_std]

#[cfg(test)]
extern crate std;

mod json;
#[cfg(test)]
mod tests;
mod words;

pub use words::State;

impl State {
    /// `word` as a state, if it is one of `allowed`. For what a person or
    /// another box sends, where a wrong word is refused.
    #[must_use]
    pub fn among(word: &str, allowed: &[Self]) -> Option<Self> {
        let state = Self::read(word);
        allowed.contains(&state).then_some(state)
    }

    /// Whether a job, a check or a Swarm task ended and nothing more will
    /// happen to it. One Swarm calls `orphaned` is on a box out of reach and
    /// may still run.
    #[must_use]
    pub fn is_over(self) -> bool {
        matches!(
            self,
            Self::Cancelled
                | Self::Complete
                | Self::Done
                | Self::Error
                | Self::Failed
                | Self::Failure
                | Self::Rejected
                | Self::Remove
                | Self::Shutdown
                | Self::Skipped
                | Self::Stopped
                | Self::Success
        )
    }
}
