//! Who may start a call on this box's SFU, and who may join one.
//!
//! Pure bookkeeping, no sockets: the SFU loop owns one [`Calls`] and asks it
//! before it builds a peer connection. A call is started by a person of this
//! box (their Matrix id is on this box's homeserver), from a chat room, with
//! the room's members listed; only a listed person gets in. The SFU never
//! learns more than that: the media keys travel between the browsers over
//! Olm, never through here.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::time::{Duration, Instant};

/// Calls one box hosts at once. A mini PC forwards a few calls well; the cap
/// keeps a runaway client from opening thousands.
pub const MAX_CALLS: usize = 32;
/// People in one call. Every sender's frames go to every other member, so
/// the upstream of the box grows with the square of this.
pub const MAX_MEMBERS: usize = 8;
/// People a call may list as invited: a room's members.
pub const MAX_INVITED: usize = 100;
/// Guest links one call may have out at once.
pub const MAX_INVITES: usize = 16;
/// A guest link opens its call for this long after it was made.
pub const INVITE_TTL: Duration = Duration::from_hours(12);
/// A guest's name, as the others see it.
pub const MAX_GUEST_NAME: usize = 40;
/// A call nobody joined is dropped after this.
pub const UNJOINED_TTL: Duration = Duration::from_secs(120);
/// A call everyone left is dropped after this, so a reload rejoins it.
pub const EMPTY_TTL: Duration = Duration::from_secs(30);

/// A Matrix user id, `@localpart:server`, checked for shape only.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UserId(String);

impl UserId {
    pub(crate) fn parse(s: &str) -> Result<Self, Refusal> {
        let rest = s.strip_prefix('@').ok_or(Refusal::BadUser)?;
        let (local, server) = rest.split_once(':').ok_or(Refusal::BadUser)?;
        let local_ok = !local.is_empty()
            && local
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._=-/+".contains(&b));
        let server_ok = !server.is_empty()
            && server
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b));
        if !local_ok || !server_ok || s.len() > 255 {
            return Err(Refusal::BadUser);
        }
        Ok(UserId(s.to_owned()))
    }

    pub(crate) fn server(&self) -> &str {
        self.0.split_once(':').map_or_default(|(_, s)| s)
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// 128 random bits as hex. Knowing it is not enough to join: the person
/// must also be listed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub String);

impl CallId {
    pub(crate) fn parse(s: &str) -> Result<Self, Refusal> {
        if s.len() == 32
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            Ok(CallId(s.to_owned()))
        } else {
            Err(Refusal::NoSuchCall)
        }
    }
}

/// One connection to the SFU, numbered by the loop.
pub type ParticipantId = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// A person of the room; for a guest, a made-up id under
    /// `guest.invalid` that no homeserver hands out.
    pub user: UserId,
    /// The Matrix device the browser says it is. Unchecked: it only tells
    /// the other members which device to send their media key to, and a
    /// wrong one just gets no key.
    pub device: String,
    /// A guest who came in through a link, with the name they gave.
    pub guest: Option<Guest>,
    /// An agent a person added to the call: it speaks as that person's
    /// user and device, and is not a person of the room itself.
    pub agent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest {
    pub name: String,
    /// The invite they came in on: one guest at a time per link.
    pub invite: String,
}

impl Member {
    /// Someone of the room: not a guest, not an agent. A call lasts as long
    /// as one of them is in it.
    pub(crate) fn is_person(&self) -> bool {
        self.guest.is_none() && !self.agent
    }
}

#[derive(Debug)]
pub struct Call {
    pub room: String,
    pub creator: UserId,
    pub invited: BTreeSet<UserId>,
    pub video: bool,
    created: Instant,
    /// When the last member left, if the call is empty after someone joined.
    emptied: Option<Instant>,
    pub members: BTreeMap<ParticipantId, Member>,
    /// The member streaming the call out in podcast mode, if one is.
    pub live: Option<ParticipantId>,
    /// Guest links into this call and when each stops working.
    invites: BTreeMap<String, Instant>,
}

