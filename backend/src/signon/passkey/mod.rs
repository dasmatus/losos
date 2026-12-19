//! Passkeys and security keys (WebAuthn): the options handed to the
//! browser and the checks on what comes back. Signatures are checked with
//! ring; [`cbor`] reads the little CBOR involved. Not webauthn-rs: it links
//! OpenSSL, which nothing else in the backend does.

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
#[path = "../../../tests/signon_common/authenticator.rs"]
mod authenticator;
#[cfg(test)]
mod cbor_tests;
#[cfg(test)]
mod tests;
