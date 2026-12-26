//! Personal access tokens: `losos_pat_<id>_<secret>`, made in the web UI,
//! each bound to one seeded key. Only the SHA-256 of a token is kept. The
//! file, its lock and the random numbers are the caller's.

mod book;
mod client;
mod new;
mod record;
mod text;

pub use book::{Admitted, TokenBook};
pub use client::{BackupsRoute, Client};
pub use new::{CheckedToken, NewToken, TokenRefusal};
pub use record::{Scope, TokenRecord, TokenView};
pub use text::Presented;

/// How much a token file and one token's name may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Limit {
    Tokens = 32,
    NameChars = 64,
}

impl Limit {
    #[must_use]
    pub const fn count(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
mod tests;
