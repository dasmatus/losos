//! Carrying second factors over from Authelia, once
//! (`losos-login import-authelia`). Authelia's database is only read: app
//! secrets are opened with its key ([`key`]) and sealed under LosOS Login's;
//! passkeys keep their name and handle. A factor already set up here is
//! never replaced, and [`report`] says what was carried and why not.

pub mod base32;
pub mod carry;
pub mod carry_apps;
pub mod carry_passkeys;
pub mod files;
pub mod key;
pub mod report;
pub mod source;

#[cfg(test)]
#[path = "../../../tests/signon_common/authelia.rs"]
mod authelia;
#[cfg(test)]
mod key_tests;
#[cfg(test)]
mod tests;
