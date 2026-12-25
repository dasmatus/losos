//! What boxes say to each other, and the rules of a share between them: the
//! handshake, the requests, the frames of a document, addresses, and what a
//! box takes from another. The connections, keys and records are the
//! caller's.

mod address;
mod error;
mod frame;
mod handshake;
mod offer;
mod op;
mod packet;
mod refusal;
mod signed;
#[cfg(test)]
mod tests;
mod tree;
mod web;

pub use address::{Address, ShareId};
pub use error::MeshError;
pub use frame::{DocFrame, Early, Frame};
pub use handshake::{Handshake, Hello, Welcome};
pub use offer::{Offer, Sent};
pub use op::{FileReply, Op};
pub use packet::Packet;
pub use refusal::Refusal;
pub use signed::{Proof, Signed};
pub use tree::Tree;
pub use web::Caller;
