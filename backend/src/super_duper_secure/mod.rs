//! Super duper secure messaging: one simplex-chat `SimpleX` CLI per box,
//! one `SimpleX` user per LosOS person, beside LosOS Chat and never in it.
//! What is asked and answered is `losos_secure_chat_core`; this holds the
//! WebSocket, the users file and the lock that serialises every call.

#![forbid(unsafe_code)]

mod bridge;
#[cfg(test)]
mod tests;
mod users_file;
mod ws;

pub use bridge::Bridge;
pub use losos_secure_chat_core::{Chat, ChatRef, Contact, Error, Limit, Message, Transport};
pub use ws::{Wait, WsTransport};
