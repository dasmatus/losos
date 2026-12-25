//! LosOS Chat's rules: what lososd asks the homeserver and what the
//! answers mean ([`Service`]), which requests may reach it ([`Asked`],
//! [`Presented`], [`PageDevices`]) and single sign-on's tickets
//! ([`Tickets`]).

mod account;
mod agents;
mod asked;
mod assistants;
mod encoded;
mod error;
mod event_ref;
mod exchange;
mod homeserver;
mod joined;
mod named;
mod notice;
mod office;
mod owner;
mod page_devices;
mod repository;
mod session;
mod settings;
mod shared;
mod tickets;
mod token;
mod user_id;

#[cfg(test)]
mod scripted;

pub use account::Account;
pub use agents::{AgentMessage, AgentToolCall, ThinkingEdit};
pub use asked::{Asked, Refusal, Verdict};
pub use encoded::Encoded;
pub use error::ChatError;
pub use event_ref::EventRef;
pub use exchange::{Exchange, Nobody};
pub use homeserver::{Homeserver, LoginGate, Reply, Service, SignedIn};
pub use named::{Bot, Named};
pub use notice::Notice;
pub use owner::{Owner, Owners};
pub use page_devices::{DeviceList, PageDevices};
pub use repository::RepoRoom;
pub use session::Session;
pub use settings::Settings;
pub use shared::SharedRoom;
pub use tickets::{Ticket, Tickets};
pub use token::Presented;
pub use user_id::UserId;
