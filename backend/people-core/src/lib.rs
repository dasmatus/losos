//! The people of a box, as rules without I/O: what the people file holds
//! and which changes to it are refused, password hashes, groups, roles and
//! the table of who may call which route. lososd (`backend/src/people.rs`
//! and its neighbours) reads and writes the files around them.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod access;
pub mod account_errors;
pub mod account_name;
pub mod computer_name;
pub mod directory;
pub mod directory_token;
pub mod display_name;
pub mod document;
pub mod group;
pub mod hex;
pub mod http_answer;
pub mod loopback_url;
pub mod mail_domain;
pub mod membership;
pub mod minted;
pub mod password;
pub mod password_hash;
pub mod person;
pub mod random;
pub mod record;
pub mod refused;
pub mod role;
pub mod role_groups;
pub mod saved_roles;
pub mod sections;
pub mod shared;
pub mod shared_take;
pub mod vouch;

#[cfg(test)]
mod tests;
