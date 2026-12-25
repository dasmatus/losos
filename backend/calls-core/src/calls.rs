//! Who may start a call on this box's SFU, and who may join one.
//!
//! The SFU loop owns one [`Calls`] and asks it before it builds a peer
//! connection. A person of this box starts a call from a chat room with the
//! room's members listed, and only a listed person gets in.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;

use crate::ids::{CallId, ParticipantId, UserId};
use crate::member::Member;
use crate::moment::Moment;
use crate::refusal::Refusal;

mod call;
mod guests;
mod limits;
mod live;

pub use call::Call;
pub use limits::Limits;

/// The calls one box holds. `Now` is the moment its clock gives.
pub struct Calls<Now> {
    server_name: String,
    is_room: fn(&str) -> bool,
    held: BTreeMap<CallId, Call<Now>>,
}

impl<Now: Moment> Calls<Now> {
    /// `server_name` is this box's homeserver: only its people start calls.
    /// `is_room` says whether a text is a Matrix room's id.
    #[must_use]
    pub fn new(server_name: &str, is_room: fn(&str) -> bool) -> Self {
        Calls {
            server_name: server_name.to_owned(),
            is_room,
            held: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn get(&self, id: &CallId) -> Option<&Call<Now>> {
        self.held.get(id)
    }

    /// Start a call, or hand back the one the room already has; the answer
    /// is the call and whether it is new. `invited` is the room's members
    /// as the homeserver named them, and the caller is added.
    /// # Errors
    /// Why there is no call.
    pub fn create(
        &mut self,
        id: CallId,
        creator: UserId,
        room: &str,
        mut invited: BTreeSet<UserId>,
        video: bool,
        now: Now,
    ) -> Result<(CallId, bool), Refusal> {
        if creator.server() != self.server_name {
            return Err(Refusal::NotLocal);
        }
        if !(self.is_room)(room) {
            return Err(Refusal::BadRoom);
        }
        if invited.len() > Limits::invited() {
            return Err(Refusal::TooManyInvited);
        }
        invited.insert(creator.clone());
        self.reap(now);
        // A room has one call at a time, its MatrixRTC slot, so two people
        // who start at once land in the same call. That call takes the fresh
        // list in place of its old one, so someone who left the room is no
        // longer let in. A call that emptied is over, even before it is
        // reaped.
        if let Some((going, call)) = self
            .held
            .iter_mut()
            .find(|(_, call)| *call.room() == room && call.emptied().is_none())
        {
            call.set_invited(invited);
            return Ok((going.clone(), false));
        }
        if self.held.len() >= Limits::calls() {
            return Err(Refusal::TooManyCalls);
        }
        self.held.insert(
            id.clone(),
            Call::build()
                .room(room.to_owned())
                .creator(creator)
                .invited(invited)
                .video(video)
                .created(now)
                .emptied(None)
                .members(BTreeMap::new())
                .live(None)
                .invites(BTreeMap::new())
                .done(),
        );
        Ok((id, true))
    }

    /// Let `user` in as participant `pid`.
    /// # Errors
    /// Why they do not get in.
    pub fn admit(
        &mut self,
        id: &CallId,
        pid: ParticipantId,
        user: UserId,
        device: &str,
        now: Now,
    ) -> Result<&Call<Now>, Refusal> {
        self.reap(now);
        if !Member::device_ok(device) {
            return Err(Refusal::BadDevice);
        }
        let call = self.held.get_mut(id).ok_or(Refusal::NoSuchCall)?;
        if !call.invited().contains(&user) {
            return Err(Refusal::NotInvited);
        }
        if call.members().len() >= Limits::members() {
            return Err(Refusal::Full);
        }
        call.set_emptied(None);
        call.members_mut().insert(
            pid,
            Member::build()
                .user(user)
                .device(device.to_owned())
                .guest(None)
                .agent(false)
                .done(),
        );
        Ok(call)
    }

    /// Mark `pid`, just admitted, as an agent of the person it speaks as.
    pub fn mark_agent(&mut self, id: &CallId, pid: ParticipantId) {
        let call = self.held.get_mut(id);
        if let Some(member) = call.and_then(|call| call.members_mut().get_mut(&pid)) {
            member.set_agent(true);
        }
    }

    /// Whether anyone of the room, not only guests, is in call `id`.
    #[must_use]
    pub fn has_people(&self, id: &CallId) -> bool {
        self.held.get(id).is_some_and(Call::has_people)
    }

    /// `pid` left. Returns the call it was in, if any.
    pub fn leave(&mut self, pid: ParticipantId, now: Now) -> Option<CallId> {
        let (id, call) = self
            .held
            .iter_mut()
            .find(|(_, call)| call.members().contains_key(&pid))?;
        call.members_mut().remove(&pid);
        if *call.live() == Some(pid) {
            call.set_live(None);
        }
        if call.members().is_empty() {
            call.set_emptied(Some(now));
        }
        Some(id.clone())
    }

    /// Drop calls nobody joined in time and calls that stayed empty.
    pub fn reap(&mut self, now: Now) {
        self.held.retain(|_, call| call.goes_on(now));
    }
}

#[cfg(test)]
mod tests;
