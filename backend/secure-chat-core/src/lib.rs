//! Super duper secure messaging as data: what a person asks of simplex-chat,
//! checked, the commands it becomes and what the answers say. One `SimpleX`
//! user per LosOS person, and no message text, link or name is ever logged.
//! Nothing here does I/O: [`Transport`] and [`Users`] are the caller's.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod answer;
mod bridge;
mod chat_ops;
mod chat_ref;
mod check;
mod error;
mod forget;
mod groups;
mod parse;
mod shapes;
#[cfg(test)]
mod tests;
mod users;
mod wire;

pub use bridge::Bridge;
pub use chat_ref::ChatRef;
pub use check::{GroupName, Limit, Link, Outgoing, Page, Typed};
pub use error::Error;
pub use shapes::{Chat, Contact, Message};
pub use users::Users;
pub use wire::{Frame, Loopback, Transport};
