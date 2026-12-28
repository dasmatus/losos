//! Why a request did not happen, in words the Mail page shows.

use alloc::string::String;
use core::{error::Error, fmt};

/// A request the Mail page cannot have, in words it shows as they are.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, take(message))]
pub struct Refused {
    /// The HTTP status lososd answers with.
    status: u16,
    message: String,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for Refused {}

impl Refused {
    pub fn new(status: u16, message: impl Into<String>) -> Refused {
        Refused {
            status,
            message: message.into(),
        }
    }

    /// The server is not answering: it is starting, or sharing went off.
    #[must_use]
    pub fn not_up() -> Refused {
        Refused::new(503, "the mail server is starting; try again in a minute")
    }

    /// Mail is not live on this box: off, or the box does not share its
    /// storage. The page does not exist then either.
    #[must_use]
    pub fn closed() -> Refused {
        Refused::new(404, "there is no mail on this box")
    }

    /// The server answered something nothing here expected.
    #[must_use]
    pub fn odd(what: &str) -> Refused {
        tracing::warn!(what, "the mail server answered something unexpected");
        Refused::new(
            502,
            "the mail server gave an answer LosOS Mail does not understand",
        )
    }

    /// The message is not there, or its id is not one.
    pub(crate) fn no_message(status: u16) -> Refused {
        Refused::new(status, "no such message")
    }

    /// The server would not send, and why.
    pub(crate) fn not_sent(why: &str) -> Refused {
        Refused::new(422, alloc::format!("the message was not sent: {why}"))
    }
}
