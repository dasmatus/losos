//! Which track goes to whom.
//!
//! A member owns the tracks they send. Everyone else in the call holds each
//! one weakly and gets a media line of their own for it, which closes once
//! the track is gone. `Line` is a line's name in an SDP, str0m's `Mid`.

mod heard;
mod sent;

pub use heard::{Heard, Lines};
pub use sent::{Sent, Track};

#[cfg(test)]
mod tests;
