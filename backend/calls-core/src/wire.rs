//! The call page's messages to the SFU and back, one JSON object per
//! websocket text frame. `backend/src/calls/wire.rs` draws their order.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ids::ParticipantId;
use crate::member::Member;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum ClientMsg {
    Join {
        call: String,
        device: String,
        /// The page is joining on behalf of an agent (`voice/agent.ts`): a
        /// participant that listens and speaks for the person who added it.
        /// It is shown as an agent, never counts as a person of the room,
        /// and is sent the call's audio but none of its video.
        #[serde(default)]
        agent: bool,
    },
    /// A guest's first message, on `/calls/guest/ws`.
    Guest {
        call: String,
        invite: String,
        name: String,
    },
    /// A message for one other participant, passed on as it is: how a
    /// guest, who has no Olm, and the members agree on keys
    /// (`admin-ui/app/src/calls/guests.ts`).
    Relay {
        to: ParticipantId,
        body: Value,
    },
    Offer {
        sdp: String,
    },
    Answer {
        sdp: String,
    },
    /// The page started or stopped sharing its screen. The screen's track
    /// only goes quiet when a share stops, which a receiver cannot tell
    /// from a frozen picture, so the others learn it from `members`.
    Screen {
        on: bool,
    },
    Leave,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MemberInfo {
    pid: ParticipantId,
    user: String,
    device: String,
    /// A guest's name; absent for the room's own people.
    #[serde(skip_serializing_if = "Option::is_none")]
    guest: Option<String>,
    /// Whether this member is sharing their screen now.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    screen: bool,
    /// An agent added by the member `user` (same user, same device).
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    agent: bool,
}

impl ClientMsg {
    /// The longest message a page sends: it carries one SDP, and a few
    /// dozen m-lines fit easily.
    #[must_use]
    pub const fn max_len() -> usize {
        64 * 1024
    }
}

impl MemberInfo {
    /// `member`, in the call as `pid`, as the pages see them.
    #[must_use]
    pub fn of(pid: ParticipantId, member: &Member, screen: bool) -> Self {
        MemberInfo {
            pid,
            user: member.user().to_string(),
            device: member.device().clone(),
            guest: member.guest().as_ref().map(|guest| guest.name().clone()),
            screen,
            agent: member.agent(),
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ServerMsg {
    Joined {
        you: ParticipantId,
        video: bool,
        members: Vec<MemberInfo>,
    },
    Members {
        members: Vec<MemberInfo>,
        /// Who streams the call out in podcast mode, if anyone: every page
        /// shows that the call is public then.
        live: Option<ParticipantId>,
    },
    Offer {
        sdp: String,
    },
    Answer {
        sdp: String,
    },
    Relay {
        from: ParticipantId,
        body: Value,
    },
    Error {
        code: String,
    },
    /// `user`, whom this call rang, said no to it.
    Declined {
        user: String,
    },
    /// The answer to `leave`.
    Left {
        last: bool,
    },
}

/// The input of `inviteGuest`: a member asks for a guest link.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get, take(pid))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateInvite {
    call: String,
    pid: ParticipantId,
}

/// The input of `startCall`. `token` is the person's own Matrix
/// access token, which the SFU asks the homeserver about once
/// ([`crate::rooms`]) and keeps nowhere.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(get)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateCall {
    room: String,
    token: String,
    video: bool,
}

/// The stream ids a member's tracks carry to the others.
pub struct StreamId;

impl StreamId {
    /// The camera and the microphone of `pid`, or their screen.
    #[must_use]
    pub fn of(pid: ParticipantId, screen: bool) -> String {
        if screen {
            format!("p{pid}-screen")
        } else {
            format!("p{pid}")
        }
    }
}

#[cfg(test)]
mod tests;
