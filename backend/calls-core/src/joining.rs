//! A socket's first message: the call it joins and who it joins as.

use alloc::string::String;
use core::fmt;
use core::time::Duration;

use crate::ids::{CallId, UserId};
use crate::refusal::Refusal;
use crate::wire::ClientMsg;

/// Who is joining: a person of the room, or a guest on a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    Member {
        user: UserId,
        device: String,
        agent: bool,
    },
    Guest {
        invite: String,
        name: String,
    },
}

impl Who {
    /// A socket that has not joined by now is closed.
    #[must_use]
    pub const fn within() -> Duration {
        Duration::from_secs(15)
    }

    /// Reads a socket's first message. A signed-in person may only `join`,
    /// a guest (no `user`) only `guest`.
    /// # Errors
    /// The first thing that is wrong; anything else than those two messages
    /// is refused as not invited.
    pub fn from_first(
        first: &str,
        user: Option<Result<UserId, Refusal>>,
    ) -> Result<(CallId, Self), Refusal> {
        match (serde_json::from_str(first), user) {
            (
                Ok(ClientMsg::Join {
                    call,
                    device,
                    agent,
                }),
                Some(user),
            ) => {
                let call = CallId::parse(&call)?;
                let user = user?;
                let who = Self::Member {
                    user,
                    device,
                    agent,
                };
                Ok((call, who))
            }
            (Ok(ClientMsg::Guest { call, invite, name }), None) => {
                Ok((CallId::parse(&call)?, Self::Guest { invite, name }))
            }
            _ => Err(Refusal::NotInvited),
        }
    }
}

/// As the log names them, never with a guest's invite.
impl fmt::Display for Who {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Member { user, .. } => write!(out, "{user}"),
            Self::Guest { name, .. } => write!(out, "guest {name:?}"),
        }
    }
}

#[cfg(test)]
mod tests;
