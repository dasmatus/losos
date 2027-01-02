//! What `losos-volumes` decides: a volume's messages and versions, when a
//! write is on enough copies, who may take the volume over, where a new one
//! goes, and the disk the kernel is shown. The sockets, the timers, the
//! commands and the copies' files are `losos-volumes`'.
#![no_std]

extern crate alloc;

pub mod account;
pub mod block;
pub mod call;
pub mod catch_up;
mod choosing;
pub mod clock;
pub mod codec;
pub mod commit;
pub mod copying;
pub mod daemon;
pub mod ext4;
pub mod frame;
mod held;
mod home;
pub mod kept;
pub mod lease;
pub mod link;
mod making;
pub mod message;
pub mod naming;
pub mod nbd_hello;
pub mod nbd_request;
pub mod open;
pub mod options;
pub mod placing;
pub mod quorum;
pub mod record;
pub mod rejoin;
pub mod room;
pub mod scope;
pub mod shown;
pub mod state;
pub mod step;
pub mod survey;
pub mod tidy;
mod vouching;
pub mod walk;
