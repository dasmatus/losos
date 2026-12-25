//! A call that rings, and a person who says no to it.

use super::super::admit::{CallId, UserId};
use super::super::rings::Sign;
use super::super::wire::ServerMsg;
use super::Sfu;

impl Sfu {
    /// Ring the people `call` invites, if it is still there.
    pub(super) fn ring(&mut self, call: &CallId, sign: Sign) {
        if self.calls.get(call).is_some() {
            self.rings.add(call, sign);
        }
    }

    /// `user` says no: their pages stop ringing, and the people in the call
    /// hear who it was.
    pub(super) fn decline(&mut self, call: &CallId, user: &UserId) {
        if !self.rings.decline(call, user) {
            return;
        }
        tracing::info!("{user} declined call {}", call.value());
        for client in self
            .clients
            .iter()
            .filter(|client| client.seat().call() == call)
        {
            let _ = client.out().send(ServerMsg::Declined {
                user: user.to_string(),
            });
        }
    }
}
