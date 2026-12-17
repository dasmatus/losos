//! A socket's first message: the call it joins and who it joins as.

use super::super::admit::{CallId, Refusal, UserId};
use super::super::sfu::Who;
use super::super::wire::ClientMsg;

impl Who {
    /// A signed-in person may only `join`, a guest (no `user`) only
    /// `guest`; anything else is refused as not invited.
    pub(super) fn from_first(
        first: &str,
        user: Option<Result<UserId, Refusal>>,
    ) -> Result<(CallId, Who), Refusal> {
        match serde_json::from_str::<ClientMsg>(first) {
            Ok(ClientMsg::Join {
                call,
                device,
                agent,
            }) if user.is_some() => {
                let call = CallId::parse(&call)?;
                let user = user.unwrap_or(Err(Refusal::Unauthenticated))?;
                Ok((
                    call,
                    Who::Member {
                        user,
                        device,
                        agent,
                    },
                ))
            }
            Ok(ClientMsg::Guest { call, invite, name }) if user.is_none() => {
                Ok((CallId::parse(&call)?, Who::Guest { invite, name }))
            }
            _ => Err(Refusal::NotInvited),
        }
    }
}
