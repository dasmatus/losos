//! The message of an install that stopped.

use alloc::format;
use alloc::string::String;

/// What the person sees, and the report carries, of a stopped install.
pub struct Stop;

impl Stop {
    /// What a failed command's message ends with on the panel.
    #[must_use]
    pub fn tty2_hint() -> &'static str {
        "see tty2 for the live command log"
    }

    /// `message` without the pointer to tty2. That is for the person at the
    /// screen; the report carries the output itself.
    #[must_use]
    pub fn message(message: &str) -> &str {
        message
            .trim_end_matches('.')
            .trim_end_matches(Self::tty2_hint())
            .trim_end_matches("; ")
    }

    /// The address of `page` on the public handbook, for a failure it
    /// explains.
    #[must_use]
    pub fn handbook_url(page: &str) -> String {
        format!("https://losos.dasmat.us/{page}/")
    }
}

#[cfg(test)]
mod tests;
