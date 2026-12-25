//! What the signalling side asks of the loop.

use super::super::admit::{CallId, ParticipantId, Refusal, UserId};
use super::super::rings::Sign;
use super::super::rings_wire::RingMsg;
use super::super::wire::ServerMsg;
use std::collections::BTreeSet;
use tokio::sync::{mpsc, oneshot};

pub type Reply<T> = oneshot::Sender<Result<T, Refusal>>;

/// What the signalling side asks of the loop.
#[derive(Debug)]
pub enum Command {
    Create {
        id: CallId,
        creator: UserId,
        room: String,
        invited: BTreeSet<UserId>,
        video: bool,
        /// The room's call, and whether this made it.
        reply: Reply<(CallId, bool)>,
    },
    Join {
        call: CallId,
        who: Who,
        out: mpsc::UnboundedSender<ServerMsg>,
        reply: Reply<ParticipantId>,
    },
    /// Pass `body` from `from` to `to`, if both are in one call.
    Relay {
        from: ParticipantId,
        to: ParticipantId,
        body: serde_json::Value,
    },
    /// `pid`, who is `user`, opens the call to a guest on `invite`.
    Invite {
        call: CallId,
        pid: ParticipantId,
        user: UserId,
        invite: String,
        reply: Reply<()>,
    },
    Offer {
        pid: ParticipantId,
        sdp: String,
    },
    Answer {
        pid: ParticipantId,
        sdp: String,
    },
    /// `pid` left; `reply` hears whether nobody of the room is left in
    /// its call.
    Leave {
        pid: ParticipantId,
        reply: Option<oneshot::Sender<bool>>,
    },
    /// `pid` started (`on`) or stopped sharing their screen.
    Screen {
        pid: ParticipantId,
        on: bool,
    },
    /// `pid`, who is `user`, starts (`on`) or stops streaming the call.
    Broadcast {
        call: CallId,
        pid: ParticipantId,
        user: UserId,
        on: bool,
        reply: Reply<()>,
    },
    /// Call `call` rings the people it invites, as `sign` says.
    Ring {
        call: CallId,
        sign: Sign,
    },
    /// A page of `user`'s wants to hear their calls ring.
    Watch {
        user: UserId,
        out: mpsc::UnboundedSender<RingMsg>,
    },
    /// `user` says no to the call that rings them.
    Decline {
        call: CallId,
        user: UserId,
    },
}

/// Who is joining: a person of the room, or a guest on a link.
#[derive(Debug)]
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
