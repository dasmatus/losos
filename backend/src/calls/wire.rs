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

pub use losos_calls_core::wire::{
    ClientMsg, CreateCall, CreateInvite, MemberInfo, ServerMsg, StreamId,
};
