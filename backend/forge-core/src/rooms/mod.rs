//! Chat rooms of LosOS Repos repositories: who is who in a room, what an
//! event says there, and how an event arrives.

mod address;
mod head;
mod notice;

pub use address::RoomNames;
pub use head::{EventAnswer, EventHead, HeadStep};
pub use notice::{Notice, Wording};
