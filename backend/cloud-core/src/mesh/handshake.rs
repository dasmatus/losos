//! The handshake that opens a link, message by message: what each side
//! says, what it takes from the other, and why it refuses.

use super::{Address, Frame, MeshError, Refusal};
use alloc::string::String;
use serde::{Deserialize, Serialize};

/// A handshake message, in a text frame.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Handshake {
    Hello {
        /// The protocol's version, 1.
        #[serde(rename = "v")]
        version: u32,
        from: String,
        to: String,
        key: String,
        nonce: String,
    },
    Welcome {
        from: String,
        key: String,
        nonce: String,
        sig: String,
    },
    Auth {
        sig: String,
    },
    Ready,
    Refused {
        reason: String,
    },
}

/// The dialler's hello, once it checks out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hello {
    pub from: String,
    pub key: String,
    pub nonce: String,
}

/// The answerer's welcome, whose signature is still to be checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Welcome {
    pub key: String,
    pub nonce: String,
    pub signature: String,
}

impl Handshake {
    /// The message as a frame.
    ///
    /// # Errors
    /// [`MeshError::Protocol`] when it does not serialise.
    pub fn frame(&self) -> Result<Frame, MeshError> {
        serde_json::to_string(self)
            .map(Frame::Text)
            .map_err(|_| MeshError::Protocol)
    }

    /// The message in a frame.
    ///
    /// # Errors
    /// [`MeshError::Protocol`] when the frame holds none.
    pub fn read(frame: &Frame) -> Result<Self, MeshError> {
        match frame {
            Frame::Text(text) => serde_json::from_str(text).map_err(|_| MeshError::Protocol),
            Frame::Binary(_) => Err(MeshError::Protocol),
        }
    }

    /// The hello `me` was sent.
    ///
    /// # Errors
    /// It is something else, for another box, or from no name a box has.
    pub fn into_hello(self, me: &str) -> Result<Hello, Refusal> {
        let Handshake::Hello {
            version: 1,
            from,
            to,
            key,
            nonce,
        } = self
        else {
            return Err(Refusal::protocol());
        };
        if to != me {
            return Err(Refusal {
                reason: "wrong-box",
                error: MeshError::WrongBox,
            });
        }
        if !Address::valid_box_name(&from) || from == me {
            return Err(Refusal {
                reason: "bad-name",
                error: MeshError::Protocol,
            });
        }
        Ok(Hello { from, key, nonce })
    }

    /// The welcome of the box that was dialled as `to`.
    ///
    /// # Errors
    /// Another box answered, or it refused.
    pub fn into_welcome(self, to: &str) -> Result<Welcome, MeshError> {
        match self {
            Handshake::Welcome { from, .. } if from != to => Err(MeshError::WrongBox),
            Handshake::Welcome {
                key, nonce, sig, ..
            } => Ok(Welcome {
                key,
                nonce,
                signature: sig,
            }),
            Handshake::Refused { reason } => Err(MeshError::Refused(reason)),
            _ => Err(MeshError::Protocol),
        }
    }

    /// The dialler's signature.
    ///
    /// # Errors
    /// The message is something else.
    pub fn into_auth(self) -> Result<String, Refusal> {
        match self {
            Handshake::Auth { sig } => Ok(sig),
            _ => Err(Refusal::protocol()),
        }
    }

    /// The answerer's last word.
    ///
    /// # Errors
    /// It refused, or said something else.
    pub fn into_ready(self) -> Result<(), MeshError> {
        match self {
            Handshake::Ready => Ok(()),
            Handshake::Refused { reason } => Err(MeshError::Refused(reason)),
            _ => Err(MeshError::Protocol),
        }
    }
}
