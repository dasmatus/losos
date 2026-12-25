//! LosOS Mail without the sockets and files: the calls lososd makes to
//! Stalwart in JMAP and what the answers mean, a person's drafts, the
//! server's settings ([`setup`]) and where an `OpenPGP` key is looked for
//! ([`keys`]). `backend/src/mail*` opens the sockets, reads the files and
//! holds the locks.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod address;
mod answers;
mod attachment;
mod between;
mod change;
mod deletion;
mod draft;
mod encoded;
mod fields;
mod folders;
mod id;
pub mod keys;
mod limit;
mod login;
mod message;
mod openpgp;
mod page;
mod pgp_body;
mod prepared;
mod raw_message;
mod refused;
mod registry;
mod send;
mod session;
mod session_send;
pub mod setup;
mod stamp;
mod submission;
mod summary;
mod wire;

pub use address::{Address, Neighbour};
pub use answers::Answers;
pub use attachment::{Attachment, Upload, Uploaded};
pub use between::Between;
pub use change::Change;
pub use deletion::Deletion;
pub use draft::Draft;
pub use encoded::Encoded;
pub use folders::{Folders, Mailbox};
pub use id::Id;
pub use limit::Limit;
pub use login::{Admin, Login};
pub use message::Message;
pub use openpgp::Openpgp;
pub use page::Page;
pub use pgp_body::PgpBody;
pub use prepared::Prepared;
pub use raw_message::Envelope;
pub use refused::Refused;
pub use registry::Registry;
pub use send::Written;
pub use session::Session;
pub use session_send::Outgoing;
pub use stamp::Stamp;
pub use submission::Submission;
pub use summary::Summary;
pub use wire::{Request, Response, Transport};

#[cfg(test)]
mod tests;
