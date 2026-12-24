//! What a page hears on `GET /calls/api/rings`, one JSON object per frame:
//! `rings {rings}` once on opening, `ring {ring}` when a call starts to
//! ring, `over {call, missed}` when it was answered, declined or missed.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// A call that rings one person.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RingInfo {
    pub call: String,
    pub room: String,
    /// The room's name, in a room of more than two.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_name: Option<String>,
    pub caller: String,
    pub caller_name: String,
    pub video: bool,
    /// Milliseconds until it stops by itself.
    pub left: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum RingMsg {
    Rings {
        rings: Vec<RingInfo>,
    },
    Ring {
        ring: RingInfo,
    },
    Over {
        call: String,
        /// Nobody answered here or said no: the page lists a missed call.
        missed: bool,
    },
}

/// The body of `POST /calls/api/decline`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclineCall {
    pub call: String,
}
