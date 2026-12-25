//! Carrying second factors over, once, from Authelia ([`files`]) and from
//! the session file LosOS Login kept before rqlite ([`old_files`]). The
//! older store is only read, app secrets stay sealed under LosOS Login's
//! key, passkeys keep their name and handle, and a factor already set up
//! here is never replaced. [`command`] is the command line.

pub mod base32;
pub mod carry;
pub mod carry_apps;
pub mod carry_passkeys;
pub mod command;
pub mod files;
pub mod key;
pub mod old_file;
pub mod old_files;
mod old_tables;
pub mod report;
pub mod source;

#[cfg(test)]
#[path = "../../../tests/signon_common/authelia.rs"]
mod authelia;
#[cfg(test)]
mod key_tests;
#[cfg(test)]
mod old_file_tests;
#[cfg(test)]
mod tests;
