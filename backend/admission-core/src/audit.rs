//! One line of the audit log.

use alloc::format;
use alloc::string::String;

use serde_json::json;

/// What was asked, what became of it, and by whom.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Line<'a> {
    /// When, RFC 3339.
    at: &'a str,
    route: &'a str,
    outcome: &'a str,
    remote: &'a str,
    /// A sign-in name, or `spare-key`, once the caller is known.
    who: Option<&'a str>,
}

impl Line<'_> {
    /// The word for a mutating call's outcome, by its status.
    #[must_use]
    pub fn outcome_of(status: u16) -> &'static str {
        match status {
            200..=299 => "ok",
            400..=499 => "rejected",
            _ => "error",
        }
    }

    /// The record as one JSON line, newline included.
    // The token, request bodies and passwords are never passed in, so they
    // cannot be logged.
    #[must_use]
    pub fn text(&self) -> String {
        let mut line = json!({
            "ts": self.at,
            "route": self.route,
            "outcome": self.outcome,
            "remote": self.remote,
        });
        if let Some(who) = self.who {
            line["who"] = who.into();
        }
        format!("{line}\n")
    }
}
