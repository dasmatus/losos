//! Why a call says no, and what the browser is told of it.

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
    /// What the page is told.
    #[must_use]
    pub fn code(self) -> &'static str {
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
    #[must_use]
    pub fn status(self) -> u16 {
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
