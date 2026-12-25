//! Podcast mode: one member at a time streams the call out.

use super::Calls;
use crate::ids::{CallId, ParticipantId, UserId};
use crate::moment::Moment;
use crate::refusal::Refusal;

impl<Now: Moment> Calls<Now> {
    /// `pid`, who must be `user`, starts (`on`) or stops streaming call `id`.
    /// Stopping is never refused, and a stop from anyone else changes nothing.
    /// # Errors
    /// Why the call does not go live.
    pub fn stream(
        &mut self,
        id: &CallId,
        pid: ParticipantId,
        user: &UserId,
        on: bool,
    ) -> Result<(), Refusal> {
        if on {
            return self.go_live(id, pid, user);
        }
        self.end_live(id, pid);
        Ok(())
    }

    /// Mark `pid`, who must be `user` in call `id`, as streaming the call.
    /// # Errors
    /// Among others, when a second member asks before the first stops.
    pub fn go_live(
        &mut self,
        id: &CallId,
        pid: ParticipantId,
        user: &UserId,
    ) -> Result<(), Refusal> {
        let call = self.held.get_mut(id).ok_or(Refusal::NoSuchCall)?;
        call.only_person(pid, user)?;
        match *call.live() {
            Some(other) if other != pid => Err(Refusal::AlreadyLive),
            _ => {
                call.set_live(Some(pid));
                Ok(())
            }
        }
    }

    /// `pid` stopped streaming. Returns whether the call was live by it.
    pub fn end_live(&mut self, id: &CallId, pid: ParticipantId) -> bool {
        match self.held.get_mut(id) {
            Some(call) if *call.live() == Some(pid) => {
                call.set_live(None);
                true
            }
            _ => false,
        }
    }
}