/// Why the SFU said no. The code goes to the browser as is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    BadUser,
    BadRoom,
    BadDevice,
    /// The person starting the call is not on this box's homeserver.
    NotLocal,
    TooManyCalls,
    TooManyInvited,
    NoSuchCall,
    NotInvited,
    Full,
    /// nginx named nobody LosOS Login signed in.
    Unauthenticated,
    /// The participant asking is not this person in this call.
    NotMember,
    /// Someone else in the call is already streaming it.
    AlreadyLive,
    TooManyInvites,
    /// A guest is already in the call on this link.
    InviteInUse,
    BadName,
    /// Guests come in on a link and do nothing else.
    GuestsCannot,
    /// The box has no official edge to make a guest link with.
    NoEdge,
    /// The homeserver says the person is not in the call's room.
    NotInRoom,
    /// The homeserver did not answer who is in the room.
    HomeserverDown,
}

impl Refusal {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Refusal::BadUser => "badUser",
            Refusal::BadRoom => "badRoom",
            Refusal::BadDevice => "badDevice",
            Refusal::NotLocal => "notLocal",
            Refusal::TooManyCalls => "tooManyCalls",
            Refusal::TooManyInvited => "tooManyInvited",
            Refusal::NoSuchCall => "noSuchCall",
            Refusal::NotInvited => "notInvited",
            Refusal::Full => "full",
            Refusal::Unauthenticated => "unauthenticated",
            Refusal::NotMember => "notMember",
            Refusal::AlreadyLive => "alreadyLive",
            Refusal::TooManyInvites => "tooManyInvites",
            Refusal::InviteInUse => "inviteInUse",
            Refusal::BadName => "badName",
            Refusal::GuestsCannot => "guestsCannot",
            Refusal::NoEdge => "noEdge",
            Refusal::NotInRoom => "notInRoom",
            Refusal::HomeserverDown => "homeserverDown",
        }
    }

    /// The HTTP status a refusal answers with.
    pub(crate) fn status(self) -> u16 {
        match self {
            Refusal::Unauthenticated => 401,
            Refusal::NotLocal
            | Refusal::NotInvited
            | Refusal::NotMember
            | Refusal::NotInRoom
            | Refusal::GuestsCannot => 403,
            Refusal::HomeserverDown => 503,
            Refusal::NoSuchCall => 404,
            Refusal::Full
            | Refusal::TooManyCalls
            | Refusal::AlreadyLive
            | Refusal::TooManyInvites
            | Refusal::InviteInUse
            | Refusal::NoEdge => 409,
            _ => 400,
        }
    }
}

/// A Matrix room id, `!opaque:server`.
fn room_ok(room: &str) -> bool {
    room.len() <= 255
        && room.starts_with('!')
        && room.contains(':')
        && room.bytes().all(|b| b.is_ascii_graphic())
}

/// A Matrix device id: what the homeserver hands out is short and printable.
fn device_ok(device: &str) -> bool {
    !device.is_empty()
        && device.len() <= 64
        && device
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
}

pub struct Calls {
    server_name: String,
    calls: HashMap<CallId, Call>,
}

impl Calls {
    /// `server_name` is this box's homeserver: only its people start calls.
    pub(crate) fn new(server_name: &str) -> Self {
        Calls {
            server_name: server_name.to_owned(),
            calls: HashMap::new(),
        }
    }

    pub(crate) fn get(&self, id: &CallId) -> Option<&Call> {
        self.calls.get(id)
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.calls.len()
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.calls.is_empty()
    }

