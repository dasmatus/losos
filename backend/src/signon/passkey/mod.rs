//! Passkeys and security keys: the options and the checks are
//! [`losos_sign_in_core::passkey`]'s, and ring checks the signatures
//! ([`crate::ring_crypto`]).

pub use losos_sign_in_core::passkey::*;

#[cfg(test)]
#[path = "../../../tests/signon_common/authenticator.rs"]
mod authenticator;
#[cfg(test)]
mod tests;
