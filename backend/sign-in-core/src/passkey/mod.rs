//! Passkeys and security keys (`WebAuthn`): the options handed to the
//! browser and the checks on what comes back. The caller's library checks
//! signatures ([`crate::crypto::Signatures`]); [`cbor`] reads the little
//! CBOR involved. Not webauthn-rs: it links OpenSSL.

pub mod assert;
pub mod auth_data;
pub mod cbor;
pub mod client_data;
pub mod cose;
pub mod options;
pub mod party;
pub mod register;
pub mod wire;

#[cfg(test)]
mod cbor_tests;
#[cfg(test)]
mod party_tests;
