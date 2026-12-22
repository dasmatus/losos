//! The call page's messages to the SFU and back, one JSON object per
//! websocket text frame.
//!
//! ```text
//!   page                                   SFU
//!   join {call, device}              ──►
//!                                    ◄──   joined {you, video, members}
//!   offer {sdp}  (audio, camera, screen) ──►
//!                                    ◄──   answer {sdp}
//!                                    ◄──   offer {sdp}  (someone's tracks)
//!   answer {sdp}                     ──►
//!                                    ◄──   members {members, live}  (on every join/leave/stream/share)
//!   screen {on}                      ──►   (a share starts or stops)
//!   relay {to, body}                 ──►
//!                                    ◄──   relay {from, body}  (guest key agreement)
//!                                    ◄──   declined {user}  (someone it rang said no)
//!   leave                            ──►
//!                                    ◄──   left {last}  (then the SFU closes the socket)
//! ```
//!
//! `last` says whether nobody of the room is left in the call. The page
//! that hears `true` tells the room the call ended; two people who hang up
//! at once cannot both think the other one is still there.
//!
//! A guest's socket is `/calls/guest/ws` and starts with
//! `guest {call, invite, name}` instead of `join`; the rest is the same.
//!
//! A member's tracks reach the others with the stream id `p<pid>`, so a
//! page knows whose frames it is decrypting from `members`. The second
//! video m-line a page offers is its screen, which goes out as
//! `p<pid>-screen`: the screen is a track of its own, so the camera stays
//! on while someone shares.

use super::admit::ParticipantId;
use serde::{Deserialize, Serialize};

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
        body: serde_json::Value,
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
    pub pid: ParticipantId,
    pub user: String,
    pub device: String,
    /// A guest's name; absent for the room's own people.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guest: Option<String>,
    /// Whether this member is sharing their screen now.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub screen: bool,
    /// An agent added by the member `user` (same user, same device).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub agent: bool,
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
        body: serde_json::Value,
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

/// The body of `POST /calls/api/invites`: a member asks for a guest link.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateInvite {
    pub call: String,
    pub pid: ParticipantId,
}

/// The body of `POST /calls/api/calls`. `token` is the person's own Matrix
/// access token, which the SFU asks the homeserver about once
/// ([`super::rooms`]) and keeps nowhere.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateCall {
    pub room: String,
    pub token: String,
    pub video: bool,
}

/// The stream id a member's tracks carry to the others.
pub(crate) fn stream_id(pid: ParticipantId) -> String {
    format!("p{pid}")
}

/// The stream id of a member's screen.
pub(crate) fn screen_stream_id(pid: ParticipantId) -> String {
    format!("p{pid}-screen")
}

#[cfg(test)]
mod tests;
