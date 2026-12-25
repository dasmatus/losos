//! What can be wrong with something the other end sent.

use alloc::string::String;

/// Why a message, a path or a proof was not taken.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Broken {
    /// A frame, line or path over its limit.
    #[error("the other end sent something longer than allowed")]
    TooLong,
    /// More than this end can remember for it.
    #[error("the other end asks for more than it takes")]
    TooMuch,
    /// A kind of frame this version does not know.
    #[error("the other end sent an unknown kind of message ({0})")]
    UnknownKind(u8),
    /// A message that ends early or does not read.
    #[error("the other end sent a message that does not read")]
    Unreadable,
    /// A path outside the folders of the session.
    #[error("the path {0} is outside of this session's folders")]
    Outside(String),
    /// A folder that may not be kept in step.
    #[error("the folder {0} cannot be shared with an agent")]
    Folder(String),
    /// The other end does not have the secret.
    #[error("the other end could not prove itself")]
    Unproven,
}
