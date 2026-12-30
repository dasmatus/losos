//! Tries at a secret by a caller this box already knows. [`super::gate::Gate::gate_at`]
//! counts failed sign-ins per address and forgets them at the next good
//! one; what a signed-in caller types is counted here, per person or
//! computer, and only the right secret clears it.

use crate::http::reply::Reply;
use std::time::Instant;

use actix_web::HttpResponse;

use super::Api;

/// Whose secret is tried.
pub(super) enum Guesses<'a> {
    /// A person's own password, on whichever route asks for it.
    Password(&'a str),
    /// The code a joined computer reports, by the computer's id.
    Code(&'a str),
}

impl Guesses<'_> {
    fn key(&self) -> String {
        match self {
            Self::Password(name) => format!("password {name}"),
            Self::Code(computer) => format!("code {computer}"),
        }
    }

    /// Counts one try before it is checked, so tries sent side by side all
    /// count, or answers how long the caller has to wait.
    pub(super) fn spend(&self, api: &Api) -> Result<(), Box<HttpResponse>> {
        let (key, now) = (self.key(), Instant::now());
        let Err(wait) = api.guesses.check(&key, now) else {
            api.guesses.record_failure(&key, now);
            return Ok(());
        };
        Err(Box::new(Reply::slow_down(wait)))
    }

    /// The secret was right: the count starts over.
    pub(super) fn found(&self, api: &Api) {
        api.guesses.record_success(&self.key());
    }
}

#[cfg(test)]
mod tests;
