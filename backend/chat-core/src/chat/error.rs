//! Why chat could not do what was asked.

use alloc::string::{String, ToString};

/// Why chat could not do what was asked.
#[derive(Debug, thiserror::Error)]
pub enum ChatError {
    /// The box runs no chat.
    #[error("LosOS Chat is off on this box")]
    Off,
    /// The homeserver does not answer yet (starting, restarting).
    #[error("LosOS Chat is starting; try again in a moment")]
    NotUp,
    /// Who is asking cannot use chat: the spare key, the edge, or a person
    /// a rule of LosOS Login holds to their own account.
    #[error("{0}")]
    NotForYou(String),
    /// The homeserver refused, with its own status and errcode.
    #[error("the homeserver answered {status}: {errcode}")]
    Homeserver { status: u16, errcode: String },
}

impl ChatError {
    /// The HTTP status a page gets for it.
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            ChatError::Off => 404,
            ChatError::NotUp => 503,
            ChatError::NotForYou(_) => 403,
            ChatError::Homeserver { .. } => 502,
        }
    }

    /// Someone LosOS Login holds to their own account asked.
    #[must_use]
    pub fn held() -> Self {
        ChatError::NotForYou("finish what LosOS Login asks of your account first".to_string())
    }

    /// The homeserver answered 200 with something that is no answer.
    pub(super) fn odd(what: &str) -> Self {
        ChatError::Homeserver {
            status: 200,
            errcode: what.to_string(),
        }
    }
}