    /// Start a call, or hand back the one the room already has: a room has
    /// one call at a time, its `MatrixRTC` slot, so two people who start at
    /// once land in the same call. `invited` is the room's members as the
    /// homeserver named them to the SFU ([`super::rooms`]); the caller is
    /// added, and a call already going takes the fresh list in place of
    /// its old one, so someone who left the room is no longer let in. The
    /// answer is the call and whether it is new.
    pub(crate) fn create(
        &mut self,
        id: CallId,
        creator: UserId,
        room: &str,
        mut invited: BTreeSet<UserId>,
        video: bool,
        now: Instant,
    ) -> Result<(CallId, bool), Refusal> {
        if creator.server() != self.server_name {
            return Err(Refusal::NotLocal);
        }
        if !room_ok(room) {
            return Err(Refusal::BadRoom);
        }
        if invited.len() > MAX_INVITED {
            return Err(Refusal::TooManyInvited);
        }
        invited.insert(creator.clone());
        let set = invited;
        self.reap(now);
        // A call that emptied is over, even before it is reaped.
        if let Some((going, call)) = self
            .calls
            .iter_mut()
            .find(|(_, c)| c.room == room && c.emptied.is_none())
        {
            call.invited = set;
            return Ok((going.clone(), false));
        }
        if self.calls.len() >= MAX_CALLS {
            return Err(Refusal::TooManyCalls);
        }
        self.calls.insert(
            id.clone(),
            Call {
                room: room.to_owned(),
                creator,
                invited: set,
                video,
                created: now,
                emptied: None,
                members: BTreeMap::new(),
                live: None,
                invites: BTreeMap::new(),
            },
        );
        Ok((id, true))
    }

    /// Let `user` in as participant `pid`, or say why not.
    pub(crate) fn admit(
        &mut self,
        id: &CallId,
        pid: ParticipantId,
        user: UserId,
        device: &str,
        now: Instant,
    ) -> Result<&Call, Refusal> {
        self.reap(now);
        if !device_ok(device) {
            return Err(Refusal::BadDevice);
        }
        let call = self.calls.get_mut(id).ok_or(Refusal::NoSuchCall)?;
        if !call.invited.contains(&user) {
            return Err(Refusal::NotInvited);
        }
        if call.members.len() >= MAX_MEMBERS {
            return Err(Refusal::Full);
        }
        call.emptied = None;
        call.members.insert(
            pid,
            Member {
                user,
                device: device.to_owned(),
                guest: None,
                agent: false,
            },
        );
        Ok(call)
    }

    /// Open call `id` to one guest at a time on `invite`, at the asking of
    /// `pid`, who must be `user` in the call and no guest.
    pub(crate) fn invite(
        &mut self,
        id: &CallId,
        pid: ParticipantId,
        user: &UserId,
        invite: String,
        now: Instant,
    ) -> Result<(), Refusal> {
        let call = self.calls.get_mut(id).ok_or(Refusal::NoSuchCall)?;
        match call.members.get(&pid) {
            Some(m) if !m.is_person() => return Err(Refusal::GuestsCannot),
            Some(m) if &m.user == user => {}
            _ => return Err(Refusal::NotMember),
        }
        call.invites.retain(|_, until| *until > now);
        if call.invites.len() >= MAX_INVITES {
            return Err(Refusal::TooManyInvites);
        }
        call.invites.insert(invite, now + INVITE_TTL);
        Ok(())
    }

    /// Let a guest in as `pid` on `invite`, under `name`, or say why not.
    pub(crate) fn admit_guest(
        &mut self,
        id: &CallId,
        pid: ParticipantId,
        invite: &str,
        name: &str,
        now: Instant,
    ) -> Result<&Call, Refusal> {
        self.reap(now);
        let name = name.trim();
        if name.is_empty()
            || name.chars().count() > MAX_GUEST_NAME
            || name.chars().any(char::is_control)
        {
            return Err(Refusal::BadName);
        }
        let call = self.calls.get_mut(id).ok_or(Refusal::NoSuchCall)?;
        if call.invites.get(invite).is_none_or(|until| *until <= now) {
            return Err(Refusal::NotInvited);
        }
        // A link needs someone of the room in the call to let its guest in.
        if !call.members.values().any(Member::is_person) {
            return Err(Refusal::NoSuchCall);
        }
        if call
            .members
            .values()
            .any(|m| m.guest.as_ref().is_some_and(|g| g.invite == invite))
        {
            return Err(Refusal::InviteInUse);
        }
        if call.members.len() >= MAX_MEMBERS {
            return Err(Refusal::Full);
        }
        call.members.insert(
            pid,
            Member {
                user: UserId(format!("@guest-{pid}:guest.invalid")),
                device: "guest".into(),
                guest: Some(Guest {
                    name: name.to_owned(),
                    invite: invite.to_owned(),
                }),
                agent: false,
            },
        );
        Ok(call)
    }

