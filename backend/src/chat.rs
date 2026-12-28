//! LosOS Chat: the box's Matrix homeserver (Synapse, `modules/chat.nix`)
//! and the parts of it lososd owns.
//!
//! Synapse keeps the rooms, the messages, the devices and their keys.
//! lososd decides who may use it, because nobody signs in to chat with a
//! Matrix password: there are none. lososd is registered with Synapse as
//! an application service whose namespace is every user on the box, and
//! that is the only way an account is made or a device signed in:
//!
//!   * `POST /api/chat/session` (behind LosOS Login, like every `/api/`
//!     route) makes the person's account the first time, `@<name>:<server>`,
//!     keeps their display name in step, and signs a device in for them with
//!     `m.login.application_service`. The page keeps the token; a page that
//!     has a device already names it, and gets the same device back, so its
//!     end-to-end keys stay valid.
//!   * nginx asks [`Chat::authorize`] about every request to the client and
//!     media APIs (`/internal/chat/authz`). It wants a live LosOS Login
//!     session (it asks LosOS Login with the request's own cookie), a person who
//!     is still on the box and not held to their own account, and, when the
//!     request carries a Matrix token, a token of that same person. So a person
//!     who signs out of LosOS Login, or is removed there, loses chat at their
//!     next request, and a token copied out of one browser opens nothing in another.
//!   * Removing a person ([`Chat::close`]) also signs every one of their
//!     devices out of Synapse, so nothing they held keeps working anywhere.
//!   * Other Matrix apps (Element and the rest) sign in through LosOS
//!     Login: lososd is Synapse's CAS server (`chat/sso.rs`).
//!     Their requests carry a Matrix token and no LosOS Login cookie, which
//!     passes when the device is not a LosOS Chat page's and its person is
//!     still on the box and not held.
//!
//! Chat belongs to the owner's account, `notshared`: Synapse runs as it and
//! keeps everything in its data folder. It needs no mesh, no edge and no
//! shared storage, so it is on wherever `losos.chat.enable` is.
//!
//! Everything goes over loopback as one HTTP/1.0 exchange, behind the two
//! traits [`Homeserver`] and [`LoginGate`], so the logic is tested without
//! either server. What is asked, what the answers mean and who may do what
//! is `losos_chat_core::chat`; here are the sockets, the files, the locks
//! and the clock.

use std::collections::HashMap;
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;
use std::time::Instant;

use serde_json::Value;

pub use losos_chat_core::chat::{
    AgentToolCall, Asked, Bot, ChatError, Encoded, EventRef, Homeserver, LoginGate, Notice,
    Presented, Reply, RepoRoom, Session, Settings, SharedRoom, ThinkingEdit, Verdict,
};
use losos_chat_core::chat::{Owner, Owners, PageDevices, Service, Tickets, UserId};

mod accounts;
mod agents;
mod authorize;
mod config;
mod flights;
mod inner;
mod loopback;
mod page_devices;
mod rooms;
mod sso;

#[cfg(test)]
mod tests;

pub use config::Config;
use flights::Flights;
pub use loopback::{LoginService, Loopback};

/// Chat as lososd runs it. `None` inside when the box runs no chat.
pub struct Chat {
    inner: Option<Inner>,
}

struct Inner {
    config: Config,
    homeserver: Box<dyn Homeserver>,
    gate: Box<dyn LoginGate>,
    /// Whose the tokens lately seen are.
    owners: Mutex<Owners>,
    /// Every device a LosOS Chat page holds ([`Chat::session`]); `None`
    /// until read from `config.page_devices`.
    page_devices: Mutex<Option<PageDevices>>,
    /// Single sign-on tickets not yet checked.
    tickets: Mutex<Tickets>,
    /// Sign-in names whose account is made, with the display name it has.
    accounts: Mutex<HashMap<String, String>>,
    /// LosOS Login's answers being fetched now.
    asking: Flights,
    /// The clock the tables above are read by starts here.
    started: Instant,
    /// Events sent since start, for their transaction IDs.
    sent: AtomicU64,
}

impl Chat {
    #[must_use]
    pub fn off() -> Chat {
        Chat { inner: None }
    }

    #[must_use]
    pub fn from_env() -> Chat {
        match Config::from_env() {
            Some(config) => {
                let homeserver = Box::new(Loopback::new(config.settings().homeserver().clone()));
                let gate = Box::new(LoginService::new(config.settings().login().clone()));
                Chat::new(config, homeserver, gate)
            }
            None => Chat::off(),
        }
    }

    #[must_use]
    pub fn new(config: Config, homeserver: Box<dyn Homeserver>, gate: Box<dyn LoginGate>) -> Chat {
        Chat {
            inner: Some(Inner {
                config,
                homeserver,
                gate,
                owners: Mutex::default(),
                page_devices: Mutex::new(None),
                tickets: Mutex::default(),
                accounts: Mutex::default(),
                asking: Flights::default(),
                started: Instant::now(),
                sent: AtomicU64::new(0),
            }),
        }
    }

    /// Whether the box runs chat now: `losos.chat.enable` is on
    /// (`modules/chat.nix` sets the environment only then).
    #[must_use]
    pub fn live(&self) -> bool {
        self.inner.is_some()
    }

    fn inner(&self) -> Result<&Inner, ChatError> {
        self.inner.as_ref().ok_or(ChatError::Off)
    }

    /// The part after the colon in every user ID here, when chat runs.
    #[must_use]
    pub fn server_name(&self) -> Option<&str> {
        self.inner.as_ref().map(Inner::server_name)
    }

    /// The Matrix user ID of a LosOS Login name on this box.
    pub(crate) fn user_id(&self, name: &str) -> Result<String, ChatError> {
        Ok(UserId::of(name, self.inner()?.server_name()))
    }

    /// `GET /api/chat`: whether the box runs chat and whether it answers.
    #[must_use]
    pub fn view(&self) -> Value {
        let Some(inner) = &self.inner else {
            return Settings::off();
        };
        let up = inner
            .homeserver
            .call("GET", "/_matrix/client/versions", "", None)
            .is_ok_and(|reply| reply.status() == 200);
        inner.config.settings().view(up)
    }
}
