//! Who a people picker of Mail, Chat or LosOS Contacts offers: the caller's
//! contacts and the people on this box, best match first.

mod folded;
mod people;
mod roster;
mod suggest;

pub use folded::Folded;
pub use people::{Matches, Neighbour, Ranked, Suggestion, Want};
pub use roster::Roster;

#[cfg(test)]
mod tests;