    /// Mark `pid`, just admitted, as an agent of the person it speaks as.
    pub fn mark_agent(&mut self, id: &CallId, pid: ParticipantId) {
        if let Some(m) = self.calls.get_mut(id).and_then(|c| c.members.get_mut(&pid)) {
            m.agent = true;
        }
    }

    /// The guests and agents left in call `id` once none of its own people
    /// are.
    pub fn stranded_guests(&self, id: &CallId) -> Vec<ParticipantId> {
        match self.calls.get(id) {
            Some(c) if !c.members.is_empty() && !c.members.values().any(Member::is_person) => {
                c.members.keys().copied().collect()
            }
            _ => Vec::new(),
        }
    }

    /// Whether anyone of the room, not only guests, is in call `id`.
    pub(crate) fn has_people(&self, id: &CallId) -> bool {
        self.calls
            .get(id)
            .is_some_and(|c| c.members.values().any(Member::is_person))
    }

    /// `pid` left. Returns the call it was in, if any.
    pub fn leave(&mut self, pid: ParticipantId, now: Instant) -> Option<CallId> {
        let (id, call) = self
            .calls
            .iter_mut()
            .find(|(_, c)| c.members.contains_key(&pid))?;
        call.members.remove(&pid);
        if call.live == Some(pid) {
            call.live = None;
        }
        if call.members.is_empty() {
            call.emptied = Some(now);
        }
        Some(id.clone())
    }

    /// Mark `pid`, who must be `user` in call `id`, as streaming the call.
    /// One stream per call: a second member is refused until the first
    /// stops.
    pub(crate) fn go_live(
        &mut self,
        id: &CallId,
        pid: ParticipantId,
        user: &UserId,
    ) -> Result<(), Refusal> {
        let call = self.calls.get_mut(id).ok_or(Refusal::NoSuchCall)?;
        match call.members.get(&pid) {
            Some(m) if !m.is_person() => return Err(Refusal::GuestsCannot),
            Some(m) if &m.user == user => {}
            _ => return Err(Refusal::NotMember),
        }
        match call.live {
            Some(other) if other != pid => Err(Refusal::AlreadyLive),
            _ => {
                call.live = Some(pid);
                Ok(())
            }
        }
    }

    /// `pid` stopped streaming. Returns whether the call was live by it.
    pub fn end_live(&mut self, id: &CallId, pid: ParticipantId) -> bool {
        match self.calls.get_mut(id) {
            Some(call) if call.live == Some(pid) => {
                call.live = None;
                true
            }
            _ => false,
        }
    }

    /// The call `pid` is in.
    #[cfg(test)]
    pub(crate) fn call_of(&self, pid: ParticipantId) -> Option<(&CallId, &Call)> {
        self.calls
            .iter()
            .find(|(_, c)| c.members.contains_key(&pid))
    }

