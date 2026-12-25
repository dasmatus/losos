//! The box in File Explorer as data: Samba's shares, name map, password
//! lines and account records. [`Learned`] keeps the NT hashes, [`Ready`] is
//! who may use one, and [`Samba`] and [`Records`] are what Samba reads.
//! Nothing here does I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod account;
mod closing;
mod learned;
mod nt;
mod ready;
mod samba;
mod userdb;

pub use account::{Account, Groups, Status};
pub use closing::Closing;
pub use learned::Learned;
pub use nt::NtHash;
pub use ready::Ready;
pub use samba::Samba;
pub use userdb::{Kept, Records};
