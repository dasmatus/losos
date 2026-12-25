//! Why something between boxes did not work, as the wire and the web app
//! are told it.

use crate::collab::Unopenable;
use alloc::string::String;

/// Why something between boxes did not work. `code` is what crosses the
/// wire and what the web app shows a sentence for.
#[derive(Debug, thiserror::Error)]
pub enum MeshError {
    #[error("the connection closed")]
    Closed,
    #[error("the other box did not answer in time")]
    Timeout,
    #[error("the other box spoke something else")]
    Protocol,
    #[error("another box answered at that name")]
    WrongBox,
    #[error("a signature did not check out")]
    BadSignature,
    #[error("{0} answers with a different key than before")]
    KeyChanged(String),
    #[error("the other box refused: {0}")]
    Refused(String),
    #[error("the other box said: {0}")]
    Remote(String),
    #[error("{0} could not be reached")]
    Unreachable(String),
    #[error("the box's records could not be read or written")]
    Store,
    #[error("no such share or file")]
    NotFound,
    #[error("not allowed")]
    Forbidden,
    #[error("that is not an address like name@box")]
    BadAddress,
    #[error("the file cannot be edited together")]
    Open(#[from] Unopenable),
    #[error("the file is too large to send")]
    TooLarge,
}

impl MeshError {
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            MeshError::Closed => "closed",
            MeshError::Timeout => "timeout",
            MeshError::Protocol => "protocol",
            MeshError::WrongBox => "wrong-box",
            MeshError::BadSignature => "bad-signature",
            MeshError::KeyChanged(_) => "key-changed",
            MeshError::Refused(_) => "refused",
            MeshError::Remote(_) => "remote",
            MeshError::Unreachable(_) => "unreachable",
            MeshError::Store => "store",
            MeshError::Forbidden => "forbidden",
            MeshError::BadAddress => "bad-address",
            MeshError::Open(Unopenable::NotText) => "not-text",
            MeshError::Open(Unopenable::TooLarge) | MeshError::TooLarge => "too-large",
            MeshError::Open(Unopenable::Folder) => "folder",
            MeshError::NotFound | MeshError::Open(_) => "not-found",
        }
    }

    /// The code in the cloud API's camelCase.
    #[must_use]
    pub fn api_code(&self) -> String {
        let mut code = String::new();
        let mut upper = false;
        for c in self.code().chars() {
            if c == '-' {
                upper = true;
            } else if upper {
                code.push(c.to_ascii_uppercase());
                upper = false;
            } else {
                code.push(c);
            }
        }
        code
    }

    /// The HTTP status the web app is answered with.
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            MeshError::NotFound | MeshError::Open(Unopenable::NotFound) => 404,
            MeshError::Forbidden => 403,
            MeshError::BadAddress | MeshError::Open(_) | MeshError::TooLarge => 422,
            MeshError::Unreachable(_) | MeshError::Timeout | MeshError::Closed => 502,
            _ => 500,
        }
    }
}
