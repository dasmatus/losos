//! What a request that gets no answer is told: a status and one sentence.

use alloc::format;
use alloc::string::String;

/// Why a request gets no answer it wanted.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(message))]
pub struct Refusal {
    /// The HTTP status.
    status: u16,
    message: String,
}

impl Refusal {
    /// The answer `status` with `message` as its reason.
    pub fn new(status: u16, message: impl Into<String>) -> Refusal {
        Refusal {
            status,
            message: message.into(),
        }
    }

    /// 404: there is no such thing, or none this caller may know of.
    #[must_use]
    pub fn missing(what: &str) -> Refusal {
        Refusal::new(404, format!("No such {what}."))
    }

    /// 422: what was sent breaks a rule, which `message` names.
    pub fn bad(message: impl Into<String>) -> Refusal {
        Refusal::new(422, message)
    }

    /// 403: known, and not allowed.
    pub fn forbidden(message: impl Into<String>) -> Refusal {
        Refusal::new(403, message)
    }

    /// 401: git answers it by asking its credential helper.
    pub fn sign_in(message: impl Into<String>) -> Refusal {
        Refusal::new(401, message)
    }

    /// 409: `what` is taken already.
    #[must_use]
    pub fn taken(what: &str) -> Refusal {
        Refusal::new(409, format!("There is already {what}."))
    }

    /// 500: the box's own fault, which only its log explains.
    #[must_use]
    pub fn broken() -> Refusal {
        Refusal::new(500, "LosOS Repos could not answer.")
    }
}

#[cfg(test)]
mod tests;
