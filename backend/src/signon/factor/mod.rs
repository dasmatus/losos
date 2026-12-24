//! Second factors: authenticator apps ([`totp`]) and passkeys (the
//! [`super::passkey`] checks), kept in the session file ([`rows`]), with
//! app secrets sealed ([`seal`]), half-done steps in memory
//! ([`pending`]) and factors carried over from Authelia ([`imported_rows`]).

pub mod imported_rows;
pub mod passkey_rows;
pub mod pending;
pub mod person_rows;
pub mod rows;
pub mod seal;

pub use losos_sign_in_core::factor::totp;

#[cfg(test)]
mod tests;
