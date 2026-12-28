//! What crosses an open link in text frames: requests with an id, their
//! answers, and the beat that says a side is still there.

use super::{Frame, MeshError, Op};
use alloc::string::String;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Packet {
    Req {
        id: u64,
        op: Op,
    },
    Res {
        id: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ok: Option<Value>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        err: Option<String>,
    },
    /// Nothing to say, but still here.
    Beat,
}

impl Packet {
    /// The packet as a frame.
    ///
    /// # Errors
    /// [`MeshError::Protocol`] when it does not serialise.
    pub fn frame(&self) -> Result<Frame, MeshError> {
        serde_json::to_string(self)
            .map(Frame::Text)
            .map_err(|_| MeshError::Protocol)
    }

    /// The packet in a text frame, or `None` when it does not parse.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        serde_json::from_str(text).ok()
    }

    /// The answer to request `id`: only an error's code crosses.
    #[must_use]
    pub fn answer(id: u64, outcome: Result<Value, MeshError>) -> Self {
        let (ok, err) = match outcome {
            Ok(value) => (Some(value), None),
            Err(error) => (None, Some(error.code().into())),
        };
        Packet::Res { id, ok, err }
    }

    /// What an answer's two fields say.
    ///
    /// # Errors
    /// The other box's code for why not.
    pub fn outcome(ok: Option<Value>, err: Option<String>) -> Result<Value, String> {
        match err {
            Some(code) => Err(code),
            None => Ok(ok.unwrap_or(Value::Null)),
        }
    }
}
