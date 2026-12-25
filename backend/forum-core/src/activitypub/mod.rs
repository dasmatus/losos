//! The blogs on the fediverse: each blog is an `ActivityPub` actor found by
//! `WebFinger`, and a reply lands in the post's Forum topic. Requests are
//! signed as Mastodon reads them (draft-cavage, rsa-sha256).

mod actor;
mod addresses;
mod calls;
mod incoming;
mod keys;
mod remote;
mod sign;
mod vocabulary;
mod webfinger;

pub use actor::Actor;
pub use addresses::Addresses;
pub use calls::Call;
pub use incoming::{Incoming, Reply};
pub use keys::Keys;
pub use remote::Remote;
pub use sign::{SignatureHeader, Signatures};
pub use vocabulary::{Document, Vocabulary};
pub use webfinger::WebFinger;

#[cfg(test)]
mod tests;
