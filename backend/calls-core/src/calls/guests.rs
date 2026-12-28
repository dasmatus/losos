//! Guests of a call: the links they come in on, and when they must go.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use super::{Call, Calls, Limits};
use crate::ids::{CallId, ParticipantId, UserId};
use crate::member::{Guest, Member};
use crate::moment::Moment;
use crate::refusal::Refusal;

impl<Now: Moment> Calls<Now> {
    /// Open call `id` to one guest at a time on `invite`, at the asking of
    /// `pid`, who must be `user` in the call and no guest.
    /// # Errors
    /// Why no link was made.
    pub fn invite(
        &mut self,
        id: &CallId,
        pid: ParticipantId,
        user: &UserId,
        invite: String,
        now: Now,
    ) -> Result<(), Refusal> {
        let call = self.held.get_mut(id).ok_or(Refusal::NoSuchCall)?;
        call.only_person(pid, user)?;
        call.invites_mut().retain(|_, until| *until > now);
        if call.invites().len() >= Limits::invites() {
            return Err(Refusal::TooManyInvites);
        }
        call.invites_mut()
            .insert(invite, now + Limits::invite_lasts());
        Ok(())
    }

    /// Let a guest in as `pid` on `invite`, under `name`.
    /// # Errors
    /// Why the guest does not get in.
    pub fn admit_guest(
        &mut self,
        id: &CallId,
        pid: ParticipantId,
        invite: &str,
        name: &str,
        now: Now,
    ) -> Result<&Call<Now>, Refusal> {
        self.reap(now);
        let name = name.trim();
        if name.is_empty()
            || name.chars().count() > Limits::guest_name()
            || name.chars().any(char::is_control)
        {
            return Err(Refusal::BadName);
        }
        let call = self.held.get_mut(id).ok_or(Refusal::NoSuchCall)?;
        if call.invites().get(invite).is_none_or(|until| *until <= now) {
            return Err(Refusal::NotInvited);
        }
        // A link needs someone of the room in the call to let its guest in.
        if !call.has_people() {
            return Err(Refusal::NoSuchCall);
        }
        let mut guests = call
            .members()
            .values()
            .filter_map(|one| one.guest().as_ref());
        if guests.any(|guest| *guest.invite() == invite) {
            return Err(Refusal::InviteInUse);
        }
        if call.members().len() >= Limits::members() {
            return Err(Refusal::Full);
        }
        call.members_mut().insert(
            pid,
            Member::build()
                .user(UserId::guest(pid))
                .device("guest".into())
                .guest(Some(Guest::new(name.to_owned(), invite.to_owned())))
                .agent(false)
                .done(),
        );
        Ok(call)
    }

    /// The guests and agents left in call `id` once none of its own people
    /// are.
    #[must_use]
    pub fn stranded_guests(&self, id: &CallId) -> Vec<ParticipantId> {
        match self.held.get(id) {
            Some(call) if !call.has_people() => call.members().keys().copied().collect(),
            _ => Vec::new(),
        }
    }
}
