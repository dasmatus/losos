//! One call: its room, the people it invites and who is in it.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;

use super::Limits;
use crate::ids::{ParticipantId, UserId};
use crate::member::Member;
use crate::moment::Moment;
use crate::refusal::Refusal;

#[derive(Debug, losos_fields::Fields)]
#[fields(
    get(room, creator, invited, video, emptied, members, live, invites),
    set(invited, emptied, live),
    edit(members, invites),
    take(live),
    build
)]
pub struct Call<Now> {
    room: String,
    creator: UserId,
    invited: BTreeSet<UserId>,
    video: bool,
    created: Now,
    /// When the last member left, if the call is empty after someone joined.
    emptied: Option<Now>,
    members: BTreeMap<ParticipantId, Member>,
    /// The member streaming the call out in podcast mode, if one is.
    live: Option<ParticipantId>,
    /// Guest links into this call and when each stops working.
    invites: BTreeMap<String, Now>,
}

impl<Now: Moment> Call<Now> {
    /// Whether anyone of the room, not only guests, is in the call.
    #[must_use]
    pub fn has_people(&self) -> bool {
        self.members.values().any(Member::is_person)
    }

    /// Whether the call goes on: someone is in it, or it is still waiting
    /// for its first member or for the last one to come back.
    pub(super) fn goes_on(&self, now: Now) -> bool {
        !self.members.is_empty()
            || match self.emptied {
                Some(left) => now < left + Limits::empty_lasts(),
                None => now < self.created + Limits::unjoined_lasts(),
            }
    }

    /// Refuse anyone but `user`, a person of the room, speaking as `pid`.
    pub(super) fn only_person(&self, pid: ParticipantId, user: &UserId) -> Result<(), Refusal> {
        match self.members.get(&pid) {
            Some(member) if !member.is_person() => Err(Refusal::GuestsCannot),
            Some(member) if member.user() == user => Ok(()),
            _ => Err(Refusal::NotMember),
        }
    }
}