    /// Drop calls nobody joined in time and calls that stayed empty.
    pub fn reap(&mut self, now: Instant) {
        self.calls.retain(|_, c| {
            if !c.members.is_empty() {
                return true;
            }
            match c.emptied {
                Some(t) => now.duration_since(t) < EMPTY_TTL,
                None => now.duration_since(c.created) < UNJOINED_TTL,
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uid(s: &str) -> UserId {
        UserId::parse(s).unwrap()
    }

    fn cid(n: u8) -> CallId {
        CallId(format!("{n:032x}"))
    }

    const ROOM: &str = "!abc:mattbox.home.arpa";

    fn room(n: u8) -> String {
        format!("!room{n}:b")
    }

    #[test]
    fn user_ids_are_checked_for_shape() {
        assert!(UserId::parse("@matus:mattbox.home.arpa").is_ok());
        assert!(UserId::parse("@eva:[::1]:8448").is_ok());
        for bad in [
            "matus:box",
            "@:box",
            "@matus",
            "@Matus:box",
            "@ma tus:box",
            "@m:",
        ] {
            assert_eq!(UserId::parse(bad), Err(Refusal::BadUser), "{bad}");
        }
        assert_eq!(
            uid("@eva:kitchenbox.home.arpa").server(),
            "kitchenbox.home.arpa"
        );
    }

    /// The room's members, as the homeserver would name them.
    fn invite(users: &[&str]) -> BTreeSet<UserId> {
        users.iter().map(|u| uid(u)).collect()
    }

    #[test]
    fn call_ids_are_32_lowercase_hex() {
        assert!(CallId::parse(&"a".repeat(32)).is_ok());
        assert!(CallId::parse(&"A".repeat(32)).is_err());
        assert!(CallId::parse("../../etc").is_err());
        assert!(CallId::parse(&"a".repeat(31)).is_err());
    }

    #[test]
    fn only_this_boxs_people_start_calls() {
        let mut calls = Calls::new("mattbox.home.arpa");
        let now = Instant::now();
        assert_eq!(
            calls.create(
                cid(1),
                uid("@eve:elsewhere.example"),
                ROOM,
                BTreeSet::new(),
                true,
                now
            ),
            Err(Refusal::NotLocal)
        );
        assert!(calls.is_empty());
        calls
            .create(
                cid(1),
                uid("@matus:mattbox.home.arpa"),
                ROOM,
                BTreeSet::new(),
                true,
                now,
            )
            .unwrap();
        assert_eq!(calls.len(), 1);
    }

    #[test]
    fn rooms_and_invites_are_checked() {
        let mut calls = Calls::new("b");
        let now = Instant::now();
        let me = uid("@m:b");
        assert_eq!(
            calls.create(cid(1), me.clone(), "#alias:b", BTreeSet::new(), true, now),
            Err(Refusal::BadRoom)
        );
        let many = (0..=MAX_INVITED)
            .map(|i| uid(&format!("@u{i}:b")))
            .collect();
        assert_eq!(
            calls.create(cid(1), me, ROOM, many, true, now),
            Err(Refusal::TooManyInvited)
        );
    }

    #[test]
    fn someone_who_left_the_room_is_not_let_in_again() {
        let mut calls = Calls::new("b");
        let now = Instant::now();
        calls
            .create(
                cid(1),
                uid("@m:b"),
                ROOM,
                invite(&["@eva:b", "@jan:b"]),
                true,
                now,
            )
            .unwrap();
        // Jan leaves the room; Eva asks for the call, with the room's
        // members as the homeserver names them now.
        let again = calls.create(
            cid(2),
            uid("@eva:b"),
            ROOM,
            invite(&["@m:b", "@eva:b"]),
            true,
            now,
        );
        assert_eq!(again, Ok((cid(1), false)));
        assert!(calls.admit(&cid(1), 1, uid("@m:b"), "D", now).is_ok());
        assert_eq!(
            calls.admit(&cid(1), 2, uid("@jan:b"), "D", now).err(),
            Some(Refusal::NotInvited)
        );
    }

    #[test]
    fn a_room_holds_one_call_at_a_time() {
        let mut calls = Calls::new("b");
        let now = Instant::now();
        assert_eq!(
            calls.create(cid(1), uid("@m:b"), ROOM, BTreeSet::new(), true, now),
            Ok((cid(1), true))
        );
        // Eva starts one too, before anyone is in: she gets Matus's call,
        // and is let into it.
        assert_eq!(
            calls.create(cid(2), uid("@eva:b"), ROOM, BTreeSet::new(), true, now),
            Ok((cid(1), false))
        );
        assert!(calls.get(&cid(2)).is_none());
        assert!(calls.admit(&cid(1), 1, uid("@eva:b"), "D", now).is_ok());
        assert_eq!(
            calls.create(cid(3), uid("@m:b"), &room(3), BTreeSet::new(), true, now),
            Ok((cid(3), true))
        );
        // Once it has emptied the call is over, and the room gets a new one.
        calls.leave(1, now);
        assert_eq!(
            calls.create(cid(4), uid("@m:b"), ROOM, BTreeSet::new(), true, now),
            Ok((cid(4), true))
        );
    }

    #[test]
    fn only_invited_people_get_in() {
        let mut calls = Calls::new("b");
        let now = Instant::now();
        calls
            .create(cid(1), uid("@m:b"), ROOM, invite(&["@eva:b"]), true, now)
            .unwrap();
        // The creator is invited without listing themself.
        assert!(calls.admit(&cid(1), 1, uid("@m:b"), "DEV1", now).is_ok());
        assert!(calls.admit(&cid(1), 2, uid("@eva:b"), "DEV2", now).is_ok());
        assert_eq!(
            calls
                .admit(&cid(1), 3, uid("@mallory:b"), "DEV3", now)
                .err(),
            Some(Refusal::NotInvited)
        );
        assert_eq!(
            calls.admit(&cid(2), 3, uid("@eva:b"), "DEV3", now).err(),
            Some(Refusal::NoSuchCall)
        );
        assert_eq!(
            calls
                .admit(&cid(1), 3, uid("@eva:b"), "bad device!", now)
                .err(),
            Some(Refusal::BadDevice)
        );
        assert_eq!(calls.get(&cid(1)).unwrap().members.len(), 2);
    }

    #[test]
    fn a_call_holds_at_most_max_members() {
        let mut calls = Calls::new("b");
        let now = Instant::now();
        calls
            .create(cid(1), uid("@m:b"), ROOM, BTreeSet::new(), true, now)
            .unwrap();
        for pid in 0..MAX_MEMBERS as u64 {
            calls.admit(&cid(1), pid, uid("@m:b"), "D", now).unwrap();
        }
        assert_eq!(
            calls.admit(&cid(1), 99, uid("@m:b"), "D", now).err(),
            Some(Refusal::Full)
        );
    }

    #[test]
    fn the_box_hosts_at_most_max_calls() {
        let mut calls = Calls::new("b");
        let now = Instant::now();
        for n in 0..u8::try_from(MAX_CALLS).unwrap() {
            calls
                .create(cid(n), uid("@m:b"), &room(n), BTreeSet::new(), true, now)
                .unwrap();
        }
        assert_eq!(
            calls.create(
                cid(200),
                uid("@m:b"),
                &room(200),
                BTreeSet::new(),
                true,
                now
            ),
            Err(Refusal::TooManyCalls)
        );
    }

    #[test]
    fn unjoined_and_emptied_calls_are_reaped() {
        let mut calls = Calls::new("b");
        let t0 = Instant::now();
        calls
            .create(cid(1), uid("@m:b"), ROOM, BTreeSet::new(), true, t0)
            .unwrap();
        calls
            .create(cid(2), uid("@m:b"), &room(2), BTreeSet::new(), true, t0)
            .unwrap();
        calls.admit(&cid(2), 7, uid("@m:b"), "D", t0).unwrap();

        // Nobody joined call 1; call 2 is live.
        calls.reap(t0 + UNJOINED_TTL);
        assert!(calls.get(&cid(1)).is_none());
        assert!(calls.get(&cid(2)).is_some());

        // The last member leaves; a reload within EMPTY_TTL finds it.
        let t1 = t0 + UNJOINED_TTL;
        assert_eq!(calls.leave(7, t1), Some(cid(2)));
        assert_eq!(calls.leave(7, t1), None);
        calls.reap(t1 + EMPTY_TTL / 2);
        assert!(calls.get(&cid(2)).is_some());
        calls
            .admit(&cid(2), 8, uid("@m:b"), "D", t1 + EMPTY_TTL / 2)
            .unwrap();
        calls.reap(t1 + EMPTY_TTL * 3);
        assert!(calls.get(&cid(2)).is_some(), "a member is back in");
        calls.leave(8, t1 + EMPTY_TTL * 3);
        calls.reap(t1 + EMPTY_TTL * 4);
        assert!(calls.get(&cid(2)).is_none());
    }

    #[test]
    fn an_agent_is_not_a_person_of_the_room() {
        let mut calls = Calls::new("b");
        let now = Instant::now();
        calls
            .create(cid(1), uid("@m:b"), ROOM, BTreeSet::new(), false, now)
            .unwrap();
        calls.admit(&cid(1), 1, uid("@m:b"), "D", now).unwrap();
        // The agent a person added speaks as that person, on the same device.
        calls.admit(&cid(1), 2, uid("@m:b"), "D", now).unwrap();
        calls.mark_agent(&cid(1), 2);
        assert!(calls.has_people(&cid(1)));
        assert_eq!(calls.stranded_guests(&cid(1)), [] as [u64; 0]);

        // An agent invites nobody and streams nothing.
        assert_eq!(
            calls.invite(&cid(1), 2, &uid("@m:b"), "x".repeat(22), now),
            Err(Refusal::GuestsCannot)
        );
        assert_eq!(
            calls.go_live(&cid(1), 2, &uid("@m:b")),
            Err(Refusal::GuestsCannot)
        );

        // Once the person is gone the agent is stranded, like a guest.
        calls.leave(1, now);
        assert!(!calls.has_people(&cid(1)));
        assert_eq!(calls.stranded_guests(&cid(1)), vec![2]);
    }

    #[test]
    fn call_of_finds_a_members_call() {
        let mut calls = Calls::new("b");
        let now = Instant::now();
        calls
            .create(cid(1), uid("@m:b"), ROOM, BTreeSet::new(), false, now)
            .unwrap();
        calls.admit(&cid(1), 4, uid("@m:b"), "D", now).unwrap();
        assert_eq!(calls.call_of(4).map(|(id, _)| id.clone()), Some(cid(1)));
        assert!(calls.call_of(5).is_none());
    }

    #[test]
    fn one_member_streams_a_call_at_a_time() {
        let mut calls = Calls::new("b");
        let now = Instant::now();
        calls
            .create(cid(1), uid("@m:b"), ROOM, invite(&["@eva:b"]), true, now)
            .unwrap();
        calls.admit(&cid(1), 1, uid("@m:b"), "D", now).unwrap();
        calls.admit(&cid(1), 2, uid("@eva:b"), "D", now).unwrap();

        // A participant is only who joined as it.
        assert_eq!(
            calls.go_live(&cid(1), 1, &uid("@eva:b")),
            Err(Refusal::NotMember)
        );
        assert_eq!(
            calls.go_live(&cid(1), 9, &uid("@m:b")),
            Err(Refusal::NotMember)
        );
        assert_eq!(
            calls.go_live(&cid(2), 1, &uid("@m:b")),
            Err(Refusal::NoSuchCall)
        );

        calls.go_live(&cid(1), 1, &uid("@m:b")).unwrap();
        calls.go_live(&cid(1), 1, &uid("@m:b")).unwrap();
        assert_eq!(
            calls.go_live(&cid(1), 2, &uid("@eva:b")),
            Err(Refusal::AlreadyLive)
        );
        assert!(!calls.end_live(&cid(1), 2));
        assert!(calls.end_live(&cid(1), 1));
        calls.go_live(&cid(1), 2, &uid("@eva:b")).unwrap();

        // Leaving ends the member's stream.
        calls.leave(2, now);
        assert_eq!(calls.get(&cid(1)).unwrap().live, None);
    }

    #[test]
    fn a_guest_comes_in_on_a_live_link_one_at_a_time() {
        let mut calls = Calls::new("b");
        let t0 = Instant::now();
        calls
            .create(cid(1), uid("@m:b"), ROOM, BTreeSet::new(), true, t0)
            .unwrap();
        calls.admit(&cid(1), 1, uid("@m:b"), "D", t0).unwrap();
        // Only a member of the call makes a link, as who they are.
        assert_eq!(
            calls.invite(&cid(1), 1, &uid("@eva:b"), "i1".into(), t0),
            Err(Refusal::NotMember)
        );
        calls
            .invite(&cid(1), 1, &uid("@m:b"), "i1".into(), t0)
            .unwrap();

        assert_eq!(
            calls.admit_guest(&cid(1), 2, "nope", "Ana", t0).err(),
            Some(Refusal::NotInvited)
        );
        for bad in ["", "   ", "a\nb", &"x".repeat(41)] {
            assert_eq!(
                calls.admit_guest(&cid(1), 2, "i1", bad, t0).err(),
                Some(Refusal::BadName),
                "{bad:?}"
            );
        }
        let call = calls.admit_guest(&cid(1), 2, "i1", " Ana ", t0).unwrap();
        let ana = &call.members[&2];
        assert_eq!(ana.guest.as_ref().map(|g| g.name.as_str()), Some("Ana"));
        assert_eq!(ana.user.server(), "guest.invalid");
        // One guest per link at a time; back in once they left.
        assert_eq!(
            calls.admit_guest(&cid(1), 3, "i1", "Bob", t0).err(),
            Some(Refusal::InviteInUse)
        );
        calls.leave(2, t0);
        calls.admit_guest(&cid(1), 3, "i1", "Ana", t0).unwrap();

        // A guest makes no links and streams nothing.
        assert_eq!(
            calls.invite(&cid(1), 3, &uid("@guest-3:guest.invalid"), "i2".into(), t0),
            Err(Refusal::GuestsCannot)
        );
        assert_eq!(
            calls.go_live(&cid(1), 3, &uid("@guest-3:guest.invalid")),
            Err(Refusal::GuestsCannot)
        );

        // With the room's people gone the guest is stranded, and the link
        // lets nobody else in.
        assert_eq!(calls.stranded_guests(&cid(1)), [] as [u64; 0]);
        assert!(calls.has_people(&cid(1)));
        calls.leave(1, t0);
        assert_eq!(calls.stranded_guests(&cid(1)), vec![3]);
        assert!(!calls.has_people(&cid(1)));
        calls.leave(3, t0);
        assert_eq!(
            calls.admit_guest(&cid(1), 4, "i1", "Ana", t0).err(),
            Some(Refusal::NoSuchCall)
        );
    }

    #[test]
    fn guest_links_expire_and_are_capped() {
        let mut calls = Calls::new("b");
        let t0 = Instant::now();
        calls
            .create(cid(1), uid("@m:b"), ROOM, BTreeSet::new(), true, t0)
            .unwrap();
        calls.admit(&cid(1), 1, uid("@m:b"), "D", t0).unwrap();
        for n in 0..MAX_INVITES {
            calls
                .invite(&cid(1), 1, &uid("@m:b"), format!("i{n}"), t0)
                .unwrap();
        }
        assert_eq!(
            calls.invite(&cid(1), 1, &uid("@m:b"), "more".into(), t0),
            Err(Refusal::TooManyInvites)
        );
        let later = t0 + INVITE_TTL + Duration::from_secs(1);
        assert_eq!(
            calls.admit_guest(&cid(1), 2, "i0", "Ana", later).err(),
            Some(Refusal::NotInvited)
        );
        // Expired links make room for new ones.
        calls
            .invite(&cid(1), 1, &uid("@m:b"), "fresh".into(), later)
            .unwrap();
        calls
            .admit_guest(&cid(1), 2, "fresh", "Ana", later)
            .unwrap();
    }
}
