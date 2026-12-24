//! What can go wrong. An error names a rule or a type, never what was sent.

use alloc::string::String;

/// Why a super duper secure messaging operation could not happen.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The request itself was refused; the reason names the rule
    /// broken, never what was sent.
    #[error("invalid input: {0}")]
    Invalid(String),
    /// `SimpleX` answered `chatCmdError`; `0` is the error type string
    /// only, never message text.
    #[error("SimpleX refused: {0}")]
    ChatCmdError(String),
    /// `SimpleX` could not be reached or answered something unusable;
    /// `0` names an error type only.
    #[error("SimpleX error: {0}")]
    SimpleX(String),
    /// The address simplex-chat listens on is not loopback.
    #[error("SimpleX API address is not loopback")]
    NotLoopback,
    /// The person->userId users file could not be read or written.
    #[error("could not read or write the SimpleX users file")]
    Storage,
}
