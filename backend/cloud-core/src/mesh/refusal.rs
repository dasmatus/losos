//! Why the answerer of a handshake hangs up.

use super::MeshError;
use alloc::string::String;

/// Why the answerer hangs up: the word the dialler is told, and the error.
#[derive(Debug, losos_fields::Fields)]
#[fields(get, take(error), new)]
pub struct Refusal {
    reason: &'static str,
    error: MeshError,
}

impl Refusal {
    /// The dialler said something else than the handshake's next message.
    pub(super) fn protocol() -> Self {
        Refusal {
            reason: "protocol",
            error: MeshError::Protocol,
        }
    }

    /// The dialler's signature did not check out.
    #[must_use]
    pub fn bad_signature() -> Self {
        Refusal {
            reason: "bad-signature",
            error: MeshError::BadSignature,
        }
    }

    /// Whether `pinned`, the key kept for the box `from`, is the one it
    /// gave; `Ok(false)` when the two never met.
    ///
    /// # Errors
    /// The box answers with another key now.
    pub fn check_pin(pinned: Option<&str>, from: &str, key: &str) -> Result<bool, Self> {
        match pinned {
            None => Ok(false),
            Some(known) if known == key => Ok(true),
            Some(_) => Err(Refusal {
                reason: "key-changed",
                error: MeshError::KeyChanged(from.into()),
            }),
        }
    }

    /// Check the key a new box gave against what the box at its name
    /// answered with.
    ///
    /// # Errors
    /// Another key is there, or nothing could be reached.
    pub fn check_learned(learned: Result<String, MeshError>, key: &str) -> Result<(), Self> {
        match learned {
            Ok(found) if found == key => Ok(()),
            Ok(_) => Err(Refusal {
                reason: "not-that-box",
                error: MeshError::WrongBox,
            }),
            Err(error) => Err(Refusal {
                reason: "unreachable",
                error,
            }),
        }
    }
}
