//! LosOS Forum and the blogs (`losos-forum`, modules/forum.nix): boards of
//! topics and live channels, and an `ActivityPub` blog per person whose
//! comments are Forum topics. Reading is open; writing needs a LosOS Login
//! person and the gate (`losos-gate`). One SQLite file ([`store`]) behind a
//! Unix socket only nginx opens, which makes `X-Losos-Forum-User` true.
#![forbid(unsafe_code)]

pub mod activitypub;
pub mod server;
pub mod store;

/// The gate's answer, as the pages and the API use it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    pub open: bool,
    /// `noEdge`, `secondaryPath` or `unknownTier` while closed.
    pub reason: Option<String>,
}

impl Gate {
    #[must_use]
    pub fn open() -> Gate {
        Gate {
            open: true,
            reason: None,
        }
    }
    #[must_use]
    pub fn closed(reason: &str) -> Gate {
        Gate {
            open: false,
            reason: Some(reason.to_string()),
        }
    }
}
