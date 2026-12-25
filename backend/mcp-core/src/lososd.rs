//! The box, as this server reaches it.

use alloc::string::String;
use core::time::Duration;

use losos_agents_core::Operation;

use crate::answer::Printed;

/// One POST to the box's GraphQL API, as the token's person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpCall {
    body: String,
    confirm: Option<String>,
    limit: Duration,
}

impl HttpCall {
    pub(crate) fn new(body: String, confirm: Option<String>, limit: Duration) -> Self {
        Self {
            body,
            confirm,
            limit,
        }
    }

    /// The JSON to post.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// For `X-Losos-Confirm`: the destructive tool the person agreed to.
    #[must_use]
    pub fn confirm(&self) -> Option<&str> {
        self.confirm.as_deref()
    }

    /// How long to wait for the answer.
    #[must_use]
    pub fn limit(&self) -> Duration {
        self.limit
    }
}

/// lososd's GraphQL API. Nothing is kept between two calls.
pub trait Lososd {
    /// Whether there is a token at all; without one nothing is asked.
    fn has_token(&self) -> bool;

    /// The root field called `name`, from the schema this build carries.
    fn operation(&self, name: &str) -> Option<Operation>;

    /// Makes one request and hands back what curl printed.
    /// # Errors
    /// Why curl did not run.
    fn send(&self, call: &HttpCall) -> Result<Printed, String>;
}
