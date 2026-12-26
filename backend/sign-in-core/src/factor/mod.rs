//! Second factors without I/O: authenticator app codes ([`totp`])
//! and the steps half done ([`pending`]).

pub mod pending;
pub mod totp;

#[cfg(test)]
mod pending_tests;
#[cfg(test)]
mod totp_tests;
