//! How long a route may take to answer a field of the GraphQL API: what
//! lososd waits for it, and what a client of the API must outwait.

use core::time::Duration;

/// The longest a route may take, in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Patience {
    /// Who asks and what they may call, which the box knows at once.
    Brief = 10,
    /// As long as nginx gives any route: growing a disk or the first start
    /// of Docker takes minutes, and the box carries on after a call is cut.
    Usual = 600,
    /// A model split across boxes thinks for minutes; nginx gives its route
    /// as long (modules/containers.nix).
    Model = 1200,
}

impl Patience {
    /// The patience for the route with this pattern.
    #[must_use]
    pub fn of(pattern: &str) -> Patience {
        match pattern {
            "/api/market/llm/chat" => Patience::Model,
            _ => Patience::Usual,
        }
    }

    /// It as a duration.
    #[must_use]
    pub fn limit(self) -> Duration {
        Duration::from_secs(self as u64)
    }
}
