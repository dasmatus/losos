//! Second factors: authenticator apps ([`totp`]) and passkeys (the
//! [`super::passkey`] checks), kept in the session file ([`rows`]), with
//! app secrets sealed ([`seal`]) and half-done steps in memory
//! ([`pending`]).

pub mod passkey_rows;
pub mod pending;
pub mod person_rows;
pub mod rows;
pub mod seal;
pub mod totp;

#[cfg(test)]
mod tests;
