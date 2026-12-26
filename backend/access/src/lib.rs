//! Personal access tokens and the `OpenPGP` envelope of the `losos` terminal
//! client, for both servers that answer it: `lososd` on a box and
//! `losos-registrar` on an edge. The wire contract is
//! `docs/terminal-access.md`; this crate is its server half.
//!
//! A call is honoured only with two things at once: a token the owner made
//! in the web UI, and a signature by the GPG key that token is bound to,
//! which had to be seeded before the server ran (`losos.access.gpgKeys`,
//! `losos.edge.access.gpgKeys`). Neither alone gets in. The envelope is one
//! `OpenPGP` message, signed by the client and encrypted to the server's own
//! key ([`HostKey`]); the answer is signed by the server and encrypted back
//! to the key that signed the request. That is why the plain HTTP of a LAN
//! box carries neither the token nor the answers in the clear.
//!
//! The rules are `losos-access-core`'s, without std and re-exported here at
//! the paths they always had. This crate adds what needs rPGP or the
//! operating system: the keys, sealing and opening, the files, the locks,
//! the random numbers and the clock.

#[cfg(test)]
extern crate alloc;

mod client;
mod envelope;
pub mod gateway;
mod keys;
mod post_quantum;
mod tokens;

pub use client::{open_call, seal_call, AnswerError, Unlocked, UserKey, UserKeyError};
pub use envelope::{
    open, open_answer, seal, seal_request, Answer, Opened, Refusal, Replay, Request, MAX_SKEW_SECS,
    REPLAY_SECS,
};
pub use keys::{HostKey, KeyError, Keyring, SeededKey};
pub use tokens::{
    backups_route, path_allowed, NewToken, Scope, TokenError, TokenRecord, TokenView, Tokens,
    BACKUPS_CLIENT_ID, BACKUPS_ROUTE, COMPANION_CLIENT_ID, MAX_NAME_CHARS, MAX_TOKENS,
    TUI_CLIENT_ID,
};

/// A fingerprint as the contract writes it: upper-case hex, no spaces.
pub(crate) fn fingerprint_hex(fp: &pgp::types::Fingerprint) -> String {
    format!("{fp:X}")
}

/// Now, as Unix seconds. The one clock read in the crate, for callers.
#[must_use]
pub fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}
