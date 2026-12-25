//! What a page must say before its recording is taken: a call, who it is in
//! that call, and an address ffmpeg may send to.

use alloc::string::String;

use super::{Hello, Rtmp};
use crate::ids::{CallId, ParticipantId, UserId};
use crate::refusal::Refusal;

/// A stream asked for, not yet allowed by the call.
#[derive(Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(pid))]
pub struct Asked {
    call: CallId,
    pid: ParticipantId,
    user: UserId,
    rtmp: String,
}

impl Asked {
    /// Read the page's first message; `user` is who nginx says is asking.
    /// # Errors
    /// The code the page is told, for the first thing that is wrong.
    pub fn read(first: &str, user: Result<UserId, Refusal>) -> Result<Self, &'static str> {
        let hello: Hello = serde_json::from_str(first).map_err(|_| "badMessage")?;
        if !Rtmp::valid(&hello.rtmp) {
            return Err("badAddress");
        }
        Ok(Asked {
            call: CallId::parse(&hello.call).map_err(Refusal::code)?,
            pid: hello.pid,
            user: user.map_err(Refusal::code)?,
            rtmp: hello.rtmp,
        })
    }
}

#[cfg(test)]
mod tests;
